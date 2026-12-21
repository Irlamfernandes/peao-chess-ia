//! O comando `peao medir vN [partidas]`: lê o pedido, mede e registra no histórico (REGUA R12).

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use std::fs::{self, OpenOptions};
use std::process::Command;

use crate::regua::andamento::{
    Cabecalho, JaJogadas, ler_andamento, ler_partidas_guardadas, linha_da_partida,
    linha_do_cabecalho,
};
use crate::regua::arbitro::Desfecho;
use crate::regua::conferencia::{Hora, Juiz, PROFUNDIDADE_DO_JUIZ, conferir, relato_da_qualidade};
use crate::regua::duelo::{Duelo, Ritmo, SEM_PRESSA, relato_do_duelo};
use crate::regua::erros::{Analista, procurar_erros, relato_do_erro, resumo_dos_erros};
use crate::regua::historico::{
    ARQUIVO_DO_HISTORICO, Identificacao, data_do_instante, linha_do_historico,
};
use crate::regua::medicao::{AdversarioEmParalelo, Condicoes, Medicao, Retomada, medir};
use crate::regua::pgn::{Origem, pgn};
use crate::regua::placar::{PARTIDAS_POR_NIVEL, Placar, nivel_vencido};
use crate::versoes::{Fabrica, fabrica_da_versao, fabrica_de_um_nucleo, versoes_conhecidas};

/// Como usar o comando.
const USO: &str = "uso: peao medir <versão> [partidas por nível]";

/// Quantas partidas jogam ao mesmo tempo: uma por núcleo, deixando um livre (REGUA R14).
pub const PARTIDAS_SIMULTANEAS: usize = 3;

/// As linhas de execução do notebook do usuário (4 núcleos, 8 linhas), divididas entre as
/// partidas simultâneas e o Stockfish (v14 R5).
const LINHAS_DO_NOTEBOOK: usize = 8;

/// Quantas partidas jogam ao mesmo tempo: as que cabem no notebook com a versão que usa mais
/// núcleos, até [`PARTIDAS_SIMULTANEAS`] (v14 R5).
#[must_use]
pub fn partidas_simultaneas(fabricas: &[Fabrica]) -> usize {
    let mais_nucleos = fabricas
        .iter()
        .map(|fabrica| fabrica(0).nucleos())
        .max()
        .unwrap_or(1);
    (LINHAS_DO_NOTEBOOK / mais_nucleos.max(1)).clamp(1, PARTIDAS_SIMULTANEAS)
}

/// O commit registrado quando não dá para saber qual é.
const COMMIT_DESCONHECIDO: &str = "desconhecido";

/// A variável de ambiente que muda qual motor é o adversário.
pub const VARIAVEL_DO_ADVERSARIO: &str = "PEAO_ADVERSARIO";

/// O Stockfish instalado pelo `apt` no Ubuntu.
pub const ADVERSARIO_PADRAO: &str = "/usr/games/stockfish";

/// O que o usuário pediu para medir.
#[derive(Debug, Clone)]
pub struct PedidoDeMedicao {
    /// O nome da versão (`v0`, `v1`...).
    pub versao: String,
    /// Como criar o jogador dessa versão.
    pub fabrica: Fabrica,
    /// Quantas partidas em cada nível.
    pub partidas_por_nivel: usize,
}

/// O que vem de fora do motor: onde gravar, a semente sorteada, o relógio e o commit.
#[derive(Debug, Clone, Copy)]
pub struct Ambiente<'a> {
    /// A raiz do projeto (onde fica `relatorios/`).
    pub raiz: &'a Path,
    /// A semente da IA nesta medição.
    pub semente: u64,
    /// O instante da medição, em segundos desde 1970.
    pub segundos: u64,
    /// O commit do motor.
    pub commit: &'a str,
}

/// Qual motor é o adversário: a variável de ambiente ou o Stockfish do `apt`.
#[must_use]
pub fn caminho_do_adversario(variavel: Option<OsString>) -> PathBuf {
    variavel.map_or_else(|| PathBuf::from(ADVERSARIO_PADRAO), PathBuf::from)
}

/// Lê `medir <versão> [partidas por nível]`.
///
/// # Errors
/// Uma mensagem em português quando falta a versão, ela não existe ou o número é inválido.
pub fn pedido_de_medicao(argumentos: &[String]) -> Result<PedidoDeMedicao, String> {
    let versao = argumentos.get(1).ok_or_else(|| USO.to_owned())?;
    let fabrica = fabrica_ou_erro(versao)?;
    let partidas_por_nivel = argumentos
        .get(2)
        .map_or(Ok(PARTIDAS_POR_NIVEL), |texto| ler_partidas(texto))?;
    Ok(PedidoDeMedicao {
        versao: versao.clone(),
        fabrica,
        partidas_por_nivel,
    })
}

/// A fábrica da versão, ou a explicação de que ela não existe.
pub(crate) fn fabrica_ou_erro(versao: &str) -> Result<Fabrica, String> {
    fabrica_da_versao(versao).ok_or_else(|| {
        format!(
            "versão desconhecida: '{versao}' (conhecidas: {})",
            versoes_conhecidas()
        )
    })
}

/// Quantos pares de partidas o duelo joga, se o pedido não disser (REGUA R15).
pub const PARES_DO_DUELO: usize = 20;

/// Como pedir um duelo.
const USO_DO_DUELO: &str = "uso: peao duelo <versão A> <versão B> [pares de partidas]";

/// O duelo que o usuário pediu.
#[derive(Debug, Clone)]
pub struct PedidoDeDuelo {
    /// O nome e a fábrica de cada versão, A e B.
    pub versoes: [(String, Fabrica); 2],
    /// Quantos pares de partidas (cada abertura com as duas cores).
    pub pares: usize,
}

/// Lê `duelo <versão A> <versão B> [pares]` (REGUA R15).
///
/// # Errors
/// Uma mensagem em português quando falta uma versão, ela não existe ou o número é inválido.
pub fn pedido_de_duelo(argumentos: &[String]) -> Result<PedidoDeDuelo, String> {
    pedido_com(argumentos, USO_DO_DUELO, PARES_DO_DUELO)
}

/// No duelo rápido, quem para é o relógio: os pares, sem número, nunca acabam antes dele (REGUA R16).
pub const PARES_DO_RAPIDO: usize = 1_000;

/// Como pedir um duelo rápido.
const USO_DO_RAPIDO: &str = "uso: peao rapido <versão A> <versão B> [pares de partidas]";

/// Quantos milissegundos cada lance pode levar no duelo rápido (REGUA R16).
const MILISSEGUNDOS_POR_LANCE: u64 = 100;

/// Quantas partidas do duelo rápido jogam ao mesmo tempo: uma por linha de execução, já que
/// cada versão pensa com um núcleo só e, em cada partida, só um lado pensa de cada vez
/// (REGUA R20).
const PARTIDAS_DO_RAPIDO: usize = LINHAS_DO_NOTEBOOK;

/// Depois de quanto tempo, em milissegundos, nenhuma partida nova começa: 9 minutos, para as
/// que estão em jogo terminarem antes dos 10 (REGUA R16).
pub(crate) const PARAR_DE_COMECAR_EM: u64 = 9 * 60 * 1_000;

/// Lê `rapido <versão A> <versão B> [pares]` (REGUA R16).
///
/// # Errors
/// Uma mensagem em português quando falta uma versão, ela não existe ou o número é inválido.
pub fn pedido_de_duelo_rapido(argumentos: &[String]) -> Result<PedidoDeDuelo, String> {
    let pedido = pedido_com(argumentos, USO_DO_RAPIDO, PARES_DO_RAPIDO)?;
    // Cada versão com um núcleo só, para caberem mais partidas ao mesmo tempo (REGUA R20).
    let versoes = pedido
        .versoes
        .map(|(nome, fabrica)| (nome.clone(), fabrica_de_um_nucleo(&nome).unwrap_or(fabrica)));
    Ok(PedidoDeDuelo { versoes, ..pedido })
}

/// Lê as duas versões e os pares, com o uso e o número padrão de cada comando.
fn pedido_com(argumentos: &[String], uso: &str, pares: usize) -> Result<PedidoDeDuelo, String> {
    let versao = |posicao: usize| -> Result<(String, Fabrica), String> {
        let nome = argumentos.get(posicao).ok_or_else(|| uso.to_owned())?;
        Ok((nome.clone(), fabrica_ou_erro(nome)?))
    };
    let versoes = [versao(1)?, versao(2)?];
    let pares = argumentos
        .get(3)
        .map_or(Ok(pares), |texto| ler_partidas(texto))?;
    Ok(PedidoDeDuelo { versoes, pares })
}

/// Joga o duelo, relata cada partida e termina com o placar e o veredito (REGUA R15).
///
/// # Errors
/// O erro de escrita na saída.
pub fn duelar_e_relatar(
    pedido: &PedidoDeDuelo,
    semente: u64,
    saida: &mut dyn Write,
) -> io::Result<()> {
    let [(nome_a, _), (nome_b, _)] = &pedido.versoes;
    let partidas = 2 * pedido.pares;
    let cabecalho = format!("Duelo: {nome_a} (A) contra {nome_b} (B), {partidas} partidas");
    let simultaneas = partidas_simultaneas(&pedido.versoes.clone().map(|(_, fabrica)| fabrica));
    duelar_no_ritmo(
        pedido,
        (semente, simultaneas),
        SEM_PRESSA,
        &cabecalho,
        saida,
    )
    .map(|_| ())
}

/// O duelo rápido: 100 ms por lance e nenhuma partida nova depois de 9 minutos (REGUA R16).
/// Cada partida vai para `guardadas`, uma por linha (REGUA R17).
///
/// # Errors
/// O erro de escrita na saída ou nas partidas guardadas.
pub fn duelar_rapido_e_relatar(
    pedido: &PedidoDeDuelo,
    semente: u64,
    agora: fn() -> u64,
    saida: &mut dyn Write,
    guardadas: &mut dyn Write,
) -> io::Result<()> {
    let [(nome_a, _), (nome_b, _)] = &pedido.versoes;
    let cabecalho = format!(
        "Duelo rápido: {nome_a} (A) contra {nome_b} (B), {MILISSEGUNDOS_POR_LANCE} ms por lance, \
         um núcleo por versão, {PARTIDAS_DO_RAPIDO} partidas ao mesmo tempo, até 10 minutos"
    );
    let ritmo = Ritmo {
        agora,
        por_lance: Some(MILISSEGUNDOS_POR_LANCE),
        parar_em: agora() + PARAR_DE_COMECAR_EM,
    };
    let jogo = (semente, PARTIDAS_DO_RAPIDO);
    duelar_no_ritmo(pedido, jogo, ritmo, &cabecalho, saida)?
        .iter()
        .enumerate()
        .try_for_each(|(numero, desfecho)| {
            writeln!(guardadas, "{}", linha_da_partida(0, numero, desfecho))
        })
}

/// Escreve o cabeçalho, joga no ritmo dado, com tantas partidas ao mesmo tempo, relata cada
/// partida, termina com o veredito e devolve as partidas jogadas.
fn duelar_no_ritmo(
    pedido: &PedidoDeDuelo,
    (semente, simultaneas): (u64, usize),
    ritmo: Ritmo,
    cabecalho: &str,
    saida: &mut dyn Write,
) -> io::Result<Vec<Desfecho>> {
    let [(nome_a, versao_a), (nome_b, versao_b)] = pedido.versoes.clone();
    writeln!(saida, "{cabecalho}")?;
    let duelo = Duelo {
        versao_a,
        versao_b,
        pares: pedido.pares,
        semente,
        simultaneas,
        ritmo,
    };
    let mut mostrar = |linha: &str| {
        let _ = writeln!(saida, "{linha}");
    };
    let jogadas = duelo.jogar_e_guardar(&mut mostrar)?;
    let placar = Placar::de(&jogadas);
    writeln!(saida, "{}", relato_do_duelo(&nome_a, &nome_b, placar))?;
    Ok(jogadas)
}

/// Como pedir a conferência das jogadas.
const USO_DA_CONFERENCIA: &str = "uso: peao conferir <versão A> <versão B>";

/// Depois de quanto tempo, em milissegundos, nenhuma partida nova é conferida (REGUA R18).
const PARAR_DE_CONFERIR_EM: u64 = 9 * 60 * 1_000;

/// A conferência que o usuário pediu: os nomes de A e de B.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PedidoDeConferencia {
    /// Os nomes das duas versões do duelo rápido, A e B.
    pub versoes: [String; 2],
}

/// Lê `conferir <versão A> <versão B>` (REGUA R18).
///
/// # Errors
/// Uma mensagem em português quando falta uma versão ou ela não existe.
pub fn pedido_de_conferencia(argumentos: &[String]) -> Result<PedidoDeConferencia, String> {
    let pedido = pedido_com(argumentos, USO_DA_CONFERENCIA, 1)?;
    let [(nome_a, _), (nome_b, _)] = pedido.versoes;
    Ok(PedidoDeConferencia {
        versoes: [nome_a, nome_b],
    })
}

/// Onde o duelo rápido entre as duas versões guarda as partidas (REGUA R17).
#[must_use]
pub fn caminho_das_partidas(raiz: &Path, versoes: &[String; 2]) -> PathBuf {
    let [a, b] = versoes;
    raiz.join("dados")
        .join("duelos")
        .join(format!("rapido-{a}-{b}.txt"))
}

/// Confere as partidas guardadas com os juízes e relata a qualidade de A e de B (REGUA R18).
///
/// # Errors
/// Sem partidas guardadas, a mensagem diz o que rodar antes; e os erros de conversa e de escrita.
pub fn conferir_e_relatar<J: Juiz + Send>(
    pedido: &PedidoDeConferencia,
    guardadas: &str,
    juizes: &mut [J],
    agora: fn() -> u64,
    saida: &mut dyn Write,
) -> io::Result<()> {
    let [a, b] = &pedido.versoes;
    let partidas = partidas_ou_erro(pedido, guardadas)?;
    let cabecalho = format!(
        "Conferência: {a} (A) e {b} (B), {} do duelo rápido, Stockfish na profundidade \
         {PROFUNDIDADE_DO_JUIZ}",
        partidas_por_extenso(partidas.len())
    );
    writeln!(saida, "{cabecalho}")?;
    let hora = Hora {
        agora,
        parar_em: agora() + PARAR_DE_CONFERIR_EM,
    };
    let [de_a, de_b] = conferir(&partidas, juizes, hora)?;
    writeln!(saida, "{}", relato_da_qualidade(a, de_a))?;
    writeln!(saida, "{}", relato_da_qualidade(b, de_b))
}

/// Como pedir a procura dos erros graves.
const USO_DOS_ERROS: &str = "uso: peao erros <versão A> <versão B>";

/// Lê `erros <versão A> <versão B>` (REGUA R19).
///
/// # Errors
/// Uma mensagem em português quando falta uma versão ou ela não existe.
pub fn pedido_de_erros(argumentos: &[String]) -> Result<PedidoDeConferencia, String> {
    let pedido = pedido_com(argumentos, USO_DOS_ERROS, 1)?;
    let [(nome_a, _), (nome_b, _)] = pedido.versoes;
    Ok(PedidoDeConferencia {
        versoes: [nome_a, nome_b],
    })
}

/// As partidas guardadas do duelo rápido, ou o erro que diz o que rodar antes.
fn partidas_ou_erro(pedido: &PedidoDeConferencia, guardadas: &str) -> io::Result<Vec<Desfecho>> {
    let [a, b] = &pedido.versoes;
    let partidas = ler_partidas_guardadas(guardadas);
    (!partidas.is_empty()).then_some(partidas).ok_or_else(|| {
        io::Error::other(format!(
            "nenhuma partida guardada: rode antes `peao rapido {a} {b}`"
        ))
    })
}

/// "1 partida" ou "3 partidas".
fn partidas_por_extenso(quantas: usize) -> String {
    format!("{quantas} partida{}", ["", "s"][usize::from(quantas > 1)])
}

/// Procura os erros graves de A nas partidas guardadas e relata cada um, na saída e no
/// `arquivo`, terminando com o resumo por tipo (REGUA R19).
///
/// # Errors
/// Sem partidas guardadas, a mensagem diz o que rodar antes; e os erros de conversa e de escrita.
pub fn procurar_e_relatar_erros<J: Juiz + Analista + Send>(
    pedido: &PedidoDeConferencia,
    guardadas: &str,
    juizes: &mut [J],
    agora: fn() -> u64,
    saida: &mut dyn Write,
    arquivo: &mut dyn Write,
) -> io::Result<()> {
    let [a, b] = &pedido.versoes;
    let partidas = partidas_ou_erro(pedido, guardadas)?;
    let cabecalho = format!(
        "Erros graves de {a} (A) em {} do duelo rápido contra {b}, Stockfish na profundidade \
         {PROFUNDIDADE_DO_JUIZ}",
        partidas_por_extenso(partidas.len())
    );
    writeln!(saida, "{cabecalho}")?;
    let hora = Hora {
        agora,
        parar_em: agora() + PARAR_DE_CONFERIR_EM,
    };
    let erros = procurar_erros(&partidas, juizes, hora)?;
    let linhas: Vec<String> = erros
        .iter()
        .map(relato_do_erro)
        .chain([resumo_dos_erros(a, partidas.len(), &erros)])
        .collect();
    linhas.iter().try_for_each(|linha| {
        writeln!(saida, "{linha}")?;
        writeln!(arquivo, "{linha}")
    })
}

fn ler_partidas(texto: &str) -> Result<usize, String> {
    texto
        .parse::<usize>()
        .ok()
        .filter(|&partidas| partidas > 0)
        .ok_or_else(|| {
            format!("número de partidas inválido: '{texto}' (use um número maior que 0)")
        })
}

/// O commit atual do projeto (curto), ou `desconhecido` fora de um repositório git.
#[must_use]
pub fn commit_atual(raiz: &Path) -> String {
    Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .current_dir(raiz)
        .output()
        .ok()
        .filter(|saida| saida.status.success())
        .map_or_else(
            || COMMIT_DESCONHECIDO.to_owned(),
            |saida| String::from_utf8_lossy(&saida.stdout).trim().to_owned(),
        )
}

/// Mede a versão contra o adversário, relata na saída e acrescenta a linha no histórico.
///
/// # Errors
/// O erro de comunicação com o adversário ou de gravação do histórico.
pub fn medir_e_registrar(
    pedido: &PedidoDeMedicao,
    ambiente: Ambiente<'_>,
    adversarios: &mut [AdversarioEmParalelo],
    saida: &mut dyn Write,
) -> io::Result<()> {
    let caminho = caminho_do_andamento(ambiente.raiz, &pedido.versao);
    let texto = fs::read_to_string(&caminho).unwrap_or_default();
    let andamento = ler_andamento(&texto, pedido.partidas_por_nivel, ambiente.commit);
    let semente = andamento
        .as_ref()
        .map_or(ambiente.semente, |achado| achado.semente);
    let jogadas = andamento.map_or_else(JaJogadas::new, |achado| achado.jogadas);
    let condicoes = Condicoes {
        partidas_por_nivel: pedido.partidas_por_nivel,
        semente,
    };
    let mut arquivo = abrir_andamento(&caminho, &jogadas, condicoes, ambiente.commit)?;
    let pasta_das_partidas = ambiente.raiz.join("dados/partidas").join(&pedido.versao);
    fs::create_dir_all(&pasta_das_partidas)?;
    let data = data_do_instante(ambiente.segundos);
    let fabrica = |semente| (pedido.fabrica)(semente);
    writeln!(saida, "{}", cabecalho(pedido))?;
    write!(saida, "{}", aviso_de_retomada(jogadas.len()))?;
    let retomada = Retomada {
        jogadas: &jogadas,
        guardar: &mut |nivel, indice, desfecho| {
            let origem = Origem {
                versao: &pedido.versao,
                nivel,
                partida: indice + 1,
                data: &data,
            };
            let destino = pasta_das_partidas.join(nome_do_pgn(nivel, indice));
            fs::write(destino, pgn(origem, desfecho))?;
            writeln!(arquivo, "{}", linha_da_partida(nivel, indice, desfecho))
        },
    };
    // Cada partida aparece assim que termina; uma falha na tela não interrompe a medição.
    let medicao = medir(&fabrica, adversarios, condicoes, retomada, &mut |linha| {
        let _ = writeln!(saida, "{linha}");
    })?;
    let identificacao = Identificacao {
        versao: &pedido.versao,
        data: &data,
        commit: ambiente.commit,
    };
    acrescentar_ao_historico(
        ambiente.raiz,
        &linha_do_historico(identificacao, condicoes, &medicao),
    )?;
    fs::remove_file(&caminho)?;
    write!(saida, "{}", conclusao(&medicao))
}

/// `nivel-03-partida-07.pgn`: em ordem alfabética, as partidas ficam em ordem.
fn nome_do_pgn(nivel: u8, indice: usize) -> String {
    format!("nivel-{nivel:02}-partida-{:02}.pgn", indice + 1)
}

/// Onde fica o andamento da versão (em `dados/`, fora do git).
fn caminho_do_andamento(raiz: &Path, versao: &str) -> PathBuf {
    raiz.join("dados").join(format!("andamento-{versao}.txt"))
}

/// Abre o arquivo para acrescentar partidas. Sem nada para retomar, ele recomeça.
fn abrir_andamento(
    caminho: &Path,
    jogadas: &JaJogadas,
    condicoes: Condicoes,
    commit: &str,
) -> io::Result<fs::File> {
    fs::create_dir_all(caminho.parent().unwrap_or(caminho))?;
    let cabecalho = Cabecalho {
        semente: condicoes.semente,
        partidas_por_nivel: condicoes.partidas_por_nivel,
    };
    let texto = fs::read_to_string(caminho).unwrap_or_default();
    let primeira = format!("{}\n", linha_do_cabecalho(cabecalho, commit));
    let conteudo = [primeira, texto][usize::from(!jogadas.is_empty())].clone();
    fs::write(caminho, conteudo)?;
    OpenOptions::new().append(true).open(caminho)
}

/// Quantas partidas foram aproveitadas, se alguma foi.
fn aviso_de_retomada(jogadas: usize) -> String {
    [
        String::new(),
        format!("Retomando: {jogadas} partidas já jogadas\n"),
    ][usize::from(jogadas > 0)]
    .clone()
}

/// `Medindo a v0 (10 partidas por nível)`.
fn cabecalho(pedido: &PedidoDeMedicao) -> String {
    let partidas = pedido.partidas_por_nivel;
    let palavra = ["partidas", "partida"][usize::from(partidas == 1)];
    format!(
        "Medindo a {} ({partidas} {palavra} por nível)",
        pedido.versao
    )
}

/// O adversário, o nível vencido e onde ficou registrado.
fn conclusao(medicao: &Medicao) -> String {
    let placares: Vec<_> = medicao
        .niveis
        .iter()
        .map(|medido| (medido.nivel, medido.placar))
        .collect();
    let vencido = nivel_vencido(&placares).map_or_else(
        || "nenhum ainda".to_owned(),
        |nivel| nivel.numero().to_string(),
    );
    format!(
        "Adversário: {}\nNível vencido: {vencido}\nRegistrado em {ARQUIVO_DO_HISTORICO}\n",
        medicao.adversario,
    )
}

/// Acrescenta a linha no fim do histórico (o que já está lá nunca muda).
fn acrescentar_ao_historico(raiz: &Path, linha: &str) -> io::Result<()> {
    let caminho = raiz.join(ARQUIVO_DO_HISTORICO);
    fs::create_dir_all(caminho.parent().unwrap_or(raiz))?;
    let mut arquivo = OpenOptions::new().create(true).append(true).open(caminho)?;
    writeln!(arquivo, "{linha}")
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::lance::Lance;
    use crate::regras::posicao::Posicao;
    use crate::regua::arbitro::Adversario;
    use crate::regua::conferencia::Juiz;
    use crate::regua::medicao::AdversarioDaRegua;
    use crate::regua::motor_externo::MotorExterno;
    use crate::regua::nivel::Nivel;
    use std::io::Cursor;

    type Erro = Box<dyn std::error::Error>;

    /// Uma pasta temporária só deste teste (o número do processo evita esbarrar em outra execução).
    fn pasta_de_teste(nome: &str) -> PathBuf {
        std::env::temp_dir().join(format!("peao-teste-comando-{nome}-{}", std::process::id()))
    }

    fn argumentos(textos: &[&str]) -> Vec<String> {
        textos.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn o_adversario_padrao_e_o_stockfish_do_apt() {
        assert_eq!(
            caminho_do_adversario(None),
            PathBuf::from("/usr/games/stockfish")
        );
        assert_eq!(
            caminho_do_adversario(Some("/outro/motor".into())),
            PathBuf::from("/outro/motor")
        );
    }

    // REGUA R12: `peao medir v0` mede com 10 partidas por nível; um número muda isso.
    #[test]
    fn le_a_versao_e_o_numero_de_partidas() -> Result<(), String> {
        let padrao = pedido_de_medicao(&argumentos(&["medir", "v0"]))?;
        let com_numero = pedido_de_medicao(&argumentos(&["medir", "v0", "4"]))?;

        assert_eq!(padrao.versao, "v0");
        assert_eq!(padrao.partidas_por_nivel, 10);
        assert_eq!(com_numero.partidas_por_nivel, 4);
        Ok(())
    }

    #[test]
    fn explica_o_que_esta_errado_no_pedido() {
        let erro = |textos: &[&str]| pedido_de_medicao(&argumentos(textos)).err();

        assert_eq!(
            erro(&["medir"]),
            Some("uso: peao medir <versão> [partidas por nível]".to_owned())
        );
        assert_eq!(
            erro(&["medir", "v99"]),
            Some(
                "versão desconhecida: 'v99' (conhecidas: v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v40, v41, v42, v43, v44)"
                    .to_owned()
            )
        );
        assert_eq!(
            erro(&["medir", "v0", "zero"]),
            Some("número de partidas inválido: 'zero' (use um número maior que 0)".to_owned())
        );
        assert_eq!(
            erro(&["medir", "v0", "0"]),
            Some("número de partidas inválido: '0' (use um número maior que 0)".to_owned())
        );
    }

    // v14 R5: só jogam ao mesmo tempo as partidas que cabem nas 8 linhas do notebook, até 3.
    #[test]
    fn as_partidas_simultaneas_cabem_no_notebook() {
        let simultaneas =
            |versao| fabrica_ou_erro(versao).map(|fabrica| partidas_simultaneas(&[fabrica]));

        assert_eq!(simultaneas("v13"), Ok(3));
        assert_eq!(simultaneas("v14"), Ok(2));
        assert_eq!(simultaneas("v15"), Ok(2));
        assert_eq!(simultaneas("v16"), Ok(2));
        assert_eq!(simultaneas("v17"), Ok(2));
        assert_eq!(simultaneas("v18"), Ok(2));
        assert_eq!(simultaneas("v19"), Ok(2));
        assert_eq!(partidas_simultaneas(&[]), 3);
    }

    // REGUA R15: o duelo lê as duas versões e o número de pares.
    #[test]
    fn le_o_pedido_de_duelo() -> Result<(), String> {
        let padrao = pedido_de_duelo(&argumentos(&["duelo", "v1", "v0"]))?;
        let com_numero = pedido_de_duelo(&argumentos(&["duelo", "v1", "v0", "3"]))?;

        assert_eq!(padrao.versoes[0].0, "v1");
        assert_eq!(padrao.versoes[1].0, "v0");
        assert_eq!(padrao.pares, PARES_DO_DUELO);
        assert_eq!(com_numero.pares, 3);
        assert_eq!(
            pedido_de_duelo(&argumentos(&["duelo", "v1"])).err(),
            Some("uso: peao duelo <versão A> <versão B> [pares de partidas]".to_owned())
        );
        assert!(pedido_de_duelo(&argumentos(&["duelo", "v1", "v99"])).is_err());
        Ok(())
    }

    // REGUA R15: o duelo relata as partidas e termina com o veredito.
    #[test]
    fn duela_e_relata() -> Result<(), Erro> {
        let pedido = pedido_de_duelo(&argumentos(&["duelo", "v0", "v0", "1"]))?;
        let mut saida = Vec::new();

        duelar_e_relatar(&pedido, 9, &mut saida)?;

        let relato = String::from_utf8(saida)?;
        assert!(relato.starts_with("Duelo: v0 (A) contra v0 (B), 2 partidas\n"));
        assert!(relato.contains("Partida 2 de 2 · A de pretas: "));
        assert!(relato.contains("\nv0 contra v0: "));
        Ok(())
    }

    // REGUA R16: o duelo rápido lê as duas versões; sem número, o relógio é quem para.
    #[test]
    fn le_o_pedido_de_duelo_rapido() -> Result<(), String> {
        let pedido = pedido_de_duelo_rapido(&argumentos(&["rapido", "v15", "v14"]))?;

        assert_eq!(pedido.versoes[0].0, "v15");
        assert_eq!(pedido.versoes[1].0, "v14");
        assert_eq!(pedido.pares, PARES_DO_RAPIDO);
        assert_eq!(
            pedido_de_duelo_rapido(&argumentos(&["rapido", "v15"])).err(),
            Some("uso: peao rapido <versão A> <versão B> [pares de partidas]".to_owned())
        );
        Ok(())
    }

    // REGUA R20: no duelo rápido, cada versão joga com um núcleo só, mesmo as de vários.
    #[test]
    fn o_duelo_rapido_usa_cada_versao_com_um_nucleo() -> Result<(), String> {
        let pedido = pedido_de_duelo_rapido(&argumentos(&["rapido", "v23", "v15"]))?;

        let nucleos = pedido.versoes.map(|(_, criar)| criar(0).nucleos());

        assert_eq!(nucleos, [1, 1]);
        Ok(())
    }

    /// Um relógio que anda um minuto cada vez que é consultado.
    static RELOGIO_DE_MINUTOS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

    fn um_minuto_por_consulta() -> u64 {
        RELOGIO_DE_MINUTOS.fetch_add(60_000, std::sync::atomic::Ordering::Relaxed)
    }

    // REGUA R16 e R17: o duelo rápido diz o ritmo, para na hora, termina com o veredito e
    // guarda cada partida.
    #[test]
    fn duela_rapido_e_relata() -> Result<(), Erro> {
        let pedido = pedido_de_duelo_rapido(&argumentos(&["rapido", "v0", "v0"]))?;
        let mut saida = Vec::new();
        let mut guardadas = Vec::new();

        let relogio = um_minuto_por_consulta;
        duelar_rapido_e_relatar(&pedido, 9, relogio, &mut saida, &mut guardadas)?;

        let relato = String::from_utf8(saida)?;
        let partidas = ler_partidas_guardadas(&String::from_utf8(guardadas)?);
        assert_eq!(partidas.len(), relato.matches("Partida ").count());
        assert_ne!(partidas.len(), 0);
        assert!(relato.starts_with(
            "Duelo rápido: v0 (A) contra v0 (B), 100 ms por lance, um núcleo por versão, 8 \
                 partidas ao mesmo tempo, até 10 minutos\n"
        ));
        assert!(relato.contains("\nv0 contra v0: "));
        assert!(relato.lines().count() < 20);
        Ok(())
    }

    // REGUA R18: a conferência lê as duas versões e acha o arquivo do duelo rápido entre elas.
    #[test]
    fn le_o_pedido_de_conferencia() -> Result<(), String> {
        let pedido = pedido_de_conferencia(&argumentos(&["conferir", "v15", "v14"]))?;

        assert_eq!(pedido.versoes, ["v15".to_owned(), "v14".to_owned()]);
        assert_eq!(
            caminho_das_partidas(Path::new("/projeto"), &pedido.versoes),
            Path::new("/projeto/dados/duelos/rapido-v15-v14.txt")
        );
        assert_eq!(
            pedido_de_conferencia(&argumentos(&["conferir", "v15"])).err(),
            Some("uso: peao conferir <versão A> <versão B>".to_owned())
        );
        assert!(pedido_de_conferencia(&argumentos(&["conferir", "v15", "v99"])).is_err());
        Ok(())
    }

    /// Um juiz que vê toda posição com +50 para quem tem a vez: todo lance perde 100.
    struct JuizSempreCinquenta;

    impl Juiz for JuizSempreCinquenta {
        fn nota(&mut self, _lances: &[Lance]) -> io::Result<i32> {
            Ok(50)
        }
    }

    // REGUA R18: confere as partidas guardadas e relata a qualidade de cada versão.
    #[test]
    fn confere_e_relata() -> Result<(), Erro> {
        let pedido = pedido_de_conferencia(&argumentos(&["conferir", "v15", "v14"]))?;
        let partida = Desfecho {
            resultado: crate::regua::arbitro::Resultado::Empate,
            motivo: crate::regua::arbitro::Motivo::RepeticaoTripla,
            cor_da_ia: crate::regras::cor::Cor::Brancas,
            lances: vec![Lance::de_texto("e2e4")?; 6],
        };
        let guardadas = format!("{}\n", linha_da_partida(0, 0, &partida));
        let mut saida = Vec::new();

        let juizes = &mut [JuizSempreCinquenta];
        conferir_e_relatar(&pedido, &guardadas, juizes, || 0, &mut saida)?;

        assert_eq!(
            String::from_utf8(saida)?,
            "Conferência: v15 (A) e v14 (B), 1 partida do duelo rápido, Stockfish na profundidade 10\n\
             v15: 100,0 centipeões perdidos por lance · 1,0 erro e 0,0 erro grave por partida (1 lances)\n\
             v14: 100,0 centipeões perdidos por lance · 1,0 erro e 0,0 erro grave por partida (1 lances)\n"
        );
        Ok(())
    }

    // REGUA R18: sem partidas guardadas, diz o que rodar antes.
    #[test]
    fn sem_partidas_pede_o_duelo_rapido_antes() -> Result<(), String> {
        let pedido = pedido_de_conferencia(&argumentos(&["conferir", "v15", "v14"]))?;

        let erro = conferir_e_relatar(
            &pedido,
            "",
            &mut [JuizSempreCinquenta],
            || 0,
            &mut Vec::new(),
        );

        assert_eq!(
            erro.map_err(|erro| erro.to_string()),
            Err("nenhuma partida guardada: rode antes `peao rapido v15 v14`".to_owned())
        );
        Ok(())
    }

    // REGUA R19: a procura dos erros lê as duas versões.
    #[test]
    fn le_o_pedido_de_erros() -> Result<(), String> {
        let pedido = pedido_de_erros(&argumentos(&["erros", "v18", "v16"]))?;

        assert_eq!(pedido.versoes, ["v18".to_owned(), "v16".to_owned()]);
        assert_eq!(
            pedido_de_erros(&argumentos(&["erros", "v18"])).err(),
            Some("uso: peao erros <versão A> <versão B>".to_owned())
        );
        Ok(())
    }

    /// Um juiz que vê toda posição com +200 para quem tem a vez (todo lance perde 400) e não
    /// aponta lance nenhum.
    struct JuizSempreDuzentos;

    impl Juiz for JuizSempreDuzentos {
        fn nota(&mut self, _lances: &[Lance]) -> io::Result<i32> {
            Ok(200)
        }
    }

    impl Analista for JuizSempreDuzentos {
        fn melhor_lance(&mut self, _lances: &[Lance]) -> io::Result<Option<Lance>> {
            Ok(None)
        }
    }

    // REGUA R19: cada erro grave de A sai no relato e no arquivo, e o resumo fecha os dois.
    #[test]
    fn procura_e_relata_os_erros() -> Result<(), Erro> {
        let pedido = pedido_de_erros(&argumentos(&["erros", "v18", "v16"]))?;
        let partida = Desfecho {
            resultado: crate::regua::arbitro::Resultado::Empate,
            motivo: crate::regua::arbitro::Motivo::RepeticaoTripla,
            cor_da_ia: crate::regras::cor::Cor::Brancas,
            lances: ["e2e4", "e7e5", "g1f3", "b8c6", "f1c4", "g8f6", "e1g1"]
                .iter()
                .map(|texto| Lance::de_texto(texto))
                .collect::<Result<_, _>>()?,
        };
        let guardadas = format!("{}\n", linha_da_partida(0, 0, &partida));
        let (mut saida, mut arquivo) = (Vec::new(), Vec::new());

        let juizes = &mut [JuizSempreDuzentos];
        procurar_e_relatar_erros(&pedido, &guardadas, juizes, || 0, &mut saida, &mut arquivo)?;

        let relato = String::from_utf8(saida)?;
        assert!(relato.starts_with(
            "Erros graves de v18 (A) em 1 partida do duelo rápido contra v16, Stockfish na \
             profundidade 10\n"
        ));
        assert!(relato.contains("Partida 1, lance 3 das brancas: jogou Bc4, o melhor era nenhum"));
        assert!(relato.ends_with(
            "Erros graves de v18: 2 em 1 partidas · trocou mal 0 · deixou peça 0 · levou xeque 0 \
             · outro 2\n"
        ));
        let sem_o_cabecalho = relato.split_once('\n').map(|(_, resto)| resto);
        assert_eq!(Some(String::from_utf8(arquivo)?.as_str()), sem_o_cabecalho);
        Ok(())
    }

    #[test]
    fn fora_de_um_repositorio_o_commit_e_desconhecido() {
        let pasta = std::env::temp_dir();

        assert_eq!(commit_atual(&pasta.join("nao-existe-peao")), "desconhecido");
    }

    #[test]
    fn dentro_do_projeto_o_commit_e_o_atual() {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");

        let commit = commit_atual(&raiz);

        assert!(commit.len() >= 7);
        assert!(commit.chars().all(|letra| letra.is_ascii_hexdigit()));
    }

    /// Um adversário que sempre manda um lance ilegal: a IA vence toda partida.
    struct SempreIlegal;

    impl Adversario for SempreIlegal {
        fn responder(&mut self, _posicao: &Posicao, _lances: &[Lance]) -> io::Result<String> {
            Ok("a1a1".to_owned())
        }
    }

    impl AdversarioDaRegua for SempreIlegal {
        fn preparar(&mut self, _nivel: Nivel) -> io::Result<String> {
            Ok("Ilegal 1.0".to_owned())
        }

        fn nova_partida(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn ilegal() -> [AdversarioEmParalelo; 1] {
        [Box::new(SempreIlegal)]
    }

    /// Uma medição interrompida depois de duas partidas.
    const ANDAMENTO: &str = "andamento 77 1 abc1234\n1 0 0 7 0 e2e4 fim\n2 0 0 7 0 e2e4 fim\n";

    // REGUA R7: sem nenhuma vitória, ainda não há nível vencido.
    #[test]
    fn sem_vitoria_nao_ha_nivel_vencido() {
        let medicao = Medicao {
            adversario: "Stockfish".to_owned(),
            niveis: Vec::new(),
        };

        assert!(conclusao(&medicao).contains("Nível vencido: nenhum ainda\n"));
    }

    // REGUA R13: retoma com a semente guardada e, no fim, apaga o andamento.
    #[test]
    fn retoma_com_a_semente_guardada_e_apaga_o_andamento() -> Result<(), Erro> {
        let raiz = pasta_de_teste("retomar");
        let _ = std::fs::remove_dir_all(&raiz);
        std::fs::create_dir_all(raiz.join("dados"))?;
        let arquivo = raiz.join("dados/andamento-v0.txt");
        std::fs::write(&arquivo, ANDAMENTO)?;
        let pedido = pedido_de_medicao(&argumentos(&["medir", "v0", "1"]))?;
        let ambiente = Ambiente {
            raiz: &raiz,
            semente: 5,
            segundos: 0,
            commit: "abc1234",
        };
        let mut saida = Vec::new();

        medir_e_registrar(&pedido, ambiente, &mut ilegal(), &mut saida)?;

        let relato = String::from_utf8(saida)?;
        let historico = std::fs::read_to_string(raiz.join("relatorios/historico.jsonl"))?;
        assert!(relato.contains("Retomando: 2 partidas já jogadas\n"));
        assert!(!relato.contains("Nível 1 · partida 1"));
        assert!(relato.contains("Nível 3 · partida 1"));
        assert!(historico.contains("\"semente\":77"));
        assert!(!arquivo.exists());
        // REGUA R10: cada partida jogada fica salva em PGN.
        let partida = raiz.join("dados/partidas/v0/nivel-03-partida-01.pgn");
        assert!(std::fs::read_to_string(partida)?.contains("[Result \"1-0\"]"));
        assert!(
            !raiz
                .join("dados/partidas/v0/nivel-01-partida-01.pgn")
                .exists()
        );
        Ok(())
    }

    // REGUA R9 e R12: relata, diz o nível vencido e acrescenta uma linha ao histórico.
    #[test]
    fn mede_relata_e_acrescenta_ao_historico() -> Result<(), Erro> {
        let raiz = pasta_de_teste("medir");
        let _ = std::fs::remove_dir_all(&raiz);
        let pedido = pedido_de_medicao(&argumentos(&["medir", "v0", "1"]))?;
        let ambiente = Ambiente {
            raiz: &raiz,
            semente: 5,
            segundos: 0,
            commit: "abc1234",
        };
        let mut saida = Vec::new();

        medir_e_registrar(&pedido, ambiente, &mut ilegal(), &mut saida)?;
        medir_e_registrar(&pedido, ambiente, &mut ilegal(), &mut saida)?;

        let relato = String::from_utf8(saida)?;
        let historico = std::fs::read_to_string(raiz.join("relatorios/historico.jsonl"))?;
        assert!(relato.starts_with("Medindo a v0 (1 partida por nível)\nNível 1 · partida 1"));
        assert!(relato.contains("\nAdversário: Ilegal 1.0\n"));
        assert!(relato.contains("Nível 20: 1 vitória, 0 empates, 0 derrotas"));
        assert!(relato.contains("Nível vencido: 20\n"));
        assert_eq!(historico.lines().count(), 2);
        assert!(historico.starts_with("{\"versao\":\"v0\",\"data\":\"1970-01-01\""));
        Ok(())
    }

    #[test]
    fn sem_adversario_nada_vai_para_o_historico() -> Result<(), Erro> {
        let raiz = pasta_de_teste("sem-adversario");
        let _ = std::fs::remove_dir_all(&raiz);
        let pedido = pedido_de_medicao(&argumentos(&["medir", "v0"]))?;
        let ambiente = Ambiente {
            raiz: &raiz,
            semente: 5,
            segundos: 0,
            commit: "abc1234",
        };

        // Um motor que fecha a conversa logo na apresentação.
        let mut fechado: [AdversarioEmParalelo; 1] = [Box::new(MotorExterno::novo(
            Cursor::new(Vec::new()),
            Vec::new(),
        ))];

        let resultado = medir_e_registrar(&pedido, ambiente, &mut fechado, &mut Vec::new());

        assert!(resultado.is_err());
        assert!(!raiz.join("relatorios/historico.jsonl").exists());
        Ok(())
    }

    #[test]
    fn avisa_quando_nao_consegue_gravar_o_historico() -> Result<(), Erro> {
        let raiz = pasta_de_teste("sem-gravar");
        let _ = std::fs::remove_dir_all(&raiz);
        std::fs::create_dir_all(&raiz)?;
        // Um arquivo no lugar da pasta `relatorios` impede a gravação.
        std::fs::write(raiz.join("relatorios"), "")?;
        let pedido = pedido_de_medicao(&argumentos(&["medir", "v0", "1"]))?;
        let ambiente = Ambiente {
            raiz: &raiz,
            semente: 5,
            segundos: 0,
            commit: "abc1234",
        };

        let resultado = medir_e_registrar(&pedido, ambiente, &mut ilegal(), &mut Vec::new());

        assert!(resultado.is_err());
        Ok(())
    }
}
