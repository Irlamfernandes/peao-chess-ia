//! O protocolo UCI: a conversa de texto com o jogo, que cadastra a IA como motor externo.
//!
//! O jogo manda a posição (`position`) e pede um lance (`go`); a IA responde
//! `bestmove`. Antes de responder, ela publica o último lance do adversário e o
//! dela, para o painel contar a partida (decisão 0012).

use std::io::{self, BufRead, Write};
use std::rc::Rc;

use crate::acontecimento::{Acontecimento, Autor, Observador};
use crate::jogador::{Jogador, Prazo, Relogio};
use crate::narracao::descrever;
use crate::regras::cor::Cor;
use crate::regras::lance::Lance;
use crate::regras::partida::Partida;
use crate::regras::posicao::Posicao;

/// O que a sessão devolve ao jogo para cada linha recebida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resposta {
    /// Linhas para escrever ao jogo (pode não ter nenhuma).
    Linhas(Vec<String>),
    /// O jogo mandou `quit`: a conversa acabou.
    Encerrar,
}

impl Resposta {
    /// Uma resposta sem linhas, para os comandos que só mudam o estado.
    const NADA: Self = Self::Linhas(Vec::new());

    /// As linhas, ou `None` para encerrar a conversa.
    fn linhas(self) -> Option<Vec<String>> {
        match self {
            Self::Linhas(linhas) => Some(linhas),
            Self::Encerrar => None,
        }
    }
}

/// Trata um comando, recebendo o que veio depois do nome dele.
type Tratador = fn(&mut Sessao, &str) -> Resposta;

/// Tabela de despacho: nome do comando UCI → quem o trata.
const COMANDOS: [(&str, Tratador); 6] = [
    ("uci", apresentar),
    ("isready", confirmar_que_esta_pronta),
    ("ucinewgame", comecar_partida),
    ("position", posicionar),
    ("go", jogar),
    ("quit", encerrar),
];

/// O autor que a IA informa ao jogo.
const AUTOR: &str = "Irlam Fernandes";

/// O lance que o UCI usa para dizer "não tenho lance".
const LANCE_NULO: &str = "0000";

/// A conversa com o jogo: a partida atual, quem escolhe os lances e quem acompanha.
pub struct Sessao {
    /// A versão que está jogando (`v0`, `v1`...), mostrada no jogo como `Peao vN`.
    versao: String,
    partida: Partida,
    /// O último lance do adversário, com a posição de antes dele, ainda não contado ao painel.
    lance_do_adversario: Option<(Posicao, Lance)>,
    /// Já houve partida nesta conversa? (O jogo também abre a IA só para cadastrá-la.)
    em_partida: bool,
    jogador: Box<dyn Jogador>,
    observador: Box<dyn Observador>,
    /// O relógio do jogo, se houver: sem ele, o jogador pensa pelo orçamento de posições.
    relogio: Option<Rc<dyn Relogio>>,
}

impl Sessao {
    /// Uma sessão nova, na posição inicial, com a versão que vai jogar.
    #[must_use]
    pub fn nova(versao: &str, jogador: Box<dyn Jogador>, observador: Box<dyn Observador>) -> Self {
        Self {
            versao: versao.to_owned(),
            partida: Partida::nova(Posicao::inicial()),
            lance_do_adversario: None,
            em_partida: false,
            jogador,
            observador,
            relogio: None,
        }
    }

    /// A mesma sessão, com o relógio que o jogo usa (v11 R1).
    #[must_use]
    pub fn com_relogio(mut self, relogio: Rc<dyn Relogio>) -> Self {
        self.relogio = Some(relogio);
        self
    }

    /// Avisa o jogador até quando pensar: só há prazo se o jogo disse o tempo e há relógio.
    fn dar_o_prazo(&mut self, argumentos: &str, vez: Cor) {
        let prazo = tempo_do_lance(argumentos, vez)
            .zip(self.relogio.clone())
            .map(|(tempo, relogio)| Prazo {
                ate: relogio.milissegundos() + tempo,
                relogio,
            });
        self.jogador.pensar_ate(prazo);
    }

    /// Responde a uma linha que o jogo mandou. Comandos desconhecidos são ignorados, como pede o UCI.
    pub fn responder(&mut self, linha: &str) -> Resposta {
        let linha = linha.trim();
        let (nome, argumentos) = linha.split_once(' ').unwrap_or((linha, ""));
        COMANDOS
            .iter()
            .find(|(comando, _)| *comando == nome)
            .map_or(Resposta::NADA, |(_, tratar)| tratar(self, argumentos))
    }

    /// Refaz a partida com os lances do jogo e guarda o último, que é do adversário.
    fn montar(&mut self, inicio: Posicao, lances: &[Lance]) {
        let mut partida = Partida::nova(inicio);
        self.em_partida = true;
        self.lance_do_adversario = lances
            .iter()
            .map(|&lance| {
                let antes = *partida.posicao();
                partida.jogar(lance).ok().map(|()| (antes, lance))
            })
            .last()
            .flatten();
        self.partida = partida;
    }

    fn contar(&mut self, acontecimentos: impl IntoIterator<Item = Acontecimento>) {
        for acontecimento in acontecimentos {
            self.observador.notificar(&acontecimento);
        }
    }
}

/// O nome em ASCII (`Peao`, sem til), que todo jogo mostra direito.
fn apresentar(sessao: &mut Sessao, _: &str) -> Resposta {
    Resposta::Linhas(vec![
        format!("id name Peao {}", sessao.versao),
        format!("id author {AUTOR}"),
        "uciok".to_owned(),
    ])
}

fn confirmar_que_esta_pronta(_: &mut Sessao, _: &str) -> Resposta {
    Resposta::Linhas(vec!["readyok".to_owned()])
}

fn comecar_partida(sessao: &mut Sessao, _: &str) -> Resposta {
    sessao.contar([Acontecimento::NovaPartida]);
    Resposta::NADA
}

/// `position startpos [moves ...]` ou `position fen <FEN> [moves ...]`.
fn posicionar(sessao: &mut Sessao, argumentos: &str) -> Resposta {
    // Uma posição que não entendemos é ignorada, como todo comando estranho no UCI.
    if let Some((inicio, lances)) = ler_posicao(argumentos) {
        sessao.montar(inicio, &lances);
    }
    Resposta::NADA
}

/// Quanto tempo deixar de folga, para o lance chegar antes de o relógio acabar.
const MARGEM_DO_RELOGIO: u64 = 50;

/// Em quantos lances dividir o tempo que resta, quando o jogo não diz.
const LANCES_ATE_O_CONTROLE: u64 = 30;

/// Quanto pensar no lance, pelo `go`: `movetime`, ou o que resta para quem joga dividido pelos
/// lances até o controle, mais três quartos do incremento, sem passar de um terço do que resta.
/// Sem tempo informado, `None`: vale o orçamento de posições (v11 R1).
#[must_use]
pub fn tempo_do_lance(argumentos: &str, vez: Cor) -> Option<u64> {
    const RESTANTES: [&str; 2] = ["wtime", "btime"];
    const INCREMENTOS: [&str; 2] = ["winc", "binc"];
    let campos: Vec<&str> = argumentos.split_whitespace().collect();
    let valor = |nome: &str| {
        campos
            .windows(2)
            .find(|par| par[0] == nome)
            .and_then(|par| par[1].parse::<u64>().ok())
    };
    let por_lance = valor("movetime");
    let pelo_relogio = || {
        let restante = valor(RESTANTES[vez.indice()])?;
        let incremento = valor(INCREMENTOS[vez.indice()]).unwrap_or(0);
        let lances = valor("movestogo").unwrap_or(LANCES_ATE_O_CONTROLE).max(1);
        Some((restante / lances + incremento * 3 / 4).min(restante / 3))
    };
    por_lance
        .or_else(pelo_relogio)
        .map(|tempo| tempo.saturating_sub(MARGEM_DO_RELOGIO))
}

/// Conta ao painel o lance do adversário, escolhe o lance, conta-o também e responde.
fn jogar(sessao: &mut Sessao, argumentos: &str) -> Resposta {
    let posicao = *sessao.partida.posicao();
    sessao.dar_o_prazo(argumentos, posicao.vez);
    let do_adversario = sessao
        .lance_do_adversario
        .take()
        .map(|(antes, lance)| lance_contado(Autor::Adversario, &antes, lance));
    sessao.jogador.ver_a_partida(sessao.partida.anteriores());
    let escolhido = sessao.jogador.escolher(&posicao);
    let meu = escolhido.map(|lance| lance_contado(Autor::Eu, &posicao, lance));
    let comentario = escolhido
        .and_then(|lance| sessao.jogador.comentar(&posicao.com_lance(lance)))
        .map(Acontecimento::Comentario);
    sessao.contar(do_adversario.into_iter().chain(meu).chain(comentario));
    let texto = escolhido.map_or_else(|| LANCE_NULO.to_owned(), |lance| lance.to_string());
    Resposta::Linhas(vec![format!("bestmove {texto}")])
}

/// Encerra a conversa, avisando o painel se uma partida foi jogada.
fn encerrar(sessao: &mut Sessao, _: &str) -> Resposta {
    let fim = sessao.em_partida.then_some(Acontecimento::FimDaPartida);
    sessao.contar(fim);
    Resposta::Encerrar
}

/// O acontecimento de um lance, com o número e a cor de quem jogou e a narração.
fn lance_contado(autor: Autor, antes: &Posicao, lance: Lance) -> Acontecimento {
    Acontecimento::Lance {
        autor,
        numero: antes.numero_do_lance.get(),
        cor: antes.vez,
        descricao: descrever(antes, lance),
        tabuleiro: antes.com_lance(lance).tabuleiro,
    }
}

/// Lê a posição de partida e os lances do comando `position`; `None` se não entender.
fn ler_posicao(argumentos: &str) -> Option<(Posicao, Vec<Lance>)> {
    let (inicio, lances) = argumentos.split_once("moves").unwrap_or((argumentos, ""));
    let inicio = inicio.trim();
    let posicao = inicio.strip_prefix("fen").map_or_else(
        || (inicio == "startpos").then(Posicao::inicial),
        |fen| Posicao::de_fen(fen.trim()).ok(),
    )?;
    let lances = lances
        .split_whitespace()
        .map(Lance::de_texto)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    Some((posicao, lances))
}

/// Conversa com o jogo até ele mandar `quit` ou fechar a entrada.
///
/// # Errors
/// O erro de escrita na saída, se houver.
pub fn conversar(
    sessao: &mut Sessao,
    entrada: impl BufRead,
    saida: &mut impl Write,
) -> io::Result<()> {
    entrada
        .lines()
        .map_while(Result::ok)
        .map_while(|linha| sessao.responder(&linha).linhas())
        .try_for_each(|linhas| {
            linhas
                .iter()
                .try_for_each(|linha| writeln!(saida, "{linha}"))
                .and_then(|()| saida.flush())
        })
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::acontecimento::{Acontecimento, Ninguem};
    use crate::jogador::Aleatorio;
    use crate::regras::lance::Lance;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    type Resultado = Result<(), Box<dyn std::error::Error>>;

    /// Um observador que guarda tudo o que recebeu.
    #[derive(Clone, Default)]
    struct Gravador(Rc<RefCell<Vec<Acontecimento>>>);

    impl Observador for Gravador {
        fn notificar(&mut self, acontecimento: &Acontecimento) {
            self.0.borrow_mut().push(acontecimento.clone());
        }
    }

    impl Gravador {
        /// O que o painel mostraria de cada acontecimento recebido.
        fn recebidos(&self) -> Vec<String> {
            self.0.borrow().iter().map(ToString::to_string).collect()
        }
    }

    /// Um jogador que sempre escolhe o mesmo lance, para os testes saberem a resposta.
    struct Fixo(Option<Lance>);

    impl Jogador for Fixo {
        fn escolher(&mut self, _posicao: &Posicao) -> Option<Lance> {
            self.0
        }
    }

    fn sessao_com(jogador: impl Jogador + 'static) -> (Sessao, Gravador) {
        let gravador = Gravador::default();
        let sessao = Sessao::nova("v0", Box::new(jogador), Box::new(gravador.clone()));
        (sessao, gravador)
    }

    /// Um jogador que joga e4 e comenta o lance.
    struct Comentarista;

    impl Jogador for Comentarista {
        fn escolher(&mut self, _posicao: &Posicao) -> Option<Lance> {
            Lance::de_texto("e2e4").ok()
        }

        fn comentar(&self, depois: &Posicao) -> Option<String> {
            Some(format!("agora é a vez das {:?}", depois.vez))
        }
    }

    fn linhas(texto: &[&str]) -> Resposta {
        Resposta::Linhas(texto.iter().map(ToString::to_string).collect())
    }

    #[test]
    fn se_apresenta_ao_jogo() {
        let (mut sessao, _) = sessao_com(Fixo(None));

        assert_eq!(
            sessao.responder("uci"),
            linhas(&["id name Peao v0", "id author Irlam Fernandes", "uciok"])
        );
    }

    #[test]
    fn se_apresenta_com_o_nome_da_versao() {
        let mut sessao = Sessao::nova("v1", Box::new(Fixo(None)), Box::new(Ninguem));

        assert_eq!(
            sessao.responder("uci"),
            linhas(&["id name Peao v1", "id author Irlam Fernandes", "uciok"])
        );
    }

    /// Um jogador que anota quantas posições anteriores viu.
    struct Atento(Rc<Cell<usize>>);

    impl Jogador for Atento {
        fn ver_a_partida(&mut self, anteriores: &[Posicao]) {
            self.0.set(anteriores.len());
        }

        fn escolher(&mut self, _posicao: &Posicao) -> Option<Lance> {
            None
        }
    }

    // v9 R3: antes do lance, o jogador vê as posições anteriores da partida.
    #[test]
    fn o_uci_mostra_a_partida_ao_jogador() {
        let vistas = Rc::new(Cell::new(0));
        let (mut sessao, _) = sessao_com(Atento(Rc::clone(&vistas)));

        sessao.responder("position startpos moves e2e4 e7e5");
        sessao.responder("go");

        assert_eq!(vistas.get(), 2);
    }

    // v11 R1: o tempo do lance sai do que resta para quem joga, com uma margem.
    #[test]
    fn le_o_tempo_do_lance() {
        assert_eq!(
            tempo_do_lance("wtime 60000 btime 50000 winc 0 binc 0", Cor::Brancas),
            Some(1_950)
        );
        assert_eq!(
            tempo_do_lance(
                "wtime 60000 btime 3000 winc 0 binc 1000 movestogo 2",
                Cor::Pretas
            ),
            Some(950)
        );
        assert_eq!(tempo_do_lance("movetime 500", Cor::Brancas), Some(450));
    }

    #[test]
    fn sem_tempo_nao_ha_prazo() {
        assert_eq!(tempo_do_lance("", Cor::Brancas), None);
        assert_eq!(tempo_do_lance("depth 5", Cor::Brancas), None);
        assert_eq!(tempo_do_lance("wtime x", Cor::Brancas), None);
    }

    /// Um jogador que anota o prazo que recebeu.
    struct Apressado(Rc<Cell<Option<u64>>>);

    impl Jogador for Apressado {
        fn pensar_ate(&mut self, prazo: Option<Prazo>) {
            self.0.set(prazo.map(|prazo| prazo.ate));
        }

        fn escolher(&mut self, _posicao: &Posicao) -> Option<Lance> {
            None
        }
    }

    /// Um relógio parado.
    struct Parado;

    impl Relogio for Parado {
        fn milissegundos(&self) -> u64 {
            1_000
        }
    }

    // v11 R1: com relógio, o UCI passa ao jogador até quando pensar; sem tempo, não passa.
    #[test]
    fn o_uci_passa_o_prazo_ao_jogador() {
        let prazo = Rc::new(Cell::new(None));
        let (sessao, _) = sessao_com(Apressado(Rc::clone(&prazo)));
        let mut sessao = sessao.com_relogio(Rc::new(Parado));

        sessao.responder("go");
        let sem_tempo = prazo.get();
        sessao.responder("go movetime 500");

        assert_eq!(sem_tempo, None);
        assert_eq!(prazo.get(), Some(1_450));
    }

    // v1 R6: o comentário do jogador vai para o painel logo depois do lance dele.
    #[test]
    fn conta_ao_painel_o_comentario_do_jogador() {
        let (mut sessao, gravador) = sessao_com(Comentarista);

        sessao.responder("position startpos");
        sessao.responder("go");

        assert_eq!(
            gravador.recebidos(),
            [
                "Lance 1 · Eu (brancas): Peão de e2 para e4",
                "  agora é a vez das Pretas",
            ]
        );
    }

    #[test]
    fn avisa_que_esta_pronta() {
        let (mut sessao, _) = sessao_com(Fixo(None));

        assert_eq!(sessao.responder("isready"), linhas(&["readyok"]));
    }

    #[test]
    fn ignora_comandos_desconhecidos_e_linhas_vazias() {
        let (mut sessao, _) = sessao_com(Fixo(None));

        assert_eq!(sessao.responder("debug on"), linhas(&[]));
        assert_eq!(sessao.responder(""), linhas(&[]));
    }

    #[test]
    fn encerra_com_quit() {
        let (mut sessao, _) = sessao_com(Fixo(None));

        assert_eq!(sessao.responder("quit"), Resposta::Encerrar);
    }

    #[test]
    fn responde_o_lance_que_o_jogador_escolheu() -> Resultado {
        let (mut sessao, _) = sessao_com(Fixo(Some(Lance::de_texto("e7e5")?)));

        sessao.responder("position startpos moves e2e4");

        assert_eq!(
            sessao.responder("go wtime 60000 btime 60000"),
            linhas(&["bestmove e7e5"])
        );
        Ok(())
    }

    #[test]
    fn o_jogador_recebe_a_posicao_que_o_jogo_mandou() {
        let (mut sessao, _) = sessao_com(Aleatorio::com_semente(5));

        // O único lance legal é o rei capturar a dama.
        sessao.responder("position fen 7k/8/8/8/8/8/1q6/K7 w - - 0 1");

        assert_eq!(sessao.responder("go"), linhas(&["bestmove a1b2"]));
    }

    #[test]
    fn sem_lance_legal_responde_o_lance_nulo() {
        let (mut sessao, _) = sessao_com(Aleatorio::com_semente(5));

        sessao.responder("position fen 7k/6Q1/6K1/8/8/8/8/8 b - - 0 1");

        assert_eq!(sessao.responder("go"), linhas(&["bestmove 0000"]));
    }

    #[test]
    fn conta_ao_painel_o_lance_do_adversario_e_o_meu() -> Resultado {
        let (mut sessao, gravador) = sessao_com(Fixo(Some(Lance::de_texto("g8f6")?)));

        sessao.responder("position startpos moves e2e4 e7e5 g1f3");
        sessao.responder("go");

        assert_eq!(
            gravador.recebidos(),
            [
                "Lance 2 · Adversário (brancas): Cavalo de g1 para f3",
                "Lance 2 · Eu (pretas): Cavalo de g8 para f6",
            ]
        );
        Ok(())
    }

    #[test]
    fn o_lance_leva_o_tabuleiro_de_depois_dele() -> Resultado {
        let gravador = Gravador::default();
        let mut sessao = Sessao::nova(
            "v0",
            Box::new(Fixo(Some(Lance::de_texto("e2e4")?))),
            Box::new(gravador.clone()),
        );

        sessao.responder("position startpos");
        sessao.responder("go");

        let esperado = Posicao::inicial()
            .com_lance(Lance::de_texto("e2e4")?)
            .tabuleiro;
        assert_eq!(gravador.0.borrow()[0].tabuleiro(), Some(&esperado));
        Ok(())
    }

    #[test]
    fn jogando_de_brancas_no_comeco_nao_ha_lance_do_adversario() -> Resultado {
        let (mut sessao, gravador) = sessao_com(Fixo(Some(Lance::de_texto("e2e4")?)));

        sessao.responder("position startpos");
        sessao.responder("go");

        assert_eq!(
            gravador.recebidos(),
            ["Lance 1 · Eu (brancas): Peão de e2 para e4"]
        );
        Ok(())
    }

    #[test]
    fn o_lance_do_adversario_e_contado_uma_vez_so() -> Resultado {
        let (mut sessao, gravador) = sessao_com(Fixo(Some(Lance::de_texto("e7e5")?)));

        sessao.responder("position startpos moves e2e4");
        sessao.responder("go");
        sessao.responder("go");

        assert_eq!(gravador.recebidos().len(), 3);
        Ok(())
    }

    #[test]
    fn avisa_o_fim_da_partida_quando_o_jogo_encerra() -> Resultado {
        let (mut sessao, gravador) = sessao_com(Fixo(Some(Lance::de_texto("e2e4")?)));

        sessao.responder("position startpos");
        sessao.responder("go");
        sessao.responder("quit");

        assert_eq!(
            gravador.recebidos().last().map(String::as_str),
            Some("══════════ Fim da partida ══════════")
        );
        Ok(())
    }

    #[test]
    fn sem_partida_o_encerramento_nao_aparece_no_painel() {
        let (mut sessao, gravador) = sessao_com(Fixo(None));

        sessao.responder("uci");
        sessao.responder("quit");

        assert_eq!(gravador.recebidos(), Vec::<String>::new());
    }

    #[test]
    fn avisa_o_painel_da_nova_partida() {
        let (mut sessao, gravador) = sessao_com(Fixo(None));

        assert_eq!(sessao.responder("ucinewgame"), linhas(&[]));

        assert_eq!(gravador.recebidos(), ["══════════ Nova partida ══════════"]);
    }

    #[test]
    fn ignora_posicoes_que_nao_entende() -> Resultado {
        let (mut sessao, gravador) = sessao_com(Fixo(Some(Lance::de_texto("e2e4")?)));

        let respostas: Vec<_> = [
            "position",
            "position qualquer",
            "position fen nada",
            "position startpos moves e2e9",
        ]
        .iter()
        .map(|linha| sessao.responder(linha))
        .collect();
        sessao.responder("go");

        assert!(respostas.iter().all(|resposta| *resposta == linhas(&[])));

        assert_eq!(gravador.recebidos().len(), 1);
        Ok(())
    }

    #[test]
    fn conversa_ate_o_quit() -> Resultado {
        let (mut sessao, _) = sessao_com(Fixo(None));
        let entrada = "uci\nisready\nquit\nisready\n".as_bytes();
        let mut saida = Vec::new();

        conversar(&mut sessao, entrada, &mut saida)?;

        assert_eq!(
            String::from_utf8(saida)?,
            "id name Peao v0\nid author Irlam Fernandes\nuciok\nreadyok\n"
        );
        Ok(())
    }

    #[test]
    fn conversa_ate_a_entrada_acabar() -> Resultado {
        let mut sessao = Sessao::nova("v0", Box::new(Fixo(None)), Box::new(Ninguem));
        let mut saida = Vec::new();

        conversar(&mut sessao, "isready\n".as_bytes(), &mut saida)?;

        assert_eq!(String::from_utf8(saida)?, "readyok\n");
        Ok(())
    }
}
