//! v36 · Com material a mais, trocar peças (*Xadrez Vitorioso: Finais*, p. 141 e 283).
//! Ficha da v36 em `docs/ENSINAMENTOS.md`. É a outra metade da v34: lá, quem está à frente
//! guarda os peões; aqui, ele quer trocar as peças.

use crate::conhecimento::guardar_peoes::{AJUSTES_DA_V34, com_poucas_pecas, nota_da_v34, peoes};
use crate::conhecimento::pensar::Ajustes;
use crate::conhecimento::trocar_peoes::material;
use crate::regras::cor::Cor;
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// Os pontos de peças (sem os peões) dos dois lados juntos no limite do final de verdade
/// (v34 R1: até 8 de cada lado).
const PECAS_DO_FINAL_DE_VERDADE: i32 = 16;

/// Quanto vale cada ponto de vantagem, por ponto de peça que saiu (v36 R1): escolha nossa.
const POR_PONTO_E_POR_PECA_QUE_SAIU: i32 = 2;

/// Até quantos pontos de vantagem contam (v36 R1): mais que isso não salta a nota.
const VANTAGEM_MAXIMA: i32 = 3;

/// Trocar peças: 2 × a vantagem de material (até 3) × os pontos de peças que já saíram (v36 R1).
#[must_use]
pub fn trocar_pecas(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    let vantagem = (material(tabuleiro, eu) - material(tabuleiro, eu.oposta()))
        .clamp(-VANTAGEM_MAXIMA, VANTAGEM_MAXIMA);
    let pecas = |cor| material(tabuleiro, cor) - peoes(tabuleiro, cor);
    let que_sairam = PECAS_DO_FINAL_DE_VERDADE - pecas(Cor::Brancas) - pecas(Cor::Pretas);
    POR_PONTO_E_POR_PECA_QUE_SAIU * vantagem * que_sairam
}

/// A nota da v36: a da v34 mais as trocas, só no final de verdade (v36 R2).
#[must_use]
pub fn nota_da_v36(posicao: &Posicao, eu: Cor) -> i32 {
    let tabuleiro = &posicao.tabuleiro;
    nota_da_v34(posicao, eu) + i32::from(com_poucas_pecas(tabuleiro)) * trocar_pecas(tabuleiro, eu)
}

/// Os ajustes com que a v36 joga: tudo da v34, com a nota da v36 (v36 R2).
pub const AJUSTES_DA_V36: Ajustes = Ajustes {
    avaliacao: nota_da_v36,
    ..AJUSTES_DA_V34
};

#[cfg(test)]
mod testes {
    use super::*;

    type Erro = Box<dyn std::error::Error>;

    fn tabuleiro(fen: &str) -> Result<Tabuleiro, Erro> {
        Ok(Posicao::de_fen(fen)?.tabuleiro)
    }

    // v36 R1: torre e 3 peões contra torre e 2 (vantagem 1, 10 pontos de peças): só +12.
    #[test]
    fn com_as_torres_vale_pouco() -> Result<(), Erro> {
        let posicao = tabuleiro("3r2k1/6pp/8/8/8/8/5PPP/3R2K1 w - - 0 1")?;

        let notas = (
            trocar_pecas(&posicao, Cor::Brancas),
            trocar_pecas(&posicao, Cor::Pretas),
        );

        assert_eq!(notas, (12, -12));
        Ok(())
    }

    // v36 R1: trocadas as torres, quem está à frente fica com +32.
    #[test]
    fn trocar_as_torres_ajuda_quem_esta_a_frente() -> Result<(), Erro> {
        let posicao = tabuleiro("6k1/6pp/8/8/8/8/5PPP/6K1 w - - 0 1")?;

        let nota = trocar_pecas(&posicao, Cor::Brancas);

        assert_eq!(nota, 32);
        Ok(())
    }

    // v36 R1: com material igual, as trocas não contam.
    #[test]
    fn com_material_igual_nao_conta() -> Result<(), Erro> {
        let posicao = tabuleiro("3r2k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1")?;

        let nota = trocar_pecas(&posicao, Cor::Brancas);

        assert_eq!(nota, 0);
        Ok(())
    }

    // v36 R1: com uma torre a mais (vantagem 5, limitada a 3) e 5 pontos de peças: +66.
    #[test]
    fn a_vantagem_conta_ate_tres() -> Result<(), Erro> {
        let posicao = tabuleiro("6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1")?;

        let nota = trocar_pecas(&posicao, Cor::Brancas);

        assert_eq!(nota, 66);
        Ok(())
    }

    // v36 R2: no final de verdade, a nota da v36 é a da v34 mais as trocas.
    #[test]
    fn a_nota_da_v36_e_a_da_v34_mais_as_trocas() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1")?;

        let nota = nota_da_v36(&posicao, Cor::Brancas);

        assert_eq!(nota, nota_da_v34(&posicao, Cor::Brancas) + 66);
        Ok(())
    }

    // v36 R2: com muitas peças, as trocas não contam.
    #[test]
    fn fora_do_final_de_verdade_as_trocas_nao_contam() -> Result<(), Erro> {
        let posicao =
            Posicao::de_fen("r1b1kb2/pppppppp/2n2n2/8/8/2N2N2/PPPPPPPP/R1B1KB1R w - - 0 1")?;

        let nota = nota_da_v36(&posicao, Cor::Brancas);

        assert_eq!(nota, nota_da_v34(&posicao, Cor::Brancas));
        Ok(())
    }
}
