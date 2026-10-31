//! Perft nas posições de teste clássicas (valores da Chess Programming Wiki).
//!
//! Cada posição exercita regras diferentes: roques, en passant, promoções,
//! xeques descobertos e peças cravadas. Se um número não bater, há um erro nas regras.

use motor::regras::perft::perft;
use motor::regras::posicao::{FEN_INICIAL, Posicao};

fn contar(fen: &str, esperado: &[u64]) -> Result<(), Box<dyn std::error::Error>> {
    let posicao = Posicao::de_fen(fen)?;
    for (profundidade, &quantidade) in (1..).zip(esperado) {
        assert_eq!(
            perft(&posicao, profundidade),
            quantidade,
            "{fen} na profundidade {profundidade}"
        );
    }
    Ok(())
}

#[test]
fn posicao_inicial() -> Result<(), Box<dyn std::error::Error>> {
    contar(FEN_INICIAL, &[20, 400, 8_902, 197_281, 4_865_609])
}

#[test]
fn kiwipete_roques_en_passant_e_promocoes() -> Result<(), Box<dyn std::error::Error>> {
    contar(
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        &[48, 2_039, 97_862],
    )
}

#[test]
fn final_com_en_passant_e_xeques_descobertos() -> Result<(), Box<dyn std::error::Error>> {
    contar(
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        &[14, 191, 2_812, 43_238, 674_624],
    )
}

#[test]
fn promocoes_e_pecas_cravadas() -> Result<(), Box<dyn std::error::Error>> {
    contar(
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        &[6, 264, 9_467, 422_333],
    )
}

#[test]
fn promocao_com_captura_e_roque() -> Result<(), Box<dyn std::error::Error>> {
    contar(
        "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
        &[44, 1_486, 62_379],
    )
}

#[test]
fn meio_jogo_simetrico() -> Result<(), Box<dyn std::error::Error>> {
    contar(
        "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
        &[46, 2_079, 89_890],
    )
}
