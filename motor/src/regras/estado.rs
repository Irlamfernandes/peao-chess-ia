//! O estado da partida numa posição: segue, acabou em mate, ou terminou empatada.

use crate::regras::peca::TipoDePeca;
use crate::regras::posicao::Posicao;

/// A regra dos 50 lances conta lances completos: são 100 meio-lances.
const LIMITE_DOS_50_LANCES: u32 = 100;

/// Como a partida está na posição.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoDaPartida {
    /// A partida continua.
    EmAndamento,
    /// Quem tem a vez está em xeque e não tem lance: perdeu.
    XequeMate,
    /// Quem tem a vez não está em xeque, mas não tem lance: empate.
    Afogamento,
    /// 50 lances seguidos sem captura nem lance de peão: empate.
    RegraDos50Lances,
    /// Ninguém tem peças para dar mate: empate.
    MaterialInsuficiente,
    /// A mesma posição apareceu três vezes: empate (só uma [`crate::regras::partida::Partida`] sabe disso).
    RepeticaoTripla,
}

impl Posicao {
    /// O estado da partida nesta posição (a repetição tripla precisa do histórico da partida).
    #[must_use]
    pub fn estado(&self) -> EstadoDaPartida {
        let sem_lances = self.lances_legais().is_empty();
        // Em ordem de prioridade: a primeira que acontece decide.
        let verificacoes = [
            (sem_lances && self.em_xeque(), EstadoDaPartida::XequeMate),
            (sem_lances, EstadoDaPartida::Afogamento),
            (
                self.contador_dos_50_lances >= LIMITE_DOS_50_LANCES,
                EstadoDaPartida::RegraDos50Lances,
            ),
            (
                self.material_insuficiente(),
                EstadoDaPartida::MaterialInsuficiente,
            ),
        ];
        verificacoes
            .iter()
            .find(|(acontece, _)| *acontece)
            .map_or(EstadoDaPartida::EmAndamento, |&(_, estado)| estado)
    }

    /// Só os reis, ou os reis e uma única peça menor (bispo ou cavalo): não há como dar mate.
    fn material_insuficiente(&self) -> bool {
        let alem_dos_reis: Vec<TipoDePeca> = self
            .tabuleiro
            .pecas()
            .map(|(_, peca)| peca.tipo)
            .filter(|&tipo| tipo != TipoDePeca::Rei)
            .collect();
        matches!(
            alem_dos_reis.as_slice(),
            [] | [TipoDePeca::Bispo | TipoDePeca::Cavalo]
        )
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::posicao::FEN_INICIAL;

    fn estado(fen: &str) -> Result<EstadoDaPartida, Box<dyn std::error::Error>> {
        Ok(Posicao::de_fen(fen)?.estado())
    }

    #[test]
    fn a_posicao_inicial_esta_em_andamento() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(estado(FEN_INICIAL)?, EstadoDaPartida::EmAndamento);
        Ok(())
    }

    #[test]
    fn sem_lances_e_em_xeque_e_xeque_mate() -> Result<(), Box<dyn std::error::Error>> {
        let mate_do_pastor = "r1bqkb1r/pppp1Qpp/2n2n2/4p3/2B1P3/8/PPPP1PPP/RNB1K1NR b KQkq - 0 4";

        assert_eq!(estado(mate_do_pastor)?, EstadoDaPartida::XequeMate);
        Ok(())
    }

    #[test]
    fn sem_lances_e_sem_xeque_e_afogamento() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(
            estado("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1")?,
            EstadoDaPartida::Afogamento
        );
        Ok(())
    }

    #[test]
    fn cem_meio_lances_sem_captura_nem_peao_empatam() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(
            estado("4k3/8/8/8/8/8/8/R3K3 w - - 100 80")?,
            EstadoDaPartida::RegraDos50Lances
        );
        assert_eq!(
            estado("4k3/8/8/8/8/8/8/R3K3 w - - 99 80")?,
            EstadoDaPartida::EmAndamento
        );
        Ok(())
    }

    #[test]
    fn o_mate_vale_mais_que_a_regra_dos_50_lances() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(
            estado("R5k1/5ppp/8/8/8/8/8/6K1 b - - 100 80")?,
            EstadoDaPartida::XequeMate
        );
        Ok(())
    }

    #[test]
    fn so_reis_ou_rei_com_uma_peca_menor_e_material_insuficiente()
    -> Result<(), Box<dyn std::error::Error>> {
        for fen in [
            "4k3/8/8/8/8/8/8/4K3 w - - 0 1",
            "4k3/8/8/8/8/8/8/4KN2 w - - 0 1",
            "4k3/8/8/8/8/8/8/4KB2 w - - 0 1",
            "4kb2/8/8/8/8/8/8/4K3 w - - 0 1",
        ] {
            assert_eq!(estado(fen)?, EstadoDaPartida::MaterialInsuficiente, "{fen}");
        }
        Ok(())
    }

    #[test]
    fn com_torre_peao_ou_duas_pecas_ainda_da_para_dar_mate()
    -> Result<(), Box<dyn std::error::Error>> {
        for fen in [
            "4k3/8/8/8/8/8/8/4KR2 w - - 0 1",
            "4k3/8/8/8/8/8/4P3/4K3 w - - 0 1",
            "4k3/8/8/8/8/8/8/3NKN2 w - - 0 1",
        ] {
            assert_eq!(estado(fen)?, EstadoDaPartida::EmAndamento, "{fen}");
        }
        Ok(())
    }
}
