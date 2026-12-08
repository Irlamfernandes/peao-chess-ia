//! v31 · Pacote dos finais: o rei, o peão e o mate básico (*Xadrez Vitorioso: Finais*, p. 15,
//! 16, 20, 43, 49, 50 e 97). Ficha da v31 em `docs/ENSINAMENTOS.md`.

use crate::conhecimento::finais::{AJUSTES_DA_V30, nota_da_v30};
use crate::conhecimento::nota_numa_passada::{Peoes, a_frente_de, passados};
use crate::conhecimento::nota_rapida::{Lado, no_final};
use crate::conhecimento::pensar::Ajustes;
use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::mapas::{Mapa, bit, casas};
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// Quanto vale cada casa do rei sozinho longe do centro e cada casa de aproximação dos reis
/// (v31 R1). O livro não dá números: escolha nossa.
const PELA_BORDA_E_PELA_APROXIMACAO: i32 = 10;

/// A maior distância entre dois reis, em lances de rei, mais um: o rei colado ganha 7 casas.
const DISTANCIA_MAXIMA_DOS_REIS: i32 = 8;

/// Quanto perco por casa de distância entre o meu rei e cada peão passado meu (v31 R2).
const POR_CASA_LONGE_DO_PEAO: i32 = 5;

/// Quanto vale o meu rei na frente de um peão passado dele (v31 R3).
const REI_NA_FRENTE_DO_PEAO: i32 = 20;

/// Quanto vale o peão passado que o rei dele não alcança (v31 R4): escolha nossa.
const PEAO_FORA_DO_QUADRADO: i32 = 400;

/// As peças que, no tabuleiro, tiram a posição do final só de reis e peões.
const PECAS: [Peca; 8] = [
    Peca::nova(TipoDePeca::Dama, Cor::Brancas),
    Peca::nova(TipoDePeca::Torre, Cor::Brancas),
    Peca::nova(TipoDePeca::Bispo, Cor::Brancas),
    Peca::nova(TipoDePeca::Cavalo, Cor::Brancas),
    Peca::nova(TipoDePeca::Dama, Cor::Pretas),
    Peca::nova(TipoDePeca::Torre, Cor::Pretas),
    Peca::nova(TipoDePeca::Bispo, Cor::Pretas),
    Peca::nova(TipoDePeca::Cavalo, Cor::Pretas),
];

/// A fileira em que o peão de cada cor promove (brancas na 8ª, pretas na 1ª).
const FILEIRA_DA_PROMOCAO: [u8; 2] = [7, 0];

/// A última fileira e a inicial do peão, contadas do lado dele.
const ULTIMA_FILEIRA: u8 = 7;
const FILEIRA_INICIAL_DO_PEAO: u8 = 1;

/// Quantos lances de rei separam duas casas: a maior das diferenças de coluna e de fileira.
#[must_use]
pub fn distancia(uma: Casa, outra: Casa) -> i32 {
    let colunas = uma.coluna().abs_diff(outra.coluna());
    let fileiras = uma.fileira().abs_diff(outra.fileira());
    i32::from(colunas.max(fileiras))
}

/// O mate básico: contra o rei sozinho, o rei dele na borda e o meu perto (v31 R1).
#[must_use]
pub fn mate_basico(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    encurralar(tabuleiro, eu) - encurralar(tabuleiro, eu.oposta())
}

/// O que o lado forte ganha empurrando o rei sozinho do fraco (p. 15, 16 e 20).
fn encurralar(tabuleiro: &Tabuleiro, forte: Cor) -> i32 {
    let fraco = forte.oposta();
    // Um bit só ligado: a única peça dele é o rei.
    let so_o_rei = tabuleiro.ocupadas_por(fraco).is_power_of_two();
    let pesada = |tipo| tabuleiro.mapa(Peca::nova(tipo, forte)) != 0;
    let pode_dar_o_mate = pesada(TipoDePeca::Dama) | pesada(TipoDePeca::Torre);
    let reis = tabuleiro
        .casa_do_rei(forte)
        .zip(tabuleiro.casa_do_rei(fraco));
    let empurra = reis.map_or(0, |(meu, dele)| {
        Lado::distancia_ao_centro(dele) + DISTANCIA_MAXIMA_DOS_REIS - distancia(meu, dele)
    });
    PELA_BORDA_E_PELA_APROXIMACAO * i32::from(so_o_rei & pode_dar_o_mate) * empurra
}

/// O rei acompanha o peão: para cada peão passado meu, perco pela distância do meu rei até ele;
/// o mesmo vale para ele (v31 R2).
#[must_use]
pub fn rei_acompanha_o_peao(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    POR_CASA_LONGE_DO_PEAO
        * (longe_dos_peoes(tabuleiro, eu.oposta()) - longe_dos_peoes(tabuleiro, eu))
}

/// Somadas, as distâncias do rei da cor até cada peão passado dela (p. 97).
fn longe_dos_peoes(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    tabuleiro.casa_do_rei(cor).map_or(0, |rei| {
        casas(passados_da_cor(tabuleiro, cor))
            .map(|peao| distancia(rei, peao))
            .sum()
    })
}

/// O rei na frente do peão dele: o meu rei na coluna de um peão passado dele, à frente dele
/// (v31 R3).
#[must_use]
pub fn rei_na_frente_do_peao(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    REI_NA_FRENTE_DO_PEAO * (na_frente(tabuleiro, eu) - na_frente(tabuleiro, eu.oposta()))
}

/// Se o rei da cor está à frente de um peão passado do outro lado, na mesma coluna (p. 43).
fn na_frente(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    let dele = cor.oposta();
    let caminho = a_frente_de(dele, passados_da_cor(tabuleiro, dele));
    tabuleiro
        .casa_do_rei(cor)
        .map_or(0, |rei| i32::from(caminho & bit(rei) != 0))
}

/// Os peões passados da cor (v7 R7).
pub(crate) fn passados_da_cor(tabuleiro: &Tabuleiro, cor: Cor) -> Mapa {
    let lado = Lado::de(tabuleiro, cor, false);
    passados(&lado, &Peoes::de(&lado))
}

/// A regra do quadrado: só com reis e peões, o peão passado que o rei dele não alcança (v31 R4).
#[must_use]
pub fn peao_fora_do_quadrado(posicao: &Posicao, eu: Cor) -> i32 {
    let so_reis_e_peoes = PECAS.iter().all(|&peca| posicao.tabuleiro.mapa(peca) == 0);
    PEAO_FORA_DO_QUADRADO
        * i32::from(so_reis_e_peoes)
        * (imparaveis(posicao, eu) - imparaveis(posicao, eu.oposta()))
}

/// Quantos peões passados da cor o rei do outro lado não alcança (p. 49–50).
fn imparaveis(posicao: &Posicao, cor: Cor) -> i32 {
    let dele = cor.oposta();
    let lance_a_mais = i32::from(posicao.vez == dele);
    posicao.tabuleiro.casa_do_rei(dele).map_or(0, |rei| {
        casas(passados_da_cor(&posicao.tabuleiro, cor))
            .filter(|&peao| {
                let promocao =
                    Casa::de_coordenadas(peao.coluna(), FILEIRA_DA_PROMOCAO[cor.indice()]);
                promocao.is_ok_and(|casa| {
                    distancia(rei, casa) - lance_a_mais > lances_ate_promover(peao, cor)
                })
            })
            .map(|_| 1)
            .sum()
    })
}

/// Quantos lances o peão precisa para promover; da casa inicial, o passo duplo conta um só.
fn lances_ate_promover(peao: Casa, cor: Cor) -> i32 {
    let fileira = [peao.fileira(), 7 - peao.fileira()][cor.indice()];
    i32::from(ULTIMA_FILEIRA - fileira) - i32::from(fileira == FILEIRA_INICIAL_DO_PEAO)
}

/// A nota da v31: a da v30 mais os quatro termos do pacote dos finais; o rei que acompanha e o
/// rei na frente só contam no final (v31 R5).
#[must_use]
pub fn nota_da_v31(posicao: &Posicao, eu: Cor) -> i32 {
    let tabuleiro = &posicao.tabuleiro;
    let do_rei_e_do_peao =
        rei_acompanha_o_peao(tabuleiro, eu) + rei_na_frente_do_peao(tabuleiro, eu);
    nota_da_v30(posicao, eu)
        + mate_basico(tabuleiro, eu)
        + i32::from(no_final(tabuleiro)) * do_rei_e_do_peao
        + peao_fora_do_quadrado(posicao, eu)
}

/// Os ajustes com que a v31 joga: tudo da v30, com a nota da v31 (v31 R5).
pub const AJUSTES_DA_V31: Ajustes = Ajustes {
    avaliacao: nota_da_v31,
    ..AJUSTES_DA_V30
};

#[cfg(test)]
mod testes {
    use super::*;

    type Erro = Box<dyn std::error::Error>;

    fn tabuleiro(fen: &str) -> Result<Tabuleiro, Erro> {
        Ok(Posicao::de_fen(fen)?.tabuleiro)
    }

    // v31 R1: dama contra o rei sozinho no canto (3 do centro), reis a 2 casas: 30 + 60.
    #[test]
    fn contra_o_rei_sozinho_vale_a_borda_e_a_aproximacao() -> Result<(), Erro> {
        let posicao = tabuleiro("8/8/8/8/8/8/1Q6/k1K5 w - - 0 1")?;

        let notas = (
            mate_basico(&posicao, Cor::Brancas),
            mate_basico(&posicao, Cor::Pretas),
        );

        assert_eq!(notas, (90, -90));
        Ok(())
    }

    // v31 R1: o rei sozinho no centro (d5, 0 do centro) e a 4 casas do meu (h1) vale só a
    // aproximação: 10 · (8 − 4).
    #[test]
    fn o_rei_sozinho_no_centro_vale_menos() -> Result<(), Erro> {
        let no_centro = tabuleiro("8/8/8/3k4/8/8/8/R6K w - - 0 1")?;

        let nota = mate_basico(&no_centro, Cor::Brancas);

        assert_eq!(nota, 10 * (8 - 4));
        Ok(())
    }

    // v31 R1: só vale contra o rei sozinho e com dama ou torre do outro lado.
    #[test]
    fn sem_rei_sozinho_ou_sem_peca_pesada_nao_vale() -> Result<(), Erro> {
        let com_peao_dele = tabuleiro("8/8/8/8/8/p7/1Q6/k1K5 w - - 0 1")?;
        let so_com_bispo = tabuleiro("8/8/8/8/8/8/1B6/k1K5 w - - 0 1")?;

        let notas = (
            mate_basico(&com_peao_dele, Cor::Brancas),
            mate_basico(&so_com_bispo, Cor::Brancas),
        );

        assert_eq!(notas, (0, 0));
        Ok(())
    }

    // v31 R2: o rei branco em a1 está a 3 casas do peão passado de b4: −15 para as brancas.
    #[test]
    fn o_rei_longe_do_peao_passado_perde() -> Result<(), Erro> {
        let posicao = tabuleiro("8/8/8/8/1P6/8/8/K6k w - - 0 1")?;

        let notas = (
            rei_acompanha_o_peao(&posicao, Cor::Brancas),
            rei_acompanha_o_peao(&posicao, Cor::Pretas),
        );

        assert_eq!(notas, (-15, 15));
        Ok(())
    }

    // v31 R2: o rei colado no peão perde menos que o rei longe dele.
    #[test]
    fn o_rei_perto_do_peao_perde_menos() -> Result<(), Erro> {
        let perto = tabuleiro("8/8/8/8/1PK5/8/8/7k w - - 0 1")?;

        let nota = rei_acompanha_o_peao(&perto, Cor::Brancas);

        assert_eq!(nota, -5);
        Ok(())
    }

    // v31 R3: o rei preto em b7 está na frente do peão passado de b4: +20 para as pretas.
    #[test]
    fn o_rei_na_frente_do_peao_dele_vale() -> Result<(), Erro> {
        let posicao = tabuleiro("8/1k6/8/8/1P6/8/8/K7 w - - 0 1")?;

        let notas = (
            rei_na_frente_do_peao(&posicao, Cor::Pretas),
            rei_na_frente_do_peao(&posicao, Cor::Brancas),
        );

        assert_eq!(notas, (20, -20));
        Ok(())
    }

    // v31 R3: o rei atrás do peão dele, ou em outra coluna, não está na frente.
    #[test]
    fn o_rei_atras_ou_ao_lado_nao_esta_na_frente() -> Result<(), Erro> {
        let atras = tabuleiro("8/8/8/8/1P6/1k6/8/K7 w - - 0 1")?;
        let ao_lado = tabuleiro("8/2k5/8/8/1P6/8/8/K7 w - - 0 1")?;

        let notas = (
            rei_na_frente_do_peao(&atras, Cor::Pretas),
            rei_na_frente_do_peao(&ao_lado, Cor::Pretas),
        );

        assert_eq!(notas, (0, 0));
        Ok(())
    }

    fn fora_do_quadrado(fen: &str, eu: Cor) -> Result<i32, Erro> {
        Ok(peao_fora_do_quadrado(&Posicao::de_fen(fen)?, eu))
    }

    // v31 R4: o peão de b3 precisa de 5 lances; o rei preto está a 7 casas de b8: fora do quadrado.
    #[test]
    fn o_peao_que_o_rei_dele_nao_alcanca_vale_400() -> Result<(), Erro> {
        let fen = "8/8/8/8/8/1P6/8/K6k w - - 0 1";

        let notas = (
            fora_do_quadrado(fen, Cor::Brancas)?,
            fora_do_quadrado(fen, Cor::Pretas)?,
        );

        assert_eq!(notas, (400, -400));
        Ok(())
    }

    // v31 R4: o rei preto em g7 está a 5 casas de b8: entra no quadrado e alcança o peão.
    #[test]
    fn o_rei_dentro_do_quadrado_alcanca_o_peao() -> Result<(), Erro> {
        let nota = fora_do_quadrado("8/6k1/8/8/8/1P6/8/K7 w - - 0 1", Cor::Brancas)?;

        assert_eq!(nota, 0);
        Ok(())
    }

    // v31 R4: a 6 casas de b8, o rei preto alcança se a vez é dele, e não alcança se é das brancas.
    #[test]
    fn a_vez_dele_conta_um_lance_a_mais() -> Result<(), Erro> {
        let vez_das_brancas = fora_do_quadrado("8/7k/8/8/8/1P6/8/K7 w - - 0 1", Cor::Brancas)?;
        let vez_das_pretas = fora_do_quadrado("8/7k/8/8/8/1P6/8/K7 b - - 0 1", Cor::Brancas)?;

        assert_eq!((vez_das_brancas, vez_das_pretas), (400, 0));
        Ok(())
    }

    // v31 R4: o peão na casa inicial anda duas de uma vez: de b2 também precisa de 5 lances.
    #[test]
    fn o_passo_duplo_conta_um_lance_so() -> Result<(), Erro> {
        let longe = fora_do_quadrado("8/7k/8/8/8/8/1P6/K7 w - - 0 1", Cor::Brancas)?;
        let perto = fora_do_quadrado("8/6k1/8/8/8/8/1P6/K7 w - - 0 1", Cor::Brancas)?;

        assert_eq!((longe, perto), (400, 0));
        Ok(())
    }

    // v31 R4: o peão preto de b6 precisa de 5 lances até b1; o rei branco em h1 está a 6.
    #[test]
    fn vale_para_o_peao_preto() -> Result<(), Erro> {
        let nota = fora_do_quadrado("k7/8/1p6/8/8/8/8/7K b - - 0 1", Cor::Pretas)?;

        assert_eq!(nota, 400);
        Ok(())
    }

    // v31 R4: com uma peça no tabuleiro, a regra do quadrado não vale.
    #[test]
    fn com_pecas_a_regra_do_quadrado_nao_vale() -> Result<(), Erro> {
        let nota = fora_do_quadrado("8/8/8/8/8/1P6/8/K5nk w - - 0 1", Cor::Brancas)?;

        assert_eq!(nota, 0);
        Ok(())
    }

    // v31 R5: a nota da v31 é a da v30 mais os quatro termos; R2 e R3 só no final.
    #[test]
    fn a_nota_da_v31_e_a_da_v30_mais_o_pacote() -> Result<(), Erro> {
        let finais = [
            "8/8/8/8/8/8/1Q6/k1K5 w - - 0 1",
            "8/1k6/8/8/1P6/8/8/K7 w - - 0 1",
            "8/8/8/8/8/1P6/8/K6k w - - 0 1",
        ];

        for fen in finais {
            let posicao = Posicao::de_fen(fen)?;
            let pacote = mate_basico(&posicao.tabuleiro, Cor::Brancas)
                + rei_acompanha_o_peao(&posicao.tabuleiro, Cor::Brancas)
                + rei_na_frente_do_peao(&posicao.tabuleiro, Cor::Brancas)
                + peao_fora_do_quadrado(&posicao, Cor::Brancas);

            assert_eq!(
                nota_da_v31(&posicao, Cor::Brancas),
                nota_da_v30(&posicao, Cor::Brancas) + pacote,
                "{fen}"
            );
        }
        Ok(())
    }

    // v31 R5: fora do final, o rei longe do peão passado não muda a nota.
    #[test]
    fn fora_do_final_o_rei_e_o_peao_nao_contam() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("rnbqkbnr/8/8/8/1P6/8/8/RNBQK1NR w - - 0 1")?;

        let nota = nota_da_v31(&posicao, Cor::Brancas);

        assert_eq!(nota, nota_da_v30(&posicao, Cor::Brancas));
        Ok(())
    }
}
