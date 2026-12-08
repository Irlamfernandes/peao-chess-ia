//! v33 · Com material a mais, não trocar peões (*Xadrez Vitorioso: Finais*, p. 141).
//! Ficha da v33 em `docs/ENSINAMENTOS.md`.

use crate::conhecimento::material::valor;
use crate::conhecimento::nota_rapida::no_final;
use crate::conhecimento::pensar::Ajustes;
use crate::conhecimento::rei_contra_o_peao::{AJUSTES_DA_V32, nota_da_v32};
use crate::regras::cor::Cor;
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// Quanto vale cada peão no tabuleiro para quem está à frente (v33 R1): escolha nossa.
const POR_PEAO_NO_TABULEIRO: i32 = 5;

/// Os tipos que entram na conta do material (o rei vale 0).
const COM_VALOR: [TipoDePeca; 5] = [
    TipoDePeca::Dama,
    TipoDePeca::Torre,
    TipoDePeca::Bispo,
    TipoDePeca::Cavalo,
    TipoDePeca::Peao,
];

/// Os pontos de material da cor, contados pelos mapas (v1: dama 9, torre 5, bispo e cavalo 3,
/// peão 1).
pub(crate) fn material(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    COM_VALOR
        .iter()
        .map(|&tipo| {
            let quantas = tabuleiro.mapa(Peca::nova(tipo, cor)).count_ones();
            i32::try_from(valor(tipo) * quantas).unwrap_or_default()
        })
        .sum()
}

/// Os peões no tabuleiro valem para quem está à frente em material e contra quem está atrás
/// (v33 R1).
#[must_use]
pub fn peoes_para_quem_esta_a_frente(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    let a_frente = (material(tabuleiro, eu) - material(tabuleiro, eu.oposta())).signum();
    let peoes = |cor| {
        tabuleiro
            .mapa(Peca::nova(TipoDePeca::Peao, cor))
            .count_ones()
    };
    let no_tabuleiro = i32::try_from(peoes(Cor::Brancas) + peoes(Cor::Pretas)).unwrap_or_default();
    POR_PEAO_NO_TABULEIRO * a_frente * no_tabuleiro
}

/// A nota da v33: a da v32 mais os peões para quem está à frente, só no final (v33 R2).
#[must_use]
pub fn nota_da_v33(posicao: &Posicao, eu: Cor) -> i32 {
    let tabuleiro = &posicao.tabuleiro;
    nota_da_v32(posicao, eu)
        + i32::from(no_final(tabuleiro)) * peoes_para_quem_esta_a_frente(tabuleiro, eu)
}

/// Os ajustes com que a v33 joga: tudo da v32, com a nota da v33 (v33 R2).
pub const AJUSTES_DA_V33: Ajustes = Ajustes {
    avaliacao: nota_da_v33,
    ..AJUSTES_DA_V32
};

#[cfg(test)]
mod testes {
    use super::*;

    type Erro = Box<dyn std::error::Error>;

    fn com_os_peoes(fen: &str, eu: Cor) -> Result<i32, Erro> {
        Ok(peoes_para_quem_esta_a_frente(
            &Posicao::de_fen(fen)?.tabuleiro,
            eu,
        ))
    }

    // v33 R1: com uma torre a mais e 6 peões no tabuleiro, as brancas ganham 30.
    #[test]
    fn quem_esta_a_frente_ganha_com_os_peoes() -> Result<(), Erro> {
        let fen = "6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1";

        let notas = (
            com_os_peoes(fen, Cor::Brancas)?,
            com_os_peoes(fen, Cor::Pretas)?,
        );

        assert_eq!(notas, (30, -30));
        Ok(())
    }

    // v33 R1: depois de trocar um par de peões (4 no tabuleiro), as brancas ganham só 20: a
    // troca ajudou as pretas, que estão atrás.
    #[test]
    fn trocar_peoes_ajuda_quem_esta_atras() -> Result<(), Erro> {
        let nota = com_os_peoes("6k1/6pp/8/8/8/8/6PP/3R2K1 w - - 0 1", Cor::Pretas)?;

        assert_eq!(nota, -20);
        Ok(())
    }

    // v33 R1: com material igual, os peões não contam.
    #[test]
    fn com_material_igual_nao_conta() -> Result<(), Erro> {
        let nota = com_os_peoes("3r2k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1", Cor::Brancas)?;

        assert_eq!(nota, 0);
        Ok(())
    }

    // v33 R2: no final, a nota da v33 é a da v32 mais os peões para quem está à frente.
    #[test]
    fn a_nota_da_v33_e_a_da_v32_mais_os_peoes() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1")?;

        let nota = nota_da_v33(&posicao, Cor::Brancas);

        assert_eq!(nota, nota_da_v32(&posicao, Cor::Brancas) + 30);
        Ok(())
    }

    // v33 R2: fora do final (com as damas e muitas peças), os peões não contam.
    #[test]
    fn fora_do_final_os_peoes_nao_contam() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("rnbqkbn1/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w - - 0 1")?;

        let nota = nota_da_v33(&posicao, Cor::Brancas);

        assert_eq!(nota, nota_da_v32(&posicao, Cor::Brancas));
        Ok(())
    }
}
