//! v37 · O resto do livro de finais, em pacote (*Xadrez Vitorioso: Finais*, p. 42, 103, 180,
//! 206 e 291). Ficha da v37 em `docs/ENSINAMENTOS.md`.

use crate::conhecimento::guardar_peoes::{com_poucas_pecas, peoes};
use crate::conhecimento::nota_rapida::Lado;
use crate::conhecimento::pacote_dos_finais::{distancia, passados_da_cor};
use crate::conhecimento::pensar::Ajustes;
use crate::conhecimento::trocar_pecas::{AJUSTES_DA_V36, nota_da_v36};
use crate::conhecimento::trocar_peoes::material;
use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::mapas::{Mapa, casas};
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// Quanto vale ter a oposição (v37 R1): escolha nossa.
const OPOSICAO: i32 = 10;

/// Quanto vale cada peão passado com o rei dele cortado pela torre (v37 R2): escolha nossa.
const REI_CORTADO: i32 = 15;

/// Quanto perde cada cavalo na borda (v37 R4): escolha nossa.
const CAVALO_NA_BORDA: i32 = 8;

/// Como no mate básico (v31 R1): 10 por casa de borda e de aproximação, com 8 de distância
/// máxima entre os reis (v37 R5).
const PELA_BORDA_E_PELA_APROXIMACAO: i32 = 10;
const DISTANCIA_MAXIMA_DOS_REIS: i32 = 8;

/// Com bispo errado, a nota é dividida por 8: perto do empate (v37 R6).
const DIVISOR_DO_BISPO_ERRADO: i32 = 8;

/// Os pontos do bispo (v1), para saber se ele é a única peça do lado.
const PONTOS_DO_BISPO: i32 = 3;

/// A coluna a inteira; deslocada, dá as outras colunas.
const COLUNA_A: Mapa = 0x0101_0101_0101_0101;

/// A borda do tabuleiro: colunas a e h, fileiras 1 e 8.
const BORDA: Mapa = COLUNA_A | (COLUNA_A << 7) | 0xFF | (0xFF << 56);

/// A fileira em que o peão de cada cor promove (brancas na 8ª, pretas na 1ª).
const FILEIRA_DA_PROMOCAO: [u8; 2] = [7, 0];

/// A oposição: só com reis e peões, os reis cara a cara com uma casa entre eles; quem não tem a
/// vez ganha (v37 R1).
#[must_use]
pub fn oposicao(posicao: &Posicao, eu: Cor) -> i32 {
    let tabuleiro = &posicao.tabuleiro;
    let reis = tabuleiro
        .casa_do_rei(Cor::Brancas)
        .zip(tabuleiro.casa_do_rei(Cor::Pretas));
    let cara_a_cara = reis.is_some_and(|(branco, preto)| {
        let colunas = branco.coluna().abs_diff(preto.coluna());
        let fileiras = branco.fileira().abs_diff(preto.fileira());
        (colunas.min(fileiras), colunas.max(fileiras)) == (0, 2)
    });
    let sinal = 1 - 2 * i32::from(posicao.vez == eu);
    OPOSICAO * i32::from(so_reis_e_peoes(tabuleiro) & cara_a_cara) * sinal
}

/// Se só há reis e peões no tabuleiro.
fn so_reis_e_peoes(tabuleiro: &Tabuleiro) -> bool {
    [Cor::Brancas, Cor::Pretas]
        .into_iter()
        .all(|cor| material(tabuleiro, cor) == peoes(tabuleiro, cor))
}

/// O rei cortado: cada peão passado meu com uma torre minha numa coluna entre o rei dele e o
/// peão (v37 R2).
#[must_use]
pub fn rei_cortado(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    REI_CORTADO * (cortados(tabuleiro, eu) - cortados(tabuleiro, eu.oposta()))
}

/// Quantos peões passados da cor têm o rei do outro lado cortado por uma torre dela (p. 103).
fn cortados(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    let torres = tabuleiro.mapa(Peca::nova(TipoDePeca::Torre, cor));
    tabuleiro.casa_do_rei(cor.oposta()).map_or(0, |rei| {
        casas(passados_da_cor(tabuleiro, cor))
            .filter(|&peao| torres & colunas_entre(rei, peao) != 0)
            .map(|_| 1)
            .sum()
    })
}

/// As colunas entre as de duas casas, sem contar as delas.
fn colunas_entre(uma: Casa, outra: Casa) -> Mapa {
    let (menor, maior) = (
        uma.coluna().min(outra.coluna()),
        uma.coluna().max(outra.coluna()),
    );
    (menor + 1..maior).fold(0, |mapa, coluna| mapa | (COLUNA_A << coluna))
}

/// O bispo errado, de qualquer lado (v37 R3).
#[must_use]
pub fn bispo_errado(tabuleiro: &Tabuleiro) -> bool {
    bispo_errado_de(tabuleiro, Cor::Brancas) | bispo_errado_de(tabuleiro, Cor::Pretas)
}

/// Se o lado forte tem só o bispo e peões-torre de uma coluna, o bispo não é da cor da casa de
/// promoção e o rei sozinho do outro lado está ao lado dela (p. 180).
fn bispo_errado_de(tabuleiro: &Tabuleiro, forte: Cor) -> bool {
    let fraco = forte.oposta();
    let peoes_dele = tabuleiro.mapa(Peca::nova(TipoDePeca::Peao, forte));
    let bispos = tabuleiro.mapa(Peca::nova(TipoDePeca::Bispo, forte));
    let so_o_rei = tabuleiro.ocupadas_por(fraco).is_power_of_two();
    let pecas = material(tabuleiro, forte) - peoes(tabuleiro, forte);
    let so_o_bispo = (pecas == PONTOS_DO_BISPO) & bispos.is_power_of_two();
    let promocao = coluna_de_borda(peoes_dele)
        .and_then(|coluna| Casa::de_coordenadas(coluna, FILEIRA_DA_PROMOCAO[forte.indice()]).ok());
    let errado = promocao
        .zip(casas(bispos).next())
        .zip(tabuleiro.casa_do_rei(fraco))
        .is_some_and(|((casa, bispo), rei)| {
            (cor_da_casa(casa) != cor_da_casa(bispo)) & (distancia(rei, casa) <= 1)
        });
    so_o_rei & so_o_bispo & errado
}

/// A coluna de borda (a ou h) em que estão todos os peões; nenhuma, se não estão.
fn coluna_de_borda(peoes: Mapa) -> Option<u8> {
    casas(peoes)
        .next()
        .map(Casa::coluna)
        .filter(|&coluna| coluna % 7 == 0)
        .filter(|&coluna| peoes & !(COLUNA_A << coluna) == 0)
}

/// A cor da casa: 0 para as escuras, 1 para as claras.
const fn cor_da_casa(casa: Casa) -> u8 {
    (casa.coluna() + casa.fileira()) % 2
}

/// O cavalo na borda: cada um meu tira, cada um dele soma (v37 R4).
#[must_use]
pub fn cavalo_na_borda(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    CAVALO_NA_BORDA * (na_borda(tabuleiro, eu.oposta()) - na_borda(tabuleiro, eu))
}

/// Quantos cavalos da cor estão na borda.
fn na_borda(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    let cavalos = tabuleiro.mapa(Peca::nova(TipoDePeca::Cavalo, cor)) & BORDA;
    i32::try_from(cavalos.count_ones()).unwrap_or_default()
}

/// A dama contra a torre: empurrar para a borda o rei que só tem a torre (v37 R5).
#[must_use]
pub fn dama_contra_torre(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    empurrar(tabuleiro, eu) - empurrar(tabuleiro, eu.oposta())
}

/// O que o lado da dama ganha empurrando o rei que só tem a torre (p. 291).
fn empurrar(tabuleiro: &Tabuleiro, forte: Cor) -> i32 {
    let fraco = forte.oposta();
    let so_a_torre = (tabuleiro.ocupadas_por(fraco).count_ones() == 2)
        & (tabuleiro.mapa(Peca::nova(TipoDePeca::Torre, fraco)) != 0);
    let com_a_dama = tabuleiro.mapa(Peca::nova(TipoDePeca::Dama, forte)) != 0;
    let reis = tabuleiro
        .casa_do_rei(forte)
        .zip(tabuleiro.casa_do_rei(fraco));
    let empurra = reis.map_or(0, |(meu, dele)| {
        Lado::distancia_ao_centro(dele) + DISTANCIA_MAXIMA_DOS_REIS - distancia(meu, dele)
    });
    PELA_BORDA_E_PELA_APROXIMACAO * i32::from(so_a_torre & com_a_dama) * empurra
}

/// A nota da v37: a da v36 mais a oposição, a dama contra a torre e, no final de verdade, o rei
/// cortado e o cavalo na borda; com bispo errado, dividida por 8 (v37 R6).
#[must_use]
pub fn nota_da_v37(posicao: &Posicao, eu: Cor) -> i32 {
    let tabuleiro = &posicao.tabuleiro;
    let do_final = rei_cortado(tabuleiro, eu) + cavalo_na_borda(tabuleiro, eu);
    let soma = nota_da_v36(posicao, eu)
        + oposicao(posicao, eu)
        + i32::from(com_poucas_pecas(tabuleiro)) * do_final
        + dama_contra_torre(tabuleiro, eu);
    soma / (1 + (DIVISOR_DO_BISPO_ERRADO - 1) * i32::from(bispo_errado(tabuleiro)))
}

/// Os ajustes com que a v37 joga: tudo da v36, com a nota da v37 (v37 R6).
pub const AJUSTES_DA_V37: Ajustes = Ajustes {
    avaliacao: nota_da_v37,
    ..AJUSTES_DA_V36
};

#[cfg(test)]
mod testes {
    use super::*;

    type Erro = Box<dyn std::error::Error>;

    fn tabuleiro(fen: &str) -> Result<Tabuleiro, Erro> {
        Ok(Posicao::de_fen(fen)?.tabuleiro)
    }

    // v37 R1: reis cara a cara; quem tem a vez cede a oposição.
    #[test]
    fn quem_nao_tem_a_vez_tem_a_oposicao() -> Result<(), Erro> {
        let vez_das_brancas = Posicao::de_fen("8/8/4k3/8/4K3/4P3/8/8 w - - 0 1")?;
        let vez_das_pretas = Posicao::de_fen("8/8/4k3/8/4K3/4P3/8/8 b - - 0 1")?;

        let notas = (
            oposicao(&vez_das_brancas, Cor::Brancas),
            oposicao(&vez_das_brancas, Cor::Pretas),
            oposicao(&vez_das_pretas, Cor::Brancas),
        );

        assert_eq!(notas, (-10, 10, 10));
        Ok(())
    }

    // v37 R1: com três casas entre os reis, ou na diagonal, não há oposição.
    #[test]
    fn reis_longe_nao_tem_oposicao() -> Result<(), Erro> {
        let longe = Posicao::de_fen("8/4k3/8/8/4K3/4P3/8/8 w - - 0 1")?;
        let na_diagonal = Posicao::de_fen("8/8/6k1/8/4K3/4P3/8/8 w - - 0 1")?;

        let notas = (
            oposicao(&longe, Cor::Brancas),
            oposicao(&na_diagonal, Cor::Brancas),
        );

        assert_eq!(notas, (0, 0));
        Ok(())
    }

    // v37 R1: com peças no tabuleiro, a oposição não conta.
    #[test]
    fn com_pecas_a_oposicao_nao_conta() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("8/8/4k3/8/4K3/4P3/8/R7 w - - 0 1")?;

        let nota = oposicao(&posicao, Cor::Brancas);

        assert_eq!(nota, 0);
        Ok(())
    }

    // v37 R2: a torre entre o rei dele e o meu peão passado corta o rei.
    #[test]
    fn a_torre_corta_o_rei_do_peao() -> Result<(), Erro> {
        let posicao = tabuleiro("8/8/1k6/4P3/8/8/4K3/3R4 w - - 0 1")?;

        let notas = (
            rei_cortado(&posicao, Cor::Brancas),
            rei_cortado(&posicao, Cor::Pretas),
        );

        assert_eq!(notas, (15, -15));
        Ok(())
    }

    // v37 R2: a torre fora do meio (na coluna a, ou na do peão) não corta.
    #[test]
    fn a_torre_fora_do_meio_nao_corta() -> Result<(), Erro> {
        let na_coluna_a = tabuleiro("8/8/1k6/4P3/8/8/4K3/R7 w - - 0 1")?;
        let na_coluna_do_peao = tabuleiro("8/8/1k6/4P3/8/8/3K4/4R3 w - - 0 1")?;

        let notas = (
            rei_cortado(&na_coluna_a, Cor::Brancas),
            rei_cortado(&na_coluna_do_peao, Cor::Brancas),
        );

        assert_eq!(notas, (0, 0));
        Ok(())
    }

    // v37 R3: bispo de casas escuras, peão em a6 e o rei preto ao lado de a8; e o espelho.
    #[test]
    fn o_bispo_errado_e_reconhecido() -> Result<(), Erro> {
        let brancas = tabuleiro("1k6/8/P1K5/8/3B4/8/8/8 w - - 0 1")?;
        let pretas = tabuleiro("8/8/8/3b4/8/p1k5/8/1K6 w - - 0 1")?;

        assert!(bispo_errado(&brancas) & bispo_errado(&pretas));
        Ok(())
    }

    // v37 R3: o bispo da cor da casa de promoção não é errado.
    #[test]
    fn o_bispo_da_cor_da_promocao_nao_e_errado() -> Result<(), Erro> {
        let posicao = tabuleiro("1k6/8/P1K5/8/4B3/8/8/8 w - - 0 1")?;

        assert!(!bispo_errado(&posicao));
        Ok(())
    }

    // v37 R3: com o rei dele longe do canto, ou com peão fora da borda, não é bispo errado.
    #[test]
    fn com_o_rei_longe_o_bispo_nao_e_errado() -> Result<(), Erro> {
        let rei_longe = tabuleiro("4k3/8/P1K5/8/3B4/8/8/8 w - - 0 1")?;
        let peao_no_meio = tabuleiro("1k6/8/P1K5/8/3B4/4P3/8/8 w - - 0 1")?;

        assert!(!bispo_errado(&rei_longe) & !bispo_errado(&peao_no_meio));
        Ok(())
    }

    // v37 R4: o cavalo na borda tira 8; o do outro lado soma.
    #[test]
    fn o_cavalo_na_borda_vale_menos() -> Result<(), Erro> {
        let na_borda = tabuleiro("6k1/5ppp/8/8/8/8/5PPP/N5K1 w - - 0 1")?;
        let no_centro = tabuleiro("6k1/5ppp/8/8/3N4/8/5PPP/6K1 w - - 0 1")?;

        let notas = (
            cavalo_na_borda(&na_borda, Cor::Brancas),
            cavalo_na_borda(&na_borda, Cor::Pretas),
            cavalo_na_borda(&no_centro, Cor::Brancas),
        );

        assert_eq!(notas, (-8, 8, 0));
        Ok(())
    }

    // v37 R5: rei preto em a8 (3 do centro), rei branco a 2 casas: 10 × (3 + 8 − 2).
    #[test]
    fn dama_contra_torre_empurra_o_rei() -> Result<(), Erro> {
        let posicao = tabuleiro("k7/8/2K5/8/8/8/1r6/3Q4 w - - 0 1")?;

        let notas = (
            dama_contra_torre(&posicao, Cor::Brancas),
            dama_contra_torre(&posicao, Cor::Pretas),
        );

        assert_eq!(notas, (90, -90));
        Ok(())
    }

    // v37 R5: com um peão a mais do lado da torre, não é dama contra torre.
    #[test]
    fn com_peoes_dama_contra_torre_nao_conta() -> Result<(), Erro> {
        let posicao = tabuleiro("k7/7p/2K5/8/8/8/1r6/3Q4 w - - 0 1")?;

        let nota = dama_contra_torre(&posicao, Cor::Brancas);

        assert_eq!(nota, 0);
        Ok(())
    }

    // v37 R6: a nota da v37 é a da v36 mais o pacote.
    #[test]
    fn a_nota_da_v37_e_a_da_v36_mais_o_pacote() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("k7/8/2K5/8/8/8/1r6/3Q4 w - - 0 1")?;

        let nota = nota_da_v37(&posicao, Cor::Brancas);

        assert_eq!(nota, nota_da_v36(&posicao, Cor::Brancas) + 90);
        Ok(())
    }

    // v37 R6: com bispo errado, a nota cai para um oitavo.
    #[test]
    fn com_o_bispo_errado_a_nota_cai_para_um_oitavo() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("1k6/8/P1K5/8/3B4/8/8/8 w - - 0 1")?;

        let nota = nota_da_v37(&posicao, Cor::Brancas);

        assert_eq!(nota, nota_da_v36(&posicao, Cor::Brancas) / 8);
        Ok(())
    }

    // v37 R6: com muitas peças, o cavalo na borda e o rei cortado não contam.
    #[test]
    fn fora_do_final_de_verdade_o_cortado_e_o_cavalo_nao_contam() -> Result<(), Erro> {
        let posicao =
            Posicao::de_fen("r1b1kb2/pppppppp/2n2n2/8/8/N4N2/PPPPPPPP/R1B1KB1R w - - 0 1")?;

        let nota = nota_da_v37(&posicao, Cor::Brancas);

        assert_eq!(nota, nota_da_v36(&posicao, Cor::Brancas));
        Ok(())
    }
}
