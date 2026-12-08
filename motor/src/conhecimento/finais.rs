//! v30 · A torre atrás do peão passado (*Xadrez Vitorioso: Finais*, cap. 4, p. 97 e 99).
//! Ficha da v30 em `docs/ENSINAMENTOS.md`.

use crate::conhecimento::nota_numa_passada::{Peoes, passados};
use crate::conhecimento::nota_rapida::{Lado, no_final, quantas};
use crate::conhecimento::pensar::Ajustes;
use crate::conhecimento::rede::{AJUSTES_DA_V29, nota_da_v28};
use crate::regras::cor::Cor;
use crate::regras::mapas::{Direcao, casas, raio};
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// O lado de onde o peão de cada cor veio: de baixo (brancas) ou de cima (pretas).
const ATRAS_DO_PEAO: [Direcao; 2] = [(0, -1), (0, 1)];

/// Quantas torres minhas estão atrás de um peão passado, menos as dele (v30 R1 e R2).
/// O raio para trás do peão para na primeira peça: só conta a torre sem nada no meio.
#[must_use]
pub fn torres_atras_dos_passados(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    let torres = |cor| tabuleiro.mapa(Peca::nova(TipoDePeca::Torre, cor));
    let (minhas, dele) = (torres(eu), torres(eu.oposta()));
    [Cor::Brancas, Cor::Pretas]
        .into_iter()
        .map(|cor| {
            let lado = Lado::de(tabuleiro, cor, false);
            casas(passados(&lado, &Peoes::de(&lado)))
                .map(|peao| {
                    let atras = raio(peao, ATRAS_DO_PEAO[cor.indice()], lado.ocupadas);
                    quantas(atras & minhas) - quantas(atras & dele)
                })
                .sum::<i32>()
        })
        .sum()
}

/// Quanto vale cada torre atrás de um peão passado. O livro não dá número: é o mesmo valor
/// da torre em coluna aberta (v7, *Estratégias* p. 59), escolha nossa (v30 R3).
pub const TORRE_ATRAS_DO_PEAO_PASSADO: i32 = 20;

/// O termo da v30 na nota: cada torre atrás de um peão passado, só no final (v30 R3).
#[must_use]
pub fn torre_atras_no_final(posicao: &Posicao, eu: Cor) -> i32 {
    let tabuleiro = &posicao.tabuleiro;
    TORRE_ATRAS_DO_PEAO_PASSADO
        * i32::from(no_final(tabuleiro))
        * torres_atras_dos_passados(tabuleiro, eu)
}

/// A nota da v30: a da v29 (a da v25 com a rede da v27 e o freio de ±30) mais a torre atrás
/// do peão passado (v30 R4).
#[must_use]
pub fn nota_da_v30(posicao: &Posicao, eu: Cor) -> i32 {
    nota_da_v28(posicao, eu) + torre_atras_no_final(posicao, eu)
}

/// Os ajustes com que a v30 joga: tudo da v29, com a nota da v30 (v30 R4).
pub const AJUSTES_DA_V30: Ajustes = Ajustes {
    avaliacao: nota_da_v30,
    ..AJUSTES_DA_V29
};

#[cfg(test)]
mod testes {
    use super::*;

    type Erro = Box<dyn std::error::Error>;

    fn torres_atras(fen: &str, eu: Cor) -> Result<i32, Erro> {
        Ok(torres_atras_dos_passados(
            &Posicao::de_fen(fen)?.tabuleiro,
            eu,
        ))
    }

    // v30 R1: a torre de b1 está atrás do peão passado branco de b7, e empurra ele.
    #[test]
    fn a_torre_atras_do_meu_peao_passado_conta() -> Result<(), Erro> {
        let fen = "8/1P6/8/8/8/8/8/1R2K2k w - - 0 1";

        let das_brancas = torres_atras(fen, Cor::Brancas)?;
        let das_pretas = torres_atras(fen, Cor::Pretas)?;

        assert_eq!((das_brancas, das_pretas), (1, -1));
        Ok(())
    }

    // v30 R1: a torre de b8 está atrás do peão passado preto de b5 (ele vem de cima) e o persegue.
    #[test]
    fn a_torre_atras_do_peao_passado_dele_conta() -> Result<(), Erro> {
        let fen = "1R6/8/8/1p6/8/8/8/4K2k w - - 0 1";

        let atras = torres_atras(fen, Cor::Brancas)?;

        assert_eq!(atras, 1);
        Ok(())
    }

    // v30 R1: a torre de b1 está à frente do peão preto de b5, não atrás.
    #[test]
    fn a_torre_a_frente_do_peao_nao_conta() -> Result<(), Erro> {
        let fen = "8/8/8/1p6/8/8/8/1R2K2k w - - 0 1";

        let atras = torres_atras(fen, Cor::Brancas)?;

        assert_eq!(atras, 0);
        Ok(())
    }

    // v30 R1: o peão de b5 tem um peão preto à frente, em b6: não é passado.
    #[test]
    fn atras_de_peao_que_nao_e_passado_nao_conta() -> Result<(), Erro> {
        let fen = "8/8/1p6/1P6/8/8/8/1R2K2k w - - 0 1";

        let atras = torres_atras(fen, Cor::Brancas)?;

        assert_eq!(atras, 0);
        Ok(())
    }

    // v30 R2: o cavalo em b4 corta a torre de b1 do peão de b7.
    #[test]
    fn uma_peca_no_meio_corta_a_torre_do_peao() -> Result<(), Erro> {
        let fen = "8/1P6/8/8/1N6/8/8/1R2K2k w - - 0 1";

        let atras = torres_atras(fen, Cor::Brancas)?;

        assert_eq!(atras, 0);
        Ok(())
    }

    // v30 R3: no final, a torre minha atrás do peão passado vale +20; a dele, −20.
    #[test]
    fn no_final_a_torre_atras_vale_vinte() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("8/1P6/8/8/8/8/8/1R2K2k w - - 0 1")?;

        let notas = (
            torre_atras_no_final(&posicao, Cor::Brancas),
            torre_atras_no_final(&posicao, Cor::Pretas),
        );

        assert_eq!(notas, (20, -20));
        Ok(())
    }

    // v30 R3: com as damas e muitas peças, não é final, e o termo vale 0.
    #[test]
    fn fora_do_final_o_termo_vale_zero() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("rnbqkbnr/1P6/8/8/8/8/8/1RBQKBNR w - - 0 1")?;

        let nota = torre_atras_no_final(&posicao, Cor::Brancas);

        assert_eq!(nota, 0);
        Ok(())
    }

    // v30 R4: a nota da v30 é a da v29 (a nota da v28) mais o termo da torre atrás.
    #[test]
    fn a_nota_da_v30_e_a_da_v29_mais_a_torre_atras() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("8/1P6/8/8/8/8/8/1R2K2k w - - 0 1")?;

        let notas = [Cor::Brancas, Cor::Pretas].map(|eu| nota_da_v30(&posicao, eu));

        assert_eq!(
            notas,
            [
                nota_da_v28(&posicao, Cor::Brancas) + 20,
                nota_da_v28(&posicao, Cor::Pretas) - 20
            ]
        );
        Ok(())
    }
}
