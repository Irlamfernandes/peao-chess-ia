//! A régua de verdade (REGUA R12): `peao medir v0`, com um motor UCI como adversário.
//!
//! O adversário aqui é o próprio Peão (que também fala UCI), para o teste não depender do
//! Stockfish estar instalado. Ele ignora os comandos de força, como o UCI manda.

use std::path::Path;
use std::process::Command;

type Resultado = Result<(), Box<dyn std::error::Error>>;

#[test]
fn mede_a_v0_contra_um_motor_uci_e_registra_no_historico() -> Resultado {
    let raiz = Path::new(env!("CARGO_TARGET_TMPDIR")).join("regua-de-ponta-a-ponta");
    let _ = std::fs::remove_dir_all(&raiz);
    std::fs::create_dir_all(&raiz)?;
    let peao = env!("CARGO_BIN_EXE_peao");

    let execucao = Command::new(peao)
        .args(["medir", "v0", "2"])
        .current_dir(&raiz)
        .env("PEAO_ADVERSARIO", peao)
        .env("PEAO_VERSAO", "v1")
        .env("PEAO_PAINEL", raiz.join("painel.txt"))
        .output()?;

    let relato = String::from_utf8(execucao.stdout)?;
    let historico = std::fs::read_to_string(raiz.join("relatorios/historico.jsonl"))?;
    assert!(execucao.status.success(), "{relato}");
    // As partidas de um nível jogam ao mesmo tempo: a ordem em que terminam varia.
    assert!(relato.starts_with("Medindo a v0 (2 partidas por nível)\nNível 1 · partida "));
    assert!(relato.contains("Nível 1 · partida 1 (brancas): "));
    assert!(relato.contains("Nível 1 · partida 2 (pretas): "));
    assert!(relato.contains("\nAdversário: Peao v1\n"));
    assert!(relato.contains("\nNível vencido: "));
    assert_eq!(historico.lines().count(), 1);
    assert!(historico.contains("\"versao\":\"v0\""));
    assert!(historico.contains("\"adversario\":\"Peao v1\""));
    Ok(())
}

#[test]
fn explica_quando_o_pedido_esta_errado() -> Resultado {
    let execucao = Command::new(env!("CARGO_BIN_EXE_peao"))
        .args(["medir", "v99"])
        .output()?;

    assert!(!execucao.status.success());
    assert!(String::from_utf8(execucao.stderr)?.contains("versão desconhecida: 'v99'"));
    Ok(())
}
