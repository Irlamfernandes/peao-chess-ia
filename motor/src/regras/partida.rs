//! Uma partida: a posição atual e as anteriores, que contam para a repetição tripla.

use crate::regras::estado::EstadoDaPartida;
use crate::regras::lance::{ErroDeLance, Lance};
use crate::regras::posicao::Posicao;

/// Quantas vezes a mesma posição precisa aparecer para empatar.
const REPETICOES_PARA_EMPATE: usize = 3;

/// A partida em curso: a posição atual e todas as que vieram antes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Partida {
    atual: Posicao,
    anteriores: Vec<Posicao>,
}

impl Partida {
    /// Começa uma partida a partir da posição dada.
    #[must_use]
    pub const fn nova(inicial: Posicao) -> Self {
        Self {
            atual: inicial,
            anteriores: Vec::new(),
        }
    }

    /// A posição atual.
    #[must_use]
    pub const fn posicao(&self) -> &Posicao {
        &self.atual
    }

    /// As posições anteriores, da primeira até a última antes da atual.
    #[must_use]
    pub fn anteriores(&self) -> &[Posicao] {
        &self.anteriores
    }

    /// Joga o lance, se for legal na posição atual.
    ///
    /// # Errors
    /// [`ErroDeLance`] se o lance não for legal; a partida continua como estava.
    pub fn jogar(&mut self, lance: Lance) -> Result<(), ErroDeLance> {
        let legal = self.atual.lances_legais().contains(&lance);
        legal
            .then(|| {
                let seguinte = self.atual.com_lance(lance);
                self.anteriores
                    .push(std::mem::replace(&mut self.atual, seguinte));
            })
            .ok_or_else(|| ErroDeLance(format!("lance ilegal nesta posição: '{lance}'")))
    }

    /// O estado da partida: o da posição atual ou, se ela segue, a repetição tripla.
    #[must_use]
    pub fn estado(&self) -> EstadoDaPartida {
        let estado = self.atual.estado();
        let vezes = 1 + self
            .anteriores
            .iter()
            .filter(|anterior| mesma_situacao(anterior, &self.atual))
            .count();
        let verificacoes = [
            (estado != EstadoDaPartida::EmAndamento, estado),
            (
                vezes >= REPETICOES_PARA_EMPATE,
                EstadoDaPartida::RepeticaoTripla,
            ),
        ];
        verificacoes
            .iter()
            .find(|(acontece, _)| *acontece)
            .map_or(EstadoDaPartida::EmAndamento, |&(_, estado)| estado)
    }
}

/// Para a repetição contam as peças, a vez, os roques e o en passant (os contadores não).
fn mesma_situacao(uma: &Posicao, outra: &Posicao) -> bool {
    (uma.tabuleiro, uma.vez, uma.roques, uma.en_passant)
        == (outra.tabuleiro, outra.vez, outra.roques, outra.en_passant)
}

#[cfg(test)]
mod testes {
    use super::*;

    type Resultado = Result<(), Box<dyn std::error::Error>>;

    fn jogar_todos(partida: &mut Partida, lances: &[&str]) -> Resultado {
        for texto in lances {
            partida.jogar(Lance::de_texto(texto)?)?;
        }
        Ok(())
    }

    #[test]
    fn a_partida_nova_comeca_na_posicao_dada_e_em_andamento() {
        let partida = Partida::nova(Posicao::inicial());

        assert_eq!(*partida.posicao(), Posicao::inicial());
        assert_eq!(partida.estado(), EstadoDaPartida::EmAndamento);
    }

    #[test]
    fn jogar_um_lance_legal_avanca_a_posicao() -> Resultado {
        let mut partida = Partida::nova(Posicao::inicial());

        partida.jogar(Lance::de_texto("e2e4")?)?;

        assert_eq!(
            partida.posicao().para_fen(),
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
        );
        Ok(())
    }

    #[test]
    fn lance_ilegal_e_recusado_e_a_posicao_nao_muda() -> Resultado {
        let mut partida = Partida::nova(Posicao::inicial());

        let resultado = partida.jogar(Lance::de_texto("e2e5")?);

        assert_eq!(
            resultado,
            Err(ErroDeLance("lance ilegal nesta posição: 'e2e5'".to_owned()))
        );
        assert_eq!(*partida.posicao(), Posicao::inicial());
        Ok(())
    }

    #[test]
    fn a_mesma_posicao_tres_vezes_empata_por_repeticao() -> Resultado {
        let ida_e_volta = ["g1f3", "g8f6", "f3g1", "f6g8"];
        let mut partida = Partida::nova(Posicao::inicial());

        jogar_todos(&mut partida, &ida_e_volta)?;
        assert_eq!(partida.estado(), EstadoDaPartida::EmAndamento);

        jogar_todos(&mut partida, &ida_e_volta)?;
        assert_eq!(partida.estado(), EstadoDaPartida::RepeticaoTripla);
        Ok(())
    }

    #[test]
    fn o_fim_da_posicao_vale_na_partida() -> Resultado {
        let mut partida = Partida::nova(Posicao::inicial());

        jogar_todos(&mut partida, &["f2f3", "e7e5", "g2g4", "d8h4"])?;

        assert_eq!(partida.estado(), EstadoDaPartida::XequeMate);
        Ok(())
    }
}
