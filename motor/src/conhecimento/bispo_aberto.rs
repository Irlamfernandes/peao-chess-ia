//! v35 · O bispo cresce quando os peões saem (*Xadrez Vitorioso: Finais*, p. 179 e 235).
//! Ficha da v35 em `docs/ENSINAMENTOS.md`.

use crate::conhecimento::guardar_peoes::{AJUSTES_DA_V34, com_poucas_pecas, nota_da_v34};
use crate::conhecimento::pensar::Ajustes;
use crate::regras::cor::Cor;
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// Os peões que cabem no tabuleiro: cada um que sai abre a posição (v35 R1).
const PEOES_NO_INICIO: i32 = 16;

/// O bispo aberto: (bispos − cavalos) × (16 − peões), o meu menos o dele (v35 R1).
#[must_use]
pub fn bispo_aberto(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    let quantas = |tipo, cor| {
        i32::try_from(tabuleiro.mapa(Peca::nova(tipo, cor)).count_ones()).unwrap_or_default()
    };
    let bispos_menos_cavalos =
        |cor| quantas(TipoDePeca::Bispo, cor) - quantas(TipoDePeca::Cavalo, cor);
    let peoes = quantas(TipoDePeca::Peao, Cor::Brancas) + quantas(TipoDePeca::Peao, Cor::Pretas);
    (bispos_menos_cavalos(eu) - bispos_menos_cavalos(eu.oposta())) * (PEOES_NO_INICIO - peoes)
}

/// A nota da v35: a da v34 mais o bispo aberto, só no final de verdade (v35 R2).
#[must_use]
pub fn nota_da_v35(posicao: &Posicao, eu: Cor) -> i32 {
    let tabuleiro = &posicao.tabuleiro;
    nota_da_v34(posicao, eu) + i32::from(com_poucas_pecas(tabuleiro)) * bispo_aberto(tabuleiro, eu)
}

/// Os ajustes com que a v35 joga: tudo da v34, com a nota da v35 (v35 R2).
pub const AJUSTES_DA_V35: Ajustes = Ajustes {
    avaliacao: nota_da_v35,
    ..AJUSTES_DA_V34
};

#[cfg(test)]
mod testes {
    use super::*;

    type Erro = Box<dyn std::error::Error>;

    fn tabuleiro(fen: &str) -> Result<Tabuleiro, Erro> {
        Ok(Posicao::de_fen(fen)?.tabuleiro)
    }

    // v35 R1: bispo branco contra cavalo preto, com 8 peões: +16 para as brancas.
    #[test]
    fn o_bispo_vale_mais_que_o_cavalo_no_final() -> Result<(), Erro> {
        let posicao = tabuleiro("4k3/pppp4/8/8/8/8/PPPP4/2B1K1n1 w - - 0 1")?;

        let notas = (
            bispo_aberto(&posicao, Cor::Brancas),
            bispo_aberto(&posicao, Cor::Pretas),
        );

        assert_eq!(notas, (16, -16));
        Ok(())
    }

    // v35 R1: com só 2 peões no tabuleiro, o bispo vale mais: +28.
    #[test]
    fn com_menos_peoes_o_bispo_vale_mais() -> Result<(), Erro> {
        let posicao = tabuleiro("4k3/p7/8/8/8/8/P7/2B1K1n1 w - - 0 1")?;

        let nota = bispo_aberto(&posicao, Cor::Brancas);

        assert_eq!(nota, 28);
        Ok(())
    }

    // v35 R1: bispo contra bispo, ou cavalo contra cavalo, não conta.
    #[test]
    fn pecas_iguais_nao_contam() -> Result<(), Erro> {
        let bispos = tabuleiro("4k3/pppp4/8/8/8/8/PPPP4/2B1K1b1 w - - 0 1")?;
        let cavalos = tabuleiro("4k3/pppp4/8/8/8/8/PPPP4/2N1K1n1 w - - 0 1")?;

        let notas = (
            bispo_aberto(&bispos, Cor::Brancas),
            bispo_aberto(&cavalos, Cor::Brancas),
        );

        assert_eq!(notas, (0, 0));
        Ok(())
    }

    // v35 R2: no final de verdade, a nota da v35 é a da v34 mais o bispo aberto.
    #[test]
    fn a_nota_da_v35_e_a_da_v34_mais_o_bispo() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("4k3/pppp4/8/8/8/8/PPPP4/2B1K1n1 w - - 0 1")?;

        let nota = nota_da_v35(&posicao, Cor::Brancas);

        assert_eq!(nota, nota_da_v34(&posicao, Cor::Brancas) + 16);
        Ok(())
    }

    // v35 R2: com muitas peças (sem damas), o bispo não cresce.
    #[test]
    fn fora_do_final_de_verdade_o_bispo_nao_cresce() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("r3kb1r/pppppppp/2n2n2/8/8/2N5/PPPPPPPP/R1B1KB1R w - - 0 1")?;

        let nota = nota_da_v35(&posicao, Cor::Brancas);

        assert_eq!(nota, nota_da_v34(&posicao, Cor::Brancas));
        Ok(())
    }
}
