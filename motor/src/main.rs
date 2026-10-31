//! O programa `peao`: liga a entrada, a saída, os arquivos e o relógio reais às peças testadas.
//!
//! - `peao`: o jogo cadastra este programa como motor e conversa com ele por UCI.
//! - `peao painel`: abre, em outra janela, a tela que conta a partida.

use std::collections::hash_map::RandomState;
use std::fs::{File, OpenOptions};
use std::hash::{BuildHasher, Hasher};
use std::io::{self, Seek, SeekFrom};
use std::path::Path;
use std::thread;
use std::time::Duration;

use motor::jogador::Aleatorio;
use motor::principal::{self, CABECALHO_DO_PAINEL, VARIAVEL_DO_PAINEL};
use motor::{painel, uci};

/// De quanto em quanto tempo o painel olha se o arquivo cresceu.
const INTERVALO_DO_PAINEL: Duration = Duration::from_millis(150);

/// O que cada modo roda, na ordem de [`principal::Modo`].
const MODOS: [fn(&Path) -> io::Result<()>; 2] = [conversar_com_o_jogo, mostrar_o_painel];

fn main() -> io::Result<()> {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    let caminho = principal::caminho_do_painel(std::env::var_os(VARIAVEL_DO_PAINEL));
    MODOS[principal::modo(&argumentos) as usize](&caminho)
}

fn conversar_com_o_jogo(caminho: &Path) -> io::Result<()> {
    // Cada execução sorteia uma semente diferente, sem depender do relógio.
    let semente = RandomState::new().build_hasher().finish();
    let mut sessao = uci::Sessao::nova(
        Box::new(Aleatorio::com_semente(semente)),
        principal::observador_do_painel(abrir(caminho)),
    );
    uci::conversar(&mut sessao, io::stdin().lock(), &mut io::stdout().lock())
}

fn mostrar_o_painel(caminho: &Path) -> io::Result<()> {
    let mut arquivo = abrir(caminho)?;
    arquivo.seek(SeekFrom::End(0))?;
    println!("{CABECALHO_DO_PAINEL}");
    painel::acompanhar(&mut arquivo, &mut io::stdout().lock(), &mut || {
        thread::sleep(INTERVALO_DO_PAINEL);
        true
    })
}

/// O arquivo do painel, criado se não existir; o motor só acrescenta linhas no fim.
fn abrir(caminho: &Path) -> io::Result<File> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .read(true)
        .open(caminho)
}
