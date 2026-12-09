//! v38 · A rede treinada de novo, com freio de 75: as posições de autojogo da nuvem da v25 e
//! da v27 à v37. Ficha da v38 em `docs/ENSINAMENTOS.md`.

use crate::conhecimento::finais::torre_atras_no_final;
use crate::conhecimento::guardar_peoes::{com_poucas_pecas, guardar_peoes};
use crate::conhecimento::nota_rapida::no_final;
use crate::conhecimento::pacote_dos_finais::{
    mate_basico, peao_fora_do_quadrado, rei_acompanha_o_peao, rei_na_frente_do_peao,
};
use crate::conhecimento::pensar::Ajustes;
use crate::conhecimento::rede::{Rede, nota_com_freio};
use crate::conhecimento::rei_contra_o_peao::rei_contra_o_peao;
use crate::conhecimento::trocar_pecas::{AJUSTES_DA_V36, trocar_pecas};
use crate::regras::cor::Cor;
use crate::regras::posicao::Posicao;
use std::sync::LazyLock;

/// Até quanto a rede da v38 pode corrigir a nota da v25, em centipeões, para cada lado (v38 R3),
/// escolhido pelos duelos contra a v36: 30 empatou, 50 e 100 ganharam menos que 75.
pub const FREIO_DA_V38: i32 = 75;

/// A rede da v38, treinada com 4,95 milhões de posições de autojogo da nuvem (v38 R2). Um arquivo
/// estragado vira a rede zerada; o teste da v38 confere o arquivo.
pub static REDE_DA_V38: LazyLock<Rede> =
    LazyLock::new(|| Rede::de_bytes(include_bytes!("redes/v38.rede")).unwrap_or_default());

/// Os termos dos finais da v30 à v36, sem a nota da v28 por baixo (v38 R1): a torre atrás do
/// peão (v30), o pacote dos finais (v31), o rei contra o peão (v32), guardar os peões (v34) e
/// trocar peças (v36).
#[must_use]
pub fn termos_dos_finais(posicao: &Posicao, eu: Cor) -> i32 {
    let tabuleiro = &posicao.tabuleiro;
    let do_rei_e_do_peao = rei_acompanha_o_peao(tabuleiro, eu)
        + rei_na_frente_do_peao(tabuleiro, eu)
        + rei_contra_o_peao(tabuleiro, eu);
    let do_material = guardar_peoes(tabuleiro, eu) + trocar_pecas(tabuleiro, eu);
    torre_atras_no_final(posicao, eu)
        + mate_basico(tabuleiro, eu)
        + i32::from(no_final(tabuleiro)) * do_rei_e_do_peao
        + peao_fora_do_quadrado(posicao, eu)
        + i32::from(com_poucas_pecas(tabuleiro)) * do_material
}

/// A nota da v38: a da v25 com a correção da rede da v38, cortada em ±75, mais os termos dos
/// finais (v38 R3).
#[must_use]
pub fn nota_da_v38(posicao: &Posicao, eu: Cor) -> i32 {
    nota_com_freio(&REDE_DA_V38, FREIO_DA_V38, posicao, eu) + termos_dos_finais(posicao, eu)
}

/// Os ajustes com que a v38 joga: tudo da v36, com a nota da v38 (v38 R4).
pub const AJUSTES_DA_V38: Ajustes = Ajustes {
    avaliacao: nota_da_v38,
    ..AJUSTES_DA_V36
};

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::rede::{REDE_DA_V27, nota_com_freio, nota_da_v28};
    use crate::conhecimento::trocar_pecas::nota_da_v36;

    type Erro = Box<dyn std::error::Error>;

    /// Posições de abertura, meio-jogo e finais, com termos dos finais ligados.
    const POSICOES: [&str; 6] = [
        "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4",
        "1rr5/3bkpp1/5n2/7p/1qNp4/3P1N1P/PP2PPPQ/3K1B1R b - - 4 21",
        "8/N4Kp1/4n2p/1pk4P/8/8/5P2/8 b - - 16 56",
        "3r2k1/6pp/8/8/8/8/5PPP/3R2K1 w - - 0 1",
        "8/8/1k6/4P3/8/8/4K3/3R4 w - - 0 1",
        "6k1/5ppp/8/8/8/8/5PPP/3R2K1 b - - 0 1",
    ];

    fn posicoes() -> Result<Vec<Posicao>, Erro> {
        POSICOES
            .iter()
            .map(|fen| Ok(Posicao::de_fen(fen)?))
            .collect()
    }

    /// A nota de cada posição, para as brancas e para as pretas.
    fn notas(posicoes: &[Posicao], nota: impl Fn(&Posicao, Cor) -> i32) -> Vec<i32> {
        posicoes
            .iter()
            .flat_map(|posicao| [Cor::Brancas, Cor::Pretas].map(|eu| nota(posicao, eu)))
            .collect()
    }

    // v38 R1: os termos dos finais somados à nota da v28 dão a nota da v36.
    #[test]
    fn os_finais_somados_a_v28_dao_a_v36() -> Result<(), Erro> {
        let posicoes = posicoes()?;

        let somadas: Vec<i32> = notas(&posicoes, |posicao, eu| {
            nota_da_v28(posicao, eu) + termos_dos_finais(posicao, eu)
        });

        assert_eq!(somadas, notas(&posicoes, nota_da_v36));
        Ok(())
    }

    // v38 R2: a rede da v38 é a do arquivo, e não é a da v27.
    #[test]
    fn a_rede_da_v38_e_a_do_arquivo() -> Result<(), Erro> {
        let do_arquivo = Rede::de_bytes(include_bytes!("redes/v38.rede"))?;

        assert_eq!(*REDE_DA_V38, do_arquivo);
        assert_ne!(*REDE_DA_V38, *REDE_DA_V27);
        Ok(())
    }

    // v38 R3: a nota da v38 é a da v25 com a rede nova e freio de 75, mais os finais.
    #[test]
    fn a_nota_da_v38_e_a_rede_nova_com_freio_de_75_mais_os_finais() -> Result<(), Erro> {
        let posicoes = posicoes()?;

        let esperadas = notas(&posicoes, |posicao, eu| {
            nota_com_freio(&REDE_DA_V38, 75, posicao, eu) + termos_dos_finais(posicao, eu)
        });

        assert_eq!(notas(&posicoes, nota_da_v38), esperadas);
        Ok(())
    }
}
