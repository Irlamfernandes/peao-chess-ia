//! A medição: sobe a escada, jogando as partidas de cada nível, e relata o que acontece.

use std::io;

use crate::jogador::Jogador;
use crate::regua::arbitro::{Adversario, Desfecho, arbitrar};
use crate::regua::nivel::Nivel;
use crate::regua::placar::{Placar, cor_da_ia, subir_a_escada};

/// Os nomes, pela ordem de [`Resultado`](crate::regua::arbitro::Resultado).
const NOMES_DOS_RESULTADOS: [&str; 3] = ["vitória", "empate", "derrota"];

/// Os nomes, pela ordem de [`Motivo`](crate::regua::arbitro::Motivo).
const NOMES_DOS_MOTIVOS: [&str; 8] = [
    "xeque-mate",
    "afogamento",
    "regra dos 50 lances",
    "material insuficiente",
    "repetição tripla",
    "limite de lances",
    "lance ilegal da IA",
    "lance ilegal do adversário",
];

/// Os nomes das cores, pelo índice da cor.
const NOMES_DAS_CORES: [&str; 2] = ["brancas", "pretas"];

/// Quantas sementes cada medição reserva para as suas partidas.
const SEMENTES_POR_MEDICAO: u64 = 1_000;

/// O adversário da régua por inteiro: além de jogar, ele ajusta a força e começa partidas.
pub trait AdversarioDaRegua: Adversario {
    /// Deixa o adversário com a força do nível e devolve o nome dele.
    ///
    /// # Errors
    /// O erro de comunicação com o adversário.
    fn preparar(&mut self, nivel: Nivel) -> io::Result<String>;

    /// Avisa que vai começar uma partida nova.
    ///
    /// # Errors
    /// O erro de comunicação com o adversário.
    fn nova_partida(&mut self) -> io::Result<()>;
}

/// Cria o jogador da versão medida, com a semente da partida.
pub type FabricaDeJogador<'a> = &'a dyn Fn(u64) -> Box<dyn Jogador>;

/// O que foi medido num nível: o placar e cada partida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NivelMedido {
    /// O nível.
    pub nivel: Nivel,
    /// Vitórias, empates, derrotas e duração.
    pub placar: Placar,
    /// As partidas, na ordem em que foram jogadas.
    pub desfechos: Vec<Desfecho>,
}

/// O resultado de uma medição: quem foi o adversário e o que aconteceu em cada nível.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Medicao {
    /// O nome que o adversário informou (ex.: `Stockfish 16`).
    pub adversario: String,
    /// Os níveis medidos, do 1 até o primeiro sem vitória.
    pub niveis: Vec<NivelMedido>,
}

/// As condições da medição (REGUA R4 e R9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Condicoes {
    /// Quantas partidas em cada nível.
    pub partidas_por_nivel: usize,
    /// A semente da IA; cada partida usa uma semente derivada dela.
    pub semente: u64,
}

/// Mede a versão: sobe a escada contra o adversário e relata cada partida e cada nível.
///
/// # Errors
/// O erro de comunicação com o adversário, que interrompe a medição.
pub fn medir(
    fabrica: FabricaDeJogador<'_>,
    adversario: &mut dyn AdversarioDaRegua,
    condicoes: Condicoes,
    relatar: &mut dyn FnMut(&str),
) -> io::Result<Medicao> {
    let mut nome = String::new();
    let mut niveis = Vec::new();
    subir_a_escada(|nivel| {
        nome = adversario.preparar(nivel)?;
        let mesa = Mesa {
            fabrica,
            condicoes,
            nivel,
        };
        let medido = mesa.jogar_o_nivel(adversario, relatar)?;
        relatar(&relato_do_nivel(&medido));
        let placar = medido.placar;
        niveis.push(medido);
        Ok(placar)
    })?;
    Ok(Medicao {
        adversario: nome,
        niveis,
    })
}

/// O que é igual em todas as partidas de um nível.
struct Mesa<'a> {
    fabrica: FabricaDeJogador<'a>,
    condicoes: Condicoes,
    nivel: Nivel,
}

impl Mesa<'_> {
    fn jogar_o_nivel(
        &self,
        adversario: &mut dyn AdversarioDaRegua,
        relatar: &mut dyn FnMut(&str),
    ) -> io::Result<NivelMedido> {
        let desfechos = (0..self.condicoes.partidas_por_nivel)
            .map(|indice| self.jogar_a_partida(adversario, indice, relatar))
            .collect::<io::Result<Vec<_>>>()?;
        Ok(NivelMedido {
            nivel: self.nivel,
            placar: Placar::de(&desfechos),
            desfechos,
        })
    }

    fn jogar_a_partida(
        &self,
        adversario: &mut dyn AdversarioDaRegua,
        indice: usize,
        relatar: &mut dyn FnMut(&str),
    ) -> io::Result<Desfecho> {
        adversario.nova_partida()?;
        let mut ia = (self.fabrica)(self.semente_da_partida(indice));
        let desfecho = arbitrar(ia.as_mut(), adversario, cor_da_ia(indice))?;
        relatar(&relato_da_partida(self.nivel, indice, &desfecho));
        Ok(desfecho)
    }

    /// A semente da medição vezes mil, mais o número da partida na medição (1, 2, 3...).
    fn semente_da_partida(&self, indice: usize) -> u64 {
        let anteriores = usize::from(self.nivel.numero() - 1) * self.condicoes.partidas_por_nivel;
        let numero = u64::try_from(anteriores + indice + 1).unwrap_or_default();
        self.condicoes
            .semente
            .wrapping_mul(SEMENTES_POR_MEDICAO)
            .wrapping_add(numero)
    }
}

/// `Nível 1 · partida 2 (pretas): derrota (xeque-mate) em 23 lances`.
fn relato_da_partida(nivel: Nivel, indice: usize, desfecho: &Desfecho) -> String {
    let lances = u32::try_from(desfecho.lances.len().div_ceil(2)).unwrap_or(u32::MAX);
    format!(
        "Nível {} · partida {} ({}): {} ({}) em {}",
        nivel.numero(),
        indice + 1,
        NOMES_DAS_CORES[desfecho.cor_da_ia.indice()],
        NOMES_DOS_RESULTADOS[desfecho.resultado as usize],
        NOMES_DOS_MOTIVOS[desfecho.motivo as usize],
        quantidade(lances, "lance", "lances"),
    )
}

/// `Nível 1: 0 vitórias, 1 empate, 9 derrotas · média de 21,4 lances por partida`.
fn relato_do_nivel(medido: &NivelMedido) -> String {
    let placar = medido.placar;
    let media = placar.media_de_lances();
    let unidade = ["lances", "lance"][usize::from(media < 2.0)];
    format!(
        "Nível {}: {}, {}, {} · média de {} {unidade} por partida",
        medido.nivel.numero(),
        quantidade(placar.vitorias, "vitória", "vitórias"),
        quantidade(placar.empates, "empate", "empates"),
        quantidade(placar.derrotas, "derrota", "derrotas"),
        format!("{media:.1}").replace('.', ","),
    )
}

/// O número com a palavra no singular (só para 1) ou no plural.
fn quantidade(numero: u32, singular: &str, plural: &str) -> String {
    format!("{numero} {}", [plural, singular][usize::from(numero == 1)])
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::lance::Lance;
    use crate::regras::posicao::Posicao;
    use crate::regua::arbitro::Resultado;

    /// Um adversário que leva o mate do louco quando joga de brancas e o dá quando joga de pretas.
    ///
    /// Com o jogador `Louco`, a IA vence com as pretas e perde com as brancas: 5 V e 5 D por nível.
    #[derive(Default)]
    struct AdversarioDoLouco {
        comandos: Vec<String>,
    }

    impl Adversario for AdversarioDoLouco {
        fn responder(&mut self, _posicao: &Posicao, lances: &[Lance]) -> io::Result<String> {
            let roteiro = ["f2f3", "e7e5", "g2g4", "d8h4"];
            Ok(roteiro[lances.len()].to_owned())
        }
    }

    impl AdversarioDaRegua for AdversarioDoLouco {
        fn preparar(&mut self, nivel: Nivel) -> io::Result<String> {
            self.comandos.push(format!("preparar {}", nivel.numero()));
            Ok("Louco 1.0".to_owned())
        }

        fn nova_partida(&mut self) -> io::Result<()> {
            self.comandos.push("nova partida".to_owned());
            Ok(())
        }
    }

    /// A IA que segue o mesmo roteiro do mate do louco.
    struct Louco;

    impl Jogador for Louco {
        fn escolher(&mut self, posicao: &Posicao) -> Option<Lance> {
            let roteiro = ["f2f3", "e7e5", "g2g4", "d8h4"];
            let meio_lance = usize::from(posicao.vez == crate::regras::cor::Cor::Pretas)
                + 2 * usize::try_from(posicao.numero_do_lance.get() - 1).unwrap_or_default();
            Lance::de_texto(roteiro[meio_lance]).ok()
        }
    }

    fn fabrica_do_louco(_semente: u64) -> Box<dyn Jogador> {
        Box::new(Louco)
    }

    fn medir_o_louco(adversario: &mut AdversarioDoLouco) -> io::Result<Medicao> {
        medir(&fabrica_do_louco, adversario, DUAS_POR_NIVEL, &mut |_| ())
    }

    const DUAS_POR_NIVEL: Condicoes = Condicoes {
        partidas_por_nivel: 2,
        semente: 7,
    };

    #[test]
    fn vencendo_alguma_em_todo_nivel_sobe_a_escada_inteira() -> io::Result<()> {
        let mut adversario = AdversarioDoLouco::default();

        let medicao = medir_o_louco(&mut adversario)?;

        assert_eq!(medicao.adversario, "Louco 1.0");
        assert_eq!(medicao.niveis.len(), 20);
        assert_eq!(medicao.niveis[0].placar.vitorias, 1);
        assert_eq!(medicao.niveis[0].placar.derrotas, 1);
        assert_eq!(medicao.niveis[0].desfechos[1].resultado, Resultado::Vitoria);
        Ok(())
    }

    #[test]
    fn prepara_o_nivel_e_avisa_cada_partida_nova() -> io::Result<()> {
        let mut adversario = AdversarioDoLouco::default();

        medir_o_louco(&mut adversario)?;

        assert_eq!(
            adversario.comandos[..4],
            ["preparar 1", "nova partida", "nova partida", "preparar 2"]
        );
        Ok(())
    }

    /// Um adversário que sempre abre com e4 (e nunca chega a perder: a IA desiste antes).
    struct SoE4;

    impl Adversario for SoE4 {
        fn responder(&mut self, _posicao: &Posicao, _lances: &[Lance]) -> io::Result<String> {
            Ok("e2e4".to_owned())
        }
    }

    impl AdversarioDaRegua for SoE4 {
        fn preparar(&mut self, _nivel: Nivel) -> io::Result<String> {
            Ok("Só e4".to_owned())
        }

        fn nova_partida(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// Uma IA que nunca joga: perde toda partida na primeira vez que for a vez dela.
    struct Desistente;

    impl Jogador for Desistente {
        fn escolher(&mut self, _posicao: &Posicao) -> Option<Lance> {
            None
        }
    }

    // REGUA R6: sem vitória no nível 1, a medição para nele.
    #[test]
    fn sem_vitoria_para_no_nivel_1_e_relata_cada_partida() -> io::Result<()> {
        let fabrica = |_| Box::new(Desistente) as Box<dyn Jogador>;
        let mut relato = Vec::new();
        let mut guardar = |linha: &str| relato.push(linha.to_owned());

        let medicao = medir(&fabrica, &mut SoE4, DUAS_POR_NIVEL, &mut guardar)?;

        assert_eq!(medicao.niveis.len(), 1);
        assert_eq!(
            relato,
            [
                "Nível 1 · partida 1 (brancas): derrota (lance ilegal da IA) em 0 lances",
                "Nível 1 · partida 2 (pretas): derrota (lance ilegal da IA) em 1 lance",
                "Nível 1: 0 vitórias, 0 empates, 2 derrotas · média de 0,5 lance por partida",
            ]
        );
        Ok(())
    }

    // As sementes de cada partida são diferentes, mas sempre as mesmas para a mesma medição.
    #[test]
    fn cada_partida_tem_a_sua_semente() -> io::Result<()> {
        let sementes = std::cell::RefCell::new(Vec::new());
        let fabrica = |semente| {
            sementes.borrow_mut().push(semente);
            Box::new(Desistente) as Box<dyn Jogador>
        };

        medir(&fabrica, &mut SoE4, DUAS_POR_NIVEL, &mut |_| ())?;

        assert_eq!(*sementes.borrow(), [7_001, 7_002]);
        Ok(())
    }
}
