//! O placar de cada nível e a subida da escada (REGUA R4 a R7).

use std::io;

use crate::regras::cor::Cor;
use crate::regua::arbitro::Desfecho;
use crate::regua::nivel::Nivel;

/// Quantas partidas a IA joga em cada nível (REGUA R4).
pub const PARTIDAS_POR_NIVEL: usize = 10;

/// Vitórias, empates e derrotas da IA num nível, e quanto as partidas duraram.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Placar {
    /// Partidas que a IA ganhou.
    pub vitorias: u32,
    /// Partidas empatadas.
    pub empates: u32,
    /// Partidas que a IA perdeu.
    pub derrotas: u32,
    /// A soma dos lances de todas as partidas (um lance = brancas e pretas).
    pub lances: u32,
}

/// A cor da IA na partida de índice dado (0, 1, 2...): começa de brancas e alterna (REGUA R4).
#[must_use]
pub fn cor_da_ia(indice: usize) -> Cor {
    [Cor::Brancas, Cor::Pretas][indice % 2]
}

impl Placar {
    /// O placar das partidas de um nível.
    #[must_use]
    pub fn de(desfechos: &[Desfecho]) -> Self {
        desfechos.iter().fold(Self::default(), Self::somar)
    }

    /// Quantas partidas foram jogadas.
    #[must_use]
    pub const fn partidas(&self) -> u32 {
        self.vitorias + self.empates + self.derrotas
    }

    /// Quantos lances as partidas duraram, em média (0 se não houve partida).
    #[must_use]
    pub fn media_de_lances(&self) -> f64 {
        f64::from(self.lances) / f64::from(self.partidas().max(1))
    }

    /// O placar com mais uma partida: o resultado entra na contagem pela ordem de [`Resultado`].
    fn somar(self, desfecho: &Desfecho) -> Self {
        let mut contagens = [self.vitorias, self.empates, self.derrotas];
        contagens[desfecho.resultado as usize] += 1;
        let [vitorias, empates, derrotas] = contagens;
        Self {
            vitorias,
            empates,
            derrotas,
            lances: self.lances + lances_da_partida(desfecho),
        }
    }
}

/// Os lances da partida: cada lance tem o meio-lance das brancas e o das pretas.
fn lances_da_partida(desfecho: &Desfecho) -> u32 {
    u32::try_from(desfecho.lances.len().div_ceil(2)).unwrap_or(u32::MAX)
}

/// Sobe a escada a partir do nível 1, enquanto a IA vencer ao menos uma partida (REGUA R6).
///
/// Para no primeiro nível sem vitória, que também entra no resultado.
///
/// # Errors
/// O erro de comunicação com o adversário, que interrompe a medição.
pub fn subir_a_escada(
    mut jogar_o_nivel: impl FnMut(Nivel) -> io::Result<Placar>,
) -> io::Result<Vec<(Nivel, Placar)>> {
    Nivel::todos()
        .scan(true, |continuar, nivel| {
            continuar.then(|| {
                let medido = jogar_o_nivel(nivel).map(|placar| (nivel, placar));
                *continuar = medido.as_ref().is_ok_and(|(_, placar)| placar.vitorias > 0);
                medido
            })
        })
        .collect()
}

/// O maior nível com pelo menos uma vitória, se houver (REGUA R7).
#[must_use]
pub fn nivel_vencido(medidos: &[(Nivel, Placar)]) -> Option<Nivel> {
    medidos
        .iter()
        .filter(|(_, placar)| placar.vitorias > 0)
        .map(|(nivel, _)| *nivel)
        .max()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::lance::Lance;
    use crate::regua::arbitro::{Motivo, Resultado};

    type Erro = Box<dyn std::error::Error>;

    // REGUA R4: 10 partidas, a IA começa de brancas e alterna.
    #[test]
    fn a_ia_alterna_as_cores_comecando_de_brancas() {
        let cores: Vec<Cor> = (0..PARTIDAS_POR_NIVEL).map(cor_da_ia).collect();

        assert_eq!(PARTIDAS_POR_NIVEL, 10);
        assert_eq!(cores[0], Cor::Brancas);
        assert_eq!(cores[1], Cor::Pretas);
        assert_eq!(cores.iter().filter(|&&cor| cor == Cor::Brancas).count(), 5);
    }

    fn desfecho(resultado: Resultado, meios_lances: usize) -> Result<Desfecho, Erro> {
        Ok(Desfecho {
            resultado,
            motivo: Motivo::XequeMate,
            cor_da_ia: Cor::Brancas,
            lances: vec![Lance::de_texto("e2e4")?; meios_lances],
        })
    }

    // REGUA R5: vitórias, empates, derrotas e a duração média em lances.
    #[test]
    fn o_placar_conta_os_resultados_e_os_lances() -> Result<(), Erro> {
        let desfechos = [
            desfecho(Resultado::Derrota, 30)?,
            desfecho(Resultado::Empate, 41)?,
            desfecho(Resultado::Derrota, 10)?,
            desfecho(Resultado::Vitoria, 20)?,
        ];

        let placar = Placar::de(&desfechos);

        assert_eq!(
            (placar.vitorias, placar.empates, placar.derrotas),
            (1, 1, 2)
        );
        assert_eq!(placar.partidas(), 4);
        // 15 + 21 + 5 + 10 lances (o meio-lance que sobra conta como um lance).
        assert_eq!(placar.lances, 51);
        assert!((placar.media_de_lances() - 12.75).abs() < f64::EPSILON);
        Ok(())
    }

    #[test]
    fn sem_partidas_a_media_e_zero() {
        assert!(Placar::default().media_de_lances().abs() < f64::EPSILON);
    }

    fn com_vitorias(vitorias: u32) -> Placar {
        Placar {
            vitorias,
            ..Placar::default()
        }
    }

    // REGUA R6: o exemplo da ficha: 2 vitórias, 1, 0 → mede os níveis 1, 2 e 3 e para.
    #[test]
    fn sobe_enquanto_vence_e_para_no_primeiro_nivel_sem_vitoria() -> io::Result<()> {
        let mut vitorias = [2, 1, 0, 5].into_iter();

        let medidos = subir_a_escada(|_| Ok(com_vitorias(vitorias.next().unwrap_or(0))))?;

        let niveis: Vec<u8> = medidos.iter().map(|(nivel, _)| nivel.numero()).collect();
        assert_eq!(niveis, [1, 2, 3]);
        Ok(())
    }

    #[test]
    fn vencendo_sempre_chega_ao_nivel_20() -> io::Result<()> {
        let medidos = subir_a_escada(|_| Ok(com_vitorias(1)))?;

        assert_eq!(medidos.len(), 20);
        Ok(())
    }

    #[test]
    fn a_falha_do_adversario_interrompe_a_escada() {
        let medidos = subir_a_escada(|_| Err(io::Error::other("o Stockfish fechou")));

        assert!(medidos.is_err());
    }

    // REGUA R7: o nível vencido é o maior com alguma vitória; sem nenhuma, não há.
    #[test]
    fn o_nivel_vencido_e_o_maior_com_alguma_vitoria() -> Result<(), Erro> {
        let medidos = [
            (Nivel::novo(1).map_err(|_| "nível")?, com_vitorias(2)),
            (Nivel::novo(2).map_err(|_| "nível")?, com_vitorias(1)),
            (Nivel::novo(3).map_err(|_| "nível")?, com_vitorias(0)),
        ];

        assert_eq!(nivel_vencido(&medidos), Some(medidos[1].0));
        assert_eq!(nivel_vencido(&medidos[2..]), None);
        assert_eq!(nivel_vencido(&[]), None);
        Ok(())
    }
}
