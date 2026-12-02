//! O programa `peao`: liga a entrada, a saída, os arquivos e o relógio reais às peças testadas.
//!
//! - `peao`: o jogo cadastra este programa como motor e conversa com ele por UCI.
//! - `peao painel`: abre, em outra janela, a tela que conta a partida.
//! - `peao medir vN [partidas]`: mede a versão na régua, contra o Stockfish.
//! - `peao duelo vA vB [pares]`: duas versões jogam entre si, para saber qual é mais forte.

use std::collections::hash_map::RandomState;
use std::fs::{File, OpenOptions};
use std::hash::{BuildHasher, Hasher};
use std::io::{self, BufReader, Seek, SeekFrom};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use motor::jogador::Relogio;
use motor::principal::{self, CABECALHO_DO_PAINEL, VARIAVEL_DO_PAINEL};
use motor::regua::comando::{self, Ambiente, VARIAVEL_DO_ADVERSARIO};
use motor::regua::medicao::AdversarioEmParalelo;
use motor::regua::motor_externo::MotorExterno;
use motor::{painel, uci, versoes};

/// De quanto em quanto tempo o painel olha se o arquivo cresceu.
const INTERVALO_DO_PAINEL: Duration = Duration::from_millis(150);

/// Roda um modo, com os argumentos e o caminho do arquivo do painel.
type Execucao = fn(&[String], &Path) -> io::Result<()>;

/// O que cada modo roda, na ordem de [`principal::Modo`].
const MODOS: [Execucao; 5] = [
    conversar_com_o_jogo,
    mostrar_o_painel,
    medir,
    duelar,
    duelar_rapido,
];

fn main() -> io::Result<()> {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    let caminho = principal::caminho_do_painel(std::env::var_os(VARIAVEL_DO_PAINEL));
    MODOS[principal::modo(&argumentos) as usize](&argumentos, &caminho)
}

/// Cada execução sorteia uma semente diferente, sem depender do relógio.
fn semente_sorteada() -> u64 {
    RandomState::new().build_hasher().finish()
}

fn conversar_com_o_jogo(_: &[String], caminho: &Path) -> io::Result<()> {
    // No jogo, joga a versão mais recente do caderno, a menos que a variável peça outra.
    let pedida = std::env::var(principal::VARIAVEL_DA_VERSAO).ok();
    let (versao, fabrica) = versoes::versao_pedida(pedida.as_deref());
    let mut sessao = uci::Sessao::nova(
        versao,
        fabrica(semente_sorteada()),
        principal::observador_do_painel(abrir(caminho)),
    )
    .com_relogio(Rc::new(RelogioDoSistema(Instant::now())));
    uci::conversar(&mut sessao, io::stdin().lock(), &mut io::stdout().lock())
}

/// O relógio de verdade, para o jogador saber quanto tempo ainda tem no jogo.
struct RelogioDoSistema(Instant);

impl Relogio for RelogioDoSistema {
    fn milissegundos(&self) -> u64 {
        u64::try_from(self.0.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

fn mostrar_o_painel(_: &[String], caminho: &Path) -> io::Result<()> {
    let mut arquivo = abrir(caminho)?;
    arquivo.seek(SeekFrom::End(0))?;
    println!("{CABECALHO_DO_PAINEL}");
    painel::acompanhar(&mut arquivo, &mut io::stdout().lock(), &mut || {
        thread::sleep(INTERVALO_DO_PAINEL);
        true
    })
}

fn duelar(argumentos: &[String], _: &Path) -> io::Result<()> {
    let pedido = comando::pedido_de_duelo(argumentos).map_err(io::Error::other)?;
    comando::duelar_e_relatar(&pedido, semente_sorteada(), &mut io::stdout())
}

/// O instante em que o programa começou, para o relógio do duelo rápido.
static INICIO: OnceLock<Instant> = OnceLock::new();

/// Os milissegundos desde o começo do programa.
fn milissegundos_desde_o_inicio() -> u64 {
    let inicio = INICIO.get_or_init(Instant::now);
    u64::try_from(inicio.elapsed().as_millis()).unwrap_or(u64::MAX)
}

fn duelar_rapido(argumentos: &[String], _: &Path) -> io::Result<()> {
    let pedido = comando::pedido_de_duelo_rapido(argumentos).map_err(io::Error::other)?;
    comando::duelar_rapido_e_relatar(
        &pedido,
        semente_sorteada(),
        milissegundos_desde_o_inicio,
        &mut io::stdout(),
    )
}

fn medir(argumentos: &[String], _: &Path) -> io::Result<()> {
    let pedido = comando::pedido_de_medicao(argumentos).map_err(io::Error::other)?;
    let caminho = comando::caminho_do_adversario(std::env::var_os(VARIAVEL_DO_ADVERSARIO));
    let simultaneas = comando::partidas_simultaneas(&[pedido.fabrica]);
    let (processos, mut adversarios): (Vec<_>, Vec<_>) = (0..simultaneas)
        .map(|_| abrir_adversario(&caminho))
        .collect::<io::Result<Vec<_>>>()?
        .into_iter()
        .unzip();
    let raiz = std::env::current_dir()?;
    let segundos = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |duracao| duracao.as_secs());
    let commit = comando::commit_atual(&raiz);
    let ambiente = Ambiente {
        raiz: &raiz,
        semente: semente_sorteada(),
        segundos,
        commit: &commit,
    };
    let medido = comando::medir_e_registrar(&pedido, ambiente, &mut adversarios, &mut io::stdout());
    // Fechar a entrada dos adversários faz eles terminarem.
    drop(adversarios);
    processos
        .into_iter()
        .try_for_each(|mut processo| processo.wait().map(|_| ()))?;
    medido
}

/// Abre um adversário, com o processo dele, para conversar por UCI.
fn abrir_adversario(caminho: &Path) -> io::Result<(Child, AdversarioEmParalelo)> {
    let mut processo = Command::new(caminho)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|erro| {
            io::Error::other(format!(
                "não abriu o adversário {}: {erro}",
                caminho.display()
            ))
        })?;
    let entrada = processo
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("sem saída"))?;
    let saida = processo
        .stdin
        .take()
        .ok_or_else(|| io::Error::other("sem entrada"))?;
    Ok((
        processo,
        Box::new(MotorExterno::novo(BufReader::new(entrada), saida)),
    ))
}

/// O arquivo do painel, criado se não existir; o motor só acrescenta linhas no fim.
fn abrir(caminho: &Path) -> io::Result<File> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .read(true)
        .open(caminho)
}
