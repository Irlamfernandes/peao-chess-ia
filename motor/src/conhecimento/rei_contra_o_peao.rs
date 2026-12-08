//! v32 · O rei vai buscar o peão passado dele (*Xadrez Vitorioso: Finais*, p. 78 e 99).
//! Ficha da v32 em `docs/ENSINAMENTOS.md`.

use crate::conhecimento::nota_rapida::no_final;
use crate::conhecimento::pacote_dos_finais::{
    AJUSTES_DA_V31, distancia, nota_da_v31, passados_da_cor,
};
use crate::conhecimento::pensar::Ajustes;
use crate::regras::cor::Cor;
use crate::regras::mapas::casas;
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// Quanto perco por casa entre o meu rei e cada peão passado dele (v32 R1): escolha nossa, o
/// mesmo do rei que acompanha o próprio peão (v31 R2).
const POR_CASA_LONGE_DO_PEAO_DELE: i32 = 5;

/// O rei contra o peão: para cada peão passado dele, perco pela distância do meu rei até ele;
/// o mesmo vale para ele, com os meus (v32 R1).
#[must_use]
pub fn rei_contra_o_peao(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    POR_CASA_LONGE_DO_PEAO_DELE
        * (longe_dos_peoes_dele(tabuleiro, eu.oposta()) - longe_dos_peoes_dele(tabuleiro, eu))
}

/// Somadas, as distâncias do rei da cor até cada peão passado do outro lado (p. 78).
fn longe_dos_peoes_dele(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    tabuleiro.casa_do_rei(cor).map_or(0, |rei| {
        casas(passados_da_cor(tabuleiro, cor.oposta()))
            .map(|peao| distancia(rei, peao))
            .sum()
    })
}

/// A nota da v32: a da v31 mais o rei contra o peão, só no final (v32 R2).
#[must_use]
pub fn nota_da_v32(posicao: &Posicao, eu: Cor) -> i32 {
    let tabuleiro = &posicao.tabuleiro;
    nota_da_v31(posicao, eu) + i32::from(no_final(tabuleiro)) * rei_contra_o_peao(tabuleiro, eu)
}

/// Os ajustes com que a v32 joga: tudo da v31, com a nota da v32 (v32 R2).
pub const AJUSTES_DA_V32: Ajustes = Ajustes {
    avaliacao: nota_da_v32,
    ..AJUSTES_DA_V31
};

#[cfg(test)]
mod testes {
    use super::*;

    type Erro = Box<dyn std::error::Error>;

    fn contra_o_peao(fen: &str, eu: Cor) -> Result<i32, Erro> {
        Ok(rei_contra_o_peao(&Posicao::de_fen(fen)?.tabuleiro, eu))
    }

    // v32 R1: o rei branco em a1 está a 3 casas do peão passado preto de b4: −15 para as brancas.
    #[test]
    fn o_rei_longe_do_peao_dele_perde() -> Result<(), Erro> {
        let fen = "8/8/8/8/1p6/8/8/K6k w - - 0 1";

        let notas = (
            contra_o_peao(fen, Cor::Brancas)?,
            contra_o_peao(fen, Cor::Pretas)?,
        );

        assert_eq!(notas, (-15, 15));
        Ok(())
    }

    // v32 R1: o rei branco em c3, colado no peão de b4, perde só 5.
    #[test]
    fn o_rei_perto_do_peao_dele_perde_menos() -> Result<(), Erro> {
        let nota = contra_o_peao("8/8/8/8/1p6/2K5/8/7k w - - 0 1", Cor::Brancas)?;

        assert_eq!(nota, -5);
        Ok(())
    }

    // v32 R1: o peão preto de b4, com o peão branco de b3 à frente, não é passado.
    #[test]
    fn o_peao_dele_que_nao_e_passado_nao_conta() -> Result<(), Erro> {
        let nota = contra_o_peao("8/8/8/8/1p6/1P6/8/K6k w - - 0 1", Cor::Brancas)?;

        assert_eq!(nota, 0);
        Ok(())
    }

    // v32 R2: no final, a nota da v32 é a da v31 mais o rei contra o peão.
    #[test]
    fn a_nota_da_v32_e_a_da_v31_mais_o_rei_contra_o_peao() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("8/8/8/8/1p6/8/8/K6k w - - 0 1")?;

        let nota = nota_da_v32(&posicao, Cor::Brancas);

        assert_eq!(nota, nota_da_v31(&posicao, Cor::Brancas) - 15);
        Ok(())
    }

    // v32 R2: fora do final (com as damas e muitas peças), o rei contra o peão não conta.
    #[test]
    fn fora_do_final_o_rei_contra_o_peao_nao_conta() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("rnbqk1nr/8/8/8/1p6/8/8/RNBQKBNR w - - 0 1")?;

        let nota = nota_da_v32(&posicao, Cor::Brancas);

        assert_eq!(nota, nota_da_v31(&posicao, Cor::Brancas));
        Ok(())
    }
}
