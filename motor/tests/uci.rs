//! O programa de verdade, conversando por UCI como o jogo fará, e escrevendo para o painel.

use std::io::Write;
use std::process::{Command, Stdio};

type Resultado = Result<(), Box<dyn std::error::Error>>;

#[test]
fn a_versao_mais_recente_joga_e_conta_ao_painel() -> Resultado {
    let arquivo_do_painel =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("painel-uci.txt");
    std::fs::write(&arquivo_do_painel, "")?;
    let mut processo = Command::new(env!("CARGO_BIN_EXE_peao"))
        .env("PEAO_PAINEL", &arquivo_do_painel)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;

    processo
        .stdin
        .take()
        .ok_or("sem entrada")?
        .write_all(b"uci\nisready\nucinewgame\nposition startpos moves e2e4\ngo\nquit\n")?;
    let saida = String::from_utf8(processo.wait_with_output()?.stdout)?;
    let painel = std::fs::read_to_string(&arquivo_do_painel)?;

    let respostas: Vec<&str> = saida.lines().collect();
    assert_eq!(
        respostas[..4],
        [
            "id name Peao v11",
            "id author Irlam Fernandes",
            "uciok",
            "readyok"
        ]
    );
    assert!(respostas[4].starts_with("bestmove "));
    let linhas_do_painel: Vec<&str> = painel.lines().collect();
    assert!(linhas_do_painel[0].contains("══════════ Nova partida ══════════"));
    assert!(linhas_do_painel[1].contains("Lance 1 · Adversário (brancas): Peão de e2 para e4"));
    assert!(linhas_do_painel[2].contains("Lance 1 · Eu (pretas): "));
    // v2 R4: a resposta prevista e o material aparecem no painel depois do lance da IA.
    assert!(painel.contains("Espero: "));
    // Desde a v5, o material é o do fim da sequência prevista, que muda com a sequência.
    assert!(painel.contains(" · Material: eu "));
    // v4 R4: quantas peças cada lado tirou de casa.
    assert!(painel.contains("Desenvolvidas: eu "));
    // v8 R8: até onde ela olhou.
    assert!(painel.contains(" · Olhei "));
    // v5 R5: a sequência prevista (a resposta dele, o lance seguinte dela e a resposta seguinte).
    assert!(painel.contains(" · depois eu: "));
    assert!(painel.contains(" · e ele: "));
    // v7 R15: a nota da posição no fim da sequência prevista.
    assert!(painel.contains(" meios-lances: Nota: "));
    assert!(painel.contains("  a b c d e f g h"));
    assert!(
        linhas_do_painel
            .last()
            .is_some_and(|linha| linha.contains("Fim da partida"))
    );
    Ok(())
}
