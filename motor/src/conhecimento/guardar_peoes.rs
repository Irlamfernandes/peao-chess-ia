//! v34 · Não trocar peões, só no final de verdade (*Xadrez Vitorioso: Finais*, p. 141).
//! Ficha da v34 em `docs/ENSINAMENTOS.md`. Corrige a v33, que agia em toda posição sem damas
//! e saltava no material igual.

use crate::conhecimento::pensar::Ajustes;
use crate::conhecimento::rei_contra_o_peao::{AJUSTES_DA_V32, nota_da_v32};
use crate::conhecimento::trocar_peoes::material;
use crate::regras::cor::Cor;
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// Os pontos de peças (sem os peões) que cada lado pode ter no final de verdade (v7 R9).
const PECAS_DO_FINAL_DE_VERDADE: i32 = 8;

/// Quanto vale cada ponto de vantagem, por peão no tabuleiro (v34 R2): escolha nossa.
const POR_PONTO_E_POR_PEAO: i32 = 2;

/// Até quantos pontos de vantagem contam (v34 R2): mais que isso não salta a nota.
const VANTAGEM_MAXIMA: i32 = 3;

/// Se cada lado tem no máximo 8 pontos de peças, sem contar os peões (v34 R1).
#[must_use]
pub fn com_poucas_pecas(tabuleiro: &Tabuleiro) -> bool {
    [Cor::Brancas, Cor::Pretas]
        .into_iter()
        .all(|cor| material(tabuleiro, cor) - peoes(tabuleiro, cor) <= PECAS_DO_FINAL_DE_VERDADE)
}

/// Quantos peões a cor tem.
pub(crate) fn peoes(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    let mapa = tabuleiro.mapa(Peca::nova(TipoDePeca::Peao, cor));
    i32::try_from(mapa.count_ones()).unwrap_or_default()
}

/// Os peões guardados: 2 × a vantagem de material (até 3) × os peões no tabuleiro (v34 R2).
#[must_use]
pub fn guardar_peoes(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    let vantagem = (material(tabuleiro, eu) - material(tabuleiro, eu.oposta()))
        .clamp(-VANTAGEM_MAXIMA, VANTAGEM_MAXIMA);
    let no_tabuleiro = peoes(tabuleiro, Cor::Brancas) + peoes(tabuleiro, Cor::Pretas);
    POR_PONTO_E_POR_PEAO * vantagem * no_tabuleiro
}

/// A nota da v34: a da v32 mais os peões guardados, só no final de verdade (v34 R3).
#[must_use]
pub fn nota_da_v34(posicao: &Posicao, eu: Cor) -> i32 {
    let tabuleiro = &posicao.tabuleiro;
    nota_da_v32(posicao, eu) + i32::from(com_poucas_pecas(tabuleiro)) * guardar_peoes(tabuleiro, eu)
}

/// Os ajustes com que a v34 joga: tudo da v32, com a nota da v34 (v34 R3).
pub const AJUSTES_DA_V34: Ajustes = Ajustes {
    avaliacao: nota_da_v34,
    ..AJUSTES_DA_V32
};

#[cfg(test)]
mod testes {
    use super::*;

    type Erro = Box<dyn std::error::Error>;

    fn tabuleiro(fen: &str) -> Result<Tabuleiro, Erro> {
        Ok(Posicao::de_fen(fen)?.tabuleiro)
    }

    // v34 R1: torre contra peões é final de verdade.
    #[test]
    fn com_poucas_pecas_e_final_de_verdade() -> Result<(), Erro> {
        let posicao = tabuleiro("6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1")?;

        assert!(com_poucas_pecas(&posicao));
        Ok(())
    }

    // v34 R1: sem damas, mas com torres, bispos e cavalos, ainda não é final de verdade.
    #[test]
    fn sem_damas_mas_com_muitas_pecas_nao_e() -> Result<(), Erro> {
        let posicao = tabuleiro("r1b1kb1r/pppppppp/2n2n2/8/8/2N2N2/PPPPPPPP/R1B1KB1R w - - 0 1")?;

        assert!(!com_poucas_pecas(&posicao));
        Ok(())
    }

    // v34 R2: torre e 3 peões contra torre e 2 (vantagem 1, 5 peões): só +10.
    #[test]
    fn um_peao_a_mais_vale_pouco() -> Result<(), Erro> {
        let com_as_torres = tabuleiro("3r2k1/6pp/8/8/8/8/5PPP/3R2K1 w - - 0 1")?;

        let notas = (
            guardar_peoes(&com_as_torres, Cor::Brancas),
            guardar_peoes(&com_as_torres, Cor::Pretas),
        );

        assert_eq!(notas, (10, -10));
        Ok(())
    }

    // v34 R2: trocando um par de peões (3 no tabuleiro), quem está à frente fica com só +6.
    #[test]
    fn trocar_peoes_ajuda_quem_esta_atras() -> Result<(), Erro> {
        let posicao = tabuleiro("3r2k1/7p/8/8/8/8/6PP/3R2K1 w - - 0 1")?;

        let nota = guardar_peoes(&posicao, Cor::Pretas);

        assert_eq!(nota, -6);
        Ok(())
    }

    // v34 R2: com uma torre a mais (vantagem 5, limitada a 3) e 6 peões: +36.
    #[test]
    fn a_vantagem_conta_ate_tres() -> Result<(), Erro> {
        let posicao = tabuleiro("6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1")?;

        let nota = guardar_peoes(&posicao, Cor::Brancas);

        assert_eq!(nota, 36);
        Ok(())
    }

    // v34 R2: com material igual, os peões não contam.
    #[test]
    fn com_material_igual_nao_conta() -> Result<(), Erro> {
        let posicao = tabuleiro("3r2k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1")?;

        let nota = guardar_peoes(&posicao, Cor::Brancas);

        assert_eq!(nota, 0);
        Ok(())
    }

    // v34 R3: no final de verdade, a nota da v34 é a da v32 mais os peões guardados.
    #[test]
    fn a_nota_da_v34_e_a_da_v32_mais_os_peoes() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1")?;

        let nota = nota_da_v34(&posicao, Cor::Brancas);

        assert_eq!(nota, nota_da_v32(&posicao, Cor::Brancas) + 36);
        Ok(())
    }

    // v34 R3: sem damas, mas com muitas peças, os peões não contam (o defeito da v33).
    #[test]
    fn fora_do_final_de_verdade_os_peoes_nao_contam() -> Result<(), Erro> {
        let posicao =
            Posicao::de_fen("r1b1kb2/pppppppp/2n2n2/8/8/2N2N2/PPPPPPPP/R1B1KB1R w - - 0 1")?;

        let nota = nota_da_v34(&posicao, Cor::Brancas);

        assert_eq!(nota, nota_da_v32(&posicao, Cor::Brancas));
        Ok(())
    }
}
