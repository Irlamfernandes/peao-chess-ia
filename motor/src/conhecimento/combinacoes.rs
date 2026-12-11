//! v40 · O livro de combinações, em pacote (*Xadrez Vitorioso: Combinações*, p. 28–31, 64,
//! 70–71, 99–100 e 213). Ficha da v40 em `docs/ENSINAMENTOS.md`.

use crate::conhecimento::busca_melhor::alcance;
use crate::conhecimento::nota_numa_passada::a_frente_de;
use crate::conhecimento::pacote_dos_finais::distancia;
use crate::conhecimento::pensar::Ajustes;
use crate::conhecimento::rede_de_novo::{AJUSTES_DA_V38, nota_da_v38};
use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::mapas::{Mapa, casas, passos_do_rei};
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// Quanto perde o rei com a primeira fileira fraca (v40 R1): escolha nossa.
const PRIMEIRA_FILEIRA_FRACA: i32 = 20;

/// Quanto vale o presente de grego preparado (v40 R2): escolha nossa.
const PRESENTE_DE_GREGO: i32 = 30;

/// Quanto vale cada peça que ataca f7 com o rei dele em e8 (v40 R3): escolha nossa.
const POR_ATACANTE_DE_F7: i32 = 6;

/// Quanto vale cada cavalo no ponto de apoio perto do rei dele (v40 R4): escolha nossa.
const CAVALO_PERTO_DO_REI: i32 = 15;

/// Até quantas casas do rei dele o cavalo está perto: d5 e f5 ficam a 3 de g8 (v40 R4).
const PERTO_DO_REI: i32 = 3;

/// Quanto vale cada torre na fileira aberta (v40 R5): escolha nossa.
const TORRE_NA_FILEIRA_ABERTA: i32 = 10;

/// As fileiras vistas pelas brancas: a 1ª, a 2ª e da 3ª à 6ª.
const PRIMEIRA_FILEIRA: Mapa = 0xFF;
const SEGUNDA_FILEIRA: Mapa = 0xFF00;
const DA_TERCEIRA_A_SEXTA: Mapa = 0x0000_FFFF_FFFF_0000;

/// A metade do adversário, vista pelas brancas: da 5ª fileira em diante.
const METADE_DELE: Mapa = 0xFFFF_FFFF_0000_0000;

/// As colunas a e h, para os deslocamentos de lado não darem a volta no tabuleiro.
const COLUNA_A: Mapa = 0x0101_0101_0101_0101;
const COLUNA_H: Mapa = 0x8080_8080_8080_8080;

/// As casas do presente de grego e do ataque a f7, vistas pelas brancas (v40 R2 e R3).
const G8: Mapa = 1 << 62;
const H7: Mapa = 1 << 55;
const F6: Mapa = 1 << 45;
const E5: Mapa = 1 << 36;
const E8: Mapa = 1 << 60;
const F7: Mapa = 1 << 53;

/// A diagonal de g6 a b1, na ordem em que o bispo das brancas olha para h7 (v40 R2).
const DIAGONAL_PARA_H7: [Mapa; 6] = [1 << 46, 1 << 37, 1 << 28, 1 << 19, 1 << 10, 1 << 1];

/// As casas de onde o cavalo salta para g5: e4, e6, f3, f7, h3 e h7 (v40 R2).
const SALTOS_PARA_G5: Mapa = 1 << 28 | 1 << 44 | 1 << 21 | 1 << 53 | 1 << 23 | 1 << 55;

/// A coluna e a fileira de f7, para o alcance das peças (v40 R3).
const COLUNA_F: u8 = 5;
const SETIMA: u8 = 6;

/// As peças que atacam f7: todas, menos o rei (v40 R3).
const ATACANTES: [TipoDePeca; 5] = [
    TipoDePeca::Dama,
    TipoDePeca::Torre,
    TipoDePeca::Bispo,
    TipoDePeca::Cavalo,
    TipoDePeca::Peao,
];

/// O tabuleiro visto por um lado como se ele fosse as brancas: para as pretas, as fileiras se
/// invertem. Assim, cada termo é escrito uma vez só, para as brancas.
struct Vista {
    meus: [Mapa; 6],
    dele: [Mapa; 6],
    ocupadas: Mapa,
}

impl Vista {
    fn de(tabuleiro: &Tabuleiro, eu: Cor) -> Self {
        let virar = |mapa: Mapa| [mapa, mapa.swap_bytes()][eu.indice()];
        let mapas =
            |cor| TipoDePeca::TODOS.map(|tipo| virar(tabuleiro.mapa(Peca::nova(tipo, cor))));
        Self {
            meus: mapas(eu),
            dele: mapas(eu.oposta()),
            ocupadas: virar(tabuleiro.ocupadas()),
        }
    }

    fn meu(&self, tipo: TipoDePeca) -> Mapa {
        self.meus[tipo.indice()]
    }

    fn dele(&self, tipo: TipoDePeca) -> Mapa {
        self.dele[tipo.indice()]
    }

    fn minhas_ocupadas(&self) -> Mapa {
        self.meus.iter().fold(0, |todas, mapa| todas | mapa)
    }
}

/// O termo para mim menos o mesmo termo para ele, cada um visto como as brancas.
fn para_mim_menos_para_ele(tabuleiro: &Tabuleiro, eu: Cor, termo: fn(&Vista) -> i32) -> i32 {
    termo(&Vista::de(tabuleiro, eu)) - termo(&Vista::de(tabuleiro, eu.oposta()))
}

/// Se a casa (um mapa de uma casa só) está no mapa.
const fn tem(mapa: Mapa, casa: Mapa) -> bool {
    mapa & casa != 0
}

/// R1: a primeira fileira fraca, para mim menos para ele.
#[must_use]
pub fn primeira_fileira_fraca(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    para_mim_menos_para_ele(tabuleiro, eu, termo_da_fileira_fraca)
}

/// O que a primeira fileira fraca tira de quem a tem.
fn termo_da_fileira_fraca(vista: &Vista) -> i32 {
    -PRIMEIRA_FILEIRA_FRACA * i32::from(fileira_fraca(vista))
}

/// O meu rei na primeira fileira, sem luft, sem torre ou dama guardando e com torre ou dama
/// dele no tabuleiro: o mate do fundão (p. 28–30).
fn fileira_fraca(vista: &Vista) -> bool {
    let rei = vista.meu(TipoDePeca::Rei);
    let pesadas = |mapa: fn(&Vista, TipoDePeca) -> Mapa| {
        mapa(vista, TipoDePeca::Torre) | mapa(vista, TipoDePeca::Dama)
    };
    let fuga = casas(rei).fold(0, |fuga, casa| fuga | passos_do_rei(casa)) & SEGUNDA_FILEIRA;
    [
        rei & PRIMEIRA_FILEIRA != 0,
        fuga & !vista.minhas_ocupadas() == 0,
        pesadas(Vista::meu) & PRIMEIRA_FILEIRA == 0,
        pesadas(Vista::dele) != 0,
    ] == [true; 4]
}

/// R2: o presente de grego preparado, para mim menos para ele.
#[must_use]
pub fn presente_de_grego(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    para_mim_menos_para_ele(tabuleiro, eu, termo_do_presente)
}

/// O que vale o presente de grego preparado.
fn termo_do_presente(vista: &Vista) -> i32 {
    PRESENTE_DE_GREGO * i32::from(presente_preparado(vista))
}

/// O rei dele em g8 com h7 defendido só por ele, o meu peão em e5 tirando f6 do cavalo dele,
/// o meu bispo mirando h7 pela diagonal, o meu cavalo a um salto de g5 e a minha dama (p. 70–71).
fn presente_preparado(vista: &Vista) -> bool {
    let primeira_na_diagonal = DIAGONAL_PARA_H7
        .iter()
        .find(|&&casa| tem(vista.ocupadas, casa));
    let bispo_ve_h7 =
        primeira_na_diagonal.is_some_and(|&casa| tem(vista.meu(TipoDePeca::Bispo), casa));
    [
        tem(vista.dele(TipoDePeca::Rei), G8),
        tem(vista.dele(TipoDePeca::Peao), H7),
        !tem(vista.dele(TipoDePeca::Cavalo), F6),
        tem(vista.meu(TipoDePeca::Peao), E5),
        bispo_ve_h7,
        SALTOS_PARA_G5 & vista.meu(TipoDePeca::Cavalo) != 0,
        vista.meu(TipoDePeca::Dama) != 0,
    ] == [true; 7]
}

/// R3: o ataque a f7, para mim menos para ele.
#[must_use]
pub fn ataque_a_f7(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    para_mim_menos_para_ele(tabuleiro, eu, termo_de_f7)
}

/// O que vale o ataque a f7, com o rei dele em e8 e o peão em f7.
fn termo_de_f7(vista: &Vista) -> i32 {
    let alvo = [
        tem(vista.dele(TipoDePeca::Rei), E8),
        tem(vista.dele(TipoDePeca::Peao), F7),
    ];
    POR_ATACANTE_DE_F7 * i32::from(alvo == [true; 2]) * atacantes_de_f7(vista)
}

/// Quantas peças minhas atacam f7 (p. 31 e 213).
fn atacantes_de_f7(vista: &Vista) -> i32 {
    Casa::de_coordenadas(COLUNA_F, SETIMA).map_or(0, |f7| {
        ATACANTES
            .iter()
            .map(|&tipo| quantas(alcance(tipo, f7, vista.ocupadas, Cor::Brancas) & vista.meu(tipo)))
            .sum()
    })
}

/// R4: o cavalo no ponto de apoio perto do rei dele, para mim menos para ele.
#[must_use]
pub fn cavalo_perto_do_rei(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    para_mim_menos_para_ele(tabuleiro, eu, termo_do_cavalo)
}

/// O que valem os cavalos no ponto de apoio perto do rei dele.
fn termo_do_cavalo(vista: &Vista) -> i32 {
    CAVALO_PERTO_DO_REI * cavalos_perto(vista)
}

/// Os meus cavalos na metade dele, onde nenhum peão dele pode atacá-los, a até 3 casas do rei
/// dele (p. 64 e 213).
fn cavalos_perto(vista: &Vista) -> i32 {
    let expulsaveis = dos_lados(a_frente_de(Cor::Pretas, vista.dele(TipoDePeca::Peao)));
    let no_apoio = vista.meu(TipoDePeca::Cavalo) & METADE_DELE & !expulsaveis;
    let rei_dele = casas(vista.dele(TipoDePeca::Rei)).next();
    rei_dele.map_or(0, |rei| {
        let perto = casas(no_apoio).filter(|&cavalo| distancia(cavalo, rei) <= PERTO_DO_REI);
        i32::try_from(perto.count()).unwrap_or_default()
    })
}

/// R5: a torre na fileira aberta, para mim menos para ele.
#[must_use]
pub fn torre_na_fileira_aberta(tabuleiro: &Tabuleiro, eu: Cor) -> i32 {
    para_mim_menos_para_ele(tabuleiro, eu, termo_da_torre)
}

/// O que valem as torres nas fileiras abertas.
fn termo_da_torre(vista: &Vista) -> i32 {
    TORRE_NA_FILEIRA_ABERTA * torres_nas_fileiras_abertas(vista)
}

/// As minhas torres da 3ª à 6ª fileira, cada uma numa fileira sem nenhum peão (p. 99–100).
fn torres_nas_fileiras_abertas(vista: &Vista) -> i32 {
    let peoes = vista.meu(TipoDePeca::Peao) | vista.dele(TipoDePeca::Peao);
    let levantadas = vista.meu(TipoDePeca::Torre) & DA_TERCEIRA_A_SEXTA;
    let abertas = casas(levantadas).filter(|&torre| fileira_de(torre) & peoes == 0);
    i32::try_from(abertas.count()).unwrap_or_default()
}

/// A fileira inteira da casa.
const fn fileira_de(casa: Casa) -> Mapa {
    PRIMEIRA_FILEIRA << (8 * casa.fileira())
}

/// As casas logo ao lado das do mapa, na mesma fileira.
const fn dos_lados(mapa: Mapa) -> Mapa {
    ((mapa << 1) & !COLUNA_A) | ((mapa >> 1) & !COLUNA_H)
}

/// Quantas casas o mapa tem.
fn quantas(mapa: Mapa) -> i32 {
    i32::try_from(mapa.count_ones()).unwrap_or_default()
}

/// Os cinco termos do pacote, cada um visto como as brancas (v40 R1 a R5).
const TERMOS: [fn(&Vista) -> i32; 5] = [
    termo_da_fileira_fraca,
    termo_do_presente,
    termo_de_f7,
    termo_do_cavalo,
    termo_da_torre,
];

/// R6: a nota da v40: a da v38 mais os cinco termos do livro de combinações. As duas vistas
/// são montadas uma vez só para os cinco: a nota é o que a busca mais chama.
#[must_use]
pub fn nota_da_v40(posicao: &Posicao, eu: Cor) -> i32 {
    let minha = Vista::de(&posicao.tabuleiro, eu);
    let dele = Vista::de(&posicao.tabuleiro, eu.oposta());
    let pacote: i32 = TERMOS
        .iter()
        .map(|termo| termo(&minha) - termo(&dele))
        .sum();
    nota_da_v38(posicao, eu) + pacote
}

/// Os ajustes com que a v40 joga: tudo da v38, com a nota da v40 (v40 R6).
pub const AJUSTES_DA_V40: Ajustes = Ajustes {
    avaliacao: nota_da_v40,
    ..AJUSTES_DA_V38
};

/// Os termos que os dados confirmaram: o cavalo perto do rei e a torre na fileira aberta (v41 R1).
const TERMOS_DA_V41: [fn(&Vista) -> i32; 2] = [termo_do_cavalo, termo_da_torre];

/// A nota da v41: a da v38 mais só os termos da v40 que os dados de autojogo confirmaram (v41 R1).
#[must_use]
pub fn nota_da_v41(posicao: &Posicao, eu: Cor) -> i32 {
    let minha = Vista::de(&posicao.tabuleiro, eu);
    let dele = Vista::de(&posicao.tabuleiro, eu.oposta());
    let pacote: i32 = TERMOS_DA_V41
        .iter()
        .map(|termo| termo(&minha) - termo(&dele))
        .sum();
    nota_da_v38(posicao, eu) + pacote
}

/// Os ajustes com que a v41 joga: tudo da v38, com a nota da v41 (v41 R2).
pub const AJUSTES_DA_V41: Ajustes = Ajustes {
    avaliacao: nota_da_v41,
    ..AJUSTES_DA_V38
};

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::rede_de_novo::nota_da_v38;

    type Erro = Box<dyn std::error::Error>;

    fn tabuleiro(fen: &str) -> Result<Tabuleiro, Erro> {
        Ok(Posicao::de_fen(fen)?.tabuleiro)
    }

    /// O termo visto pelas brancas e pelas pretas.
    fn dos_dois(termo: fn(&Tabuleiro, Cor) -> i32, fen: &str) -> Result<(i32, i32), Erro> {
        let tabuleiro = tabuleiro(fen)?;
        Ok((
            termo(&tabuleiro, Cor::Brancas),
            termo(&tabuleiro, Cor::Pretas),
        ))
    }

    // v40 R1: rei em g1 atrás de f2, g2 e h2, sem torre nem dama na fileira 1, e a torre preta.
    #[test]
    fn o_rei_sem_luft_na_primeira_fileira_perde_20() -> Result<(), Erro> {
        let fen = "r5k1/5p1p/6p1/8/8/8/5PPP/6K1 w - - 0 1";
        let notas = dos_dois(primeira_fileira_fraca, fen)?;

        assert_eq!(notas, (-20, 20));
        Ok(())
    }

    // v40 R1: com o peão em h3, o rei tem casa de fuga.
    #[test]
    fn com_luft_a_primeira_fileira_nao_e_fraca() -> Result<(), Erro> {
        let fen = "r5k1/5p1p/6p1/8/8/7P/5PP1/6K1 w - - 0 1";
        let notas = dos_dois(primeira_fileira_fraca, fen)?;

        assert_eq!(notas, (0, 0));
        Ok(())
    }

    // v40 R1: uma torre na primeira fileira guarda o fundão.
    #[test]
    fn a_torre_na_primeira_fileira_guarda() -> Result<(), Erro> {
        let fen = "r5k1/5p1p/6p1/8/8/8/5PPP/4R1K1 w - - 0 1";
        let notas = dos_dois(primeira_fileira_fraca, fen)?;

        assert_eq!(notas, (0, 0));
        Ok(())
    }

    // v40 R1: sem torre e sem dama do adversário, ninguém dá o mate do fundão.
    #[test]
    fn sem_torre_nem_dama_dele_nao_ha_perigo() -> Result<(), Erro> {
        let fen = "n5k1/5p1p/6p1/8/8/8/5PPP/6K1 w - - 0 1";
        let notas = dos_dois(primeira_fileira_fraca, fen)?;

        assert_eq!(notas, (0, 0));
        Ok(())
    }

    /// A posição do Diagrama 62 (p. 70): 1.e4 e6 2.d4 d5 3.Cc3 Cf6 4.Bd3 Bb4 5.e5 Cfd7 6.Cf3 0-0.
    const DIAGRAMA_62: &str = "rnbq1rk1/pppn1ppp/4p3/3pP3/1b1P4/2NB1N2/PPP2PPP/R1BQK2R w KQ - 4 7";

    // v40 R2: h7 só com o rei, e5, o cavalo para g5, o bispo em d3 e a dama.
    #[test]
    fn o_presente_de_grego_preparado_vale_30() -> Result<(), Erro> {
        assert_eq!(dos_dois(presente_de_grego, DIAGRAMA_62)?, (30, -30));
        Ok(())
    }

    // v40 R2: o cavalo em f6 guarda h7.
    #[test]
    fn o_cavalo_em_f6_guarda_h7() -> Result<(), Erro> {
        let com_cavalo = "rnbq1rk1/ppp2ppp/4pn2/3pP3/1b1P4/2NB1N2/PPP2PPP/R1BQK2R w KQ - 4 7";

        assert_eq!(dos_dois(presente_de_grego, com_cavalo)?, (0, 0));
        Ok(())
    }

    // v40 R2: sem o peão em e5, o cavalo preto volta a f6.
    #[test]
    fn sem_o_peao_em_e5_nao_ha_presente() -> Result<(), Erro> {
        let sem_e5 = "rnbq1rk1/pppn1ppp/4p3/3p4/1b1PP3/2NB1N2/PPP2PPP/R1BQK2R w KQ - 4 7";

        assert_eq!(dos_dois(presente_de_grego, sem_e5)?, (0, 0));
        Ok(())
    }

    // v40 R2: uma peça em f5 fecha a diagonal do bispo até h7.
    #[test]
    fn a_diagonal_fechada_nao_ve_h7() -> Result<(), Erro> {
        let fechada = "rnbq1rk1/pppn1ppp/4p3/3pPN2/1b1P4/2NB4/PPP2PPP/R1BQK2R w KQ - 4 7";

        assert_eq!(dos_dois(presente_de_grego, fechada)?, (0, 0));
        Ok(())
    }

    // v40 R2: o mesmo desenho, das pretas contra o rei branco em g1.
    #[test]
    fn o_presente_de_grego_das_pretas() -> Result<(), Erro> {
        let espelhado = "r1bqk2r/ppp2ppp/2nb1n2/1B1p4/3Pp3/4P3/PPPN1PPP/RNBQ1RK1 b kq - 4 7";

        assert_eq!(dos_dois(presente_de_grego, espelhado)?, (-30, 30));
        Ok(())
    }

    // v40 R3: depois de 1.e4 e5 2.Cf3 Cc6 3.Bc4, o bispo mira f7; com o cavalo em g5, são dois.
    #[test]
    fn cada_peca_que_ataca_f7_vale_6() -> Result<(), Erro> {
        let italiana = "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R b KQkq - 3 3";
        let com_cg5 = "r1bqkbnr/pppp1ppp/2n5/4p1N1/2B1P3/8/PPPP1PPP/RNBQK2R b KQkq - 3 3";

        assert_eq!(dos_dois(ataque_a_f7, italiana)?, (6, -6));
        assert_eq!(dos_dois(ataque_a_f7, com_cg5)?, (12, -12));
        Ok(())
    }

    // v40 R3: com o rei preto rocado, f7 não é mais o alvo.
    #[test]
    fn com_o_rei_rocado_f7_nao_conta() -> Result<(), Erro> {
        let rocado = "r1bq1rk1/ppppbppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQ - 6 5";

        assert_eq!(dos_dois(ataque_a_f7, rocado)?, (0, 0));
        Ok(())
    }

    // v40 R4: cavalo branco em f5, que nenhum peão preto expulsa, a 3 casas do rei em g8.
    #[test]
    fn o_cavalo_no_apoio_perto_do_rei_vale_15() -> Result<(), Erro> {
        let notas = dos_dois(cavalo_perto_do_rei, "6k1/5p1p/8/4PN2/8/8/8/6K1 w - - 0 1")?;

        assert_eq!(notas, (15, -15));
        Ok(())
    }

    // v40 R4: com o rei preto em b8, o cavalo em f5 está longe.
    #[test]
    fn o_cavalo_longe_do_rei_nao_conta() -> Result<(), Erro> {
        let notas = dos_dois(cavalo_perto_do_rei, "1k6/5p1p/8/4PN2/8/8/8/6K1 w - - 0 1")?;

        assert_eq!(notas, (0, 0));
        Ok(())
    }

    // v40 R4: o peão em g7 pode ir a g6 e expulsar o cavalo de f5.
    #[test]
    fn o_cavalo_que_um_peao_expulsa_nao_conta() -> Result<(), Erro> {
        let notas = dos_dois(cavalo_perto_do_rei, "6k1/5ppp/8/4PN2/8/8/8/6K1 w - - 0 1")?;

        assert_eq!(notas, (0, 0));
        Ok(())
    }

    // v40 R5: a torre branca em d3, numa terceira fileira sem peões.
    #[test]
    fn a_torre_levantada_na_fileira_aberta_vale_10() -> Result<(), Erro> {
        let fen = "6k1/5ppp/8/8/8/3R4/5PPP/6K1 w - - 0 1";
        let notas = dos_dois(torre_na_fileira_aberta, fen)?;

        assert_eq!(notas, (10, -10));
        Ok(())
    }

    // v40 R5: o peão em h3 fecha a terceira fileira.
    #[test]
    fn um_peao_fecha_a_fileira() -> Result<(), Erro> {
        let fen = "6k1/5ppp/8/8/8/3R3P/5PP1/6K1 w - - 0 1";
        let notas = dos_dois(torre_na_fileira_aberta, fen)?;

        assert_eq!(notas, (0, 0));
        Ok(())
    }

    // v40 R5: na primeira fileira, a torre não foi levantada.
    #[test]
    fn na_primeira_fileira_a_torre_nao_conta() -> Result<(), Erro> {
        let fen = "6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1";
        let notas = dos_dois(torre_na_fileira_aberta, fen)?;

        assert_eq!(notas, (0, 0));
        Ok(())
    }

    // v40 R6: a nota da v40 é a da v38 mais os cinco termos.
    #[test]
    fn a_nota_da_v40_e_a_da_v38_mais_o_pacote() -> Result<(), Erro> {
        let fens = [
            DIAGRAMA_62,
            "r1bqkbnr/pppp1ppp/2n5/4p1N1/2B1P3/8/PPPP1PPP/RNBQK2R b KQkq - 3 3",
        ];
        let termos: [fn(&Tabuleiro, Cor) -> i32; 5] = [
            primeira_fileira_fraca,
            presente_de_grego,
            ataque_a_f7,
            cavalo_perto_do_rei,
            torre_na_fileira_aberta,
        ];

        for fen in fens {
            let posicao = Posicao::de_fen(fen)?;
            for eu in [Cor::Brancas, Cor::Pretas] {
                let pacote: i32 = termos
                    .iter()
                    .map(|termo| termo(&posicao.tabuleiro, eu))
                    .sum();
                assert_eq!(
                    nota_da_v40(&posicao, eu),
                    nota_da_v38(&posicao, eu) + pacote
                );
                assert_ne!(pacote, 0);
            }
        }
        Ok(())
    }

    // v41 R1: a nota da v41 é a da v38 mais só o cavalo perto do rei e a torre na fileira aberta.
    #[test]
    fn a_nota_da_v41_e_a_da_v38_mais_o_cavalo_e_a_torre() -> Result<(), Erro> {
        let fens = [
            "6k1/5p1p/8/4PN2/8/3R4/5PPP/6K1 w - - 0 1",
            "r1bqkbnr/pppp1ppp/2n5/4p1N1/2B1P3/8/PPPP1PPP/RNBQK2R b KQkq - 3 3",
        ];

        for fen in fens {
            let posicao = Posicao::de_fen(fen)?;
            for eu in [Cor::Brancas, Cor::Pretas] {
                let tabuleiro = &posicao.tabuleiro;
                let pacote =
                    cavalo_perto_do_rei(tabuleiro, eu) + torre_na_fileira_aberta(tabuleiro, eu);
                assert_eq!(
                    nota_da_v41(&posicao, eu),
                    nota_da_v38(&posicao, eu) + pacote
                );
            }
        }
        Ok(())
    }

    // v41 R1: o presente de grego (e a primeira fileira e f7) ficam de fora da v41.
    #[test]
    fn a_v41_nao_ve_o_presente_de_grego() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(DIAGRAMA_62)?;

        assert_eq!(
            nota_da_v41(&posicao, Cor::Brancas),
            nota_da_v38(&posicao, Cor::Brancas)
        );
        Ok(())
    }
}
