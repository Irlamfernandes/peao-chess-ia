//! O comando `peao medir vN [partidas]`: lê o pedido, mede e registra no histórico (REGUA R12).

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use std::fs::{self, OpenOptions};
use std::process::Command;

use crate::regua::andamento::{
    Cabecalho, JaJogadas, ler_andamento, linha_da_partida, linha_do_cabecalho,
};
use crate::regua::historico::{
    ARQUIVO_DO_HISTORICO, Identificacao, data_do_instante, linha_do_historico,
};
use crate::regua::medicao::{AdversarioEmParalelo, Condicoes, Medicao, Retomada, medir};
use crate::regua::placar::{PARTIDAS_POR_NIVEL, nivel_vencido};
use crate::versoes::{Fabrica, fabrica_da_versao, versoes_conhecidas};

/// Como usar o comando.
const USO: &str = "uso: peao medir <versão> [partidas por nível]";

/// Quantas partidas jogam ao mesmo tempo: uma por núcleo, deixando um livre (REGUA R14).
pub const PARTIDAS_SIMULTANEAS: usize = 3;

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
    let fabrica = fabrica_da_versao(versao).ok_or_else(|| {
        format!(
            "versão desconhecida: '{versao}' (conhecidas: {})",
            versoes_conhecidas()
        )
    })?;
    let partidas_por_nivel = argumentos
        .get(2)
        .map_or(Ok(PARTIDAS_POR_NIVEL), |texto| ler_partidas(texto))?;
    Ok(PedidoDeMedicao {
        versao: versao.clone(),
        fabrica,
        partidas_por_nivel,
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
    let fabrica = |semente| (pedido.fabrica)(semente);
    writeln!(saida, "{}", cabecalho(pedido))?;
    write!(saida, "{}", aviso_de_retomada(jogadas.len()))?;
    let retomada = Retomada {
        jogadas: &jogadas,
        guardar: &mut |nivel, indice, desfecho| {
            writeln!(arquivo, "{}", linha_da_partida(nivel, indice, desfecho))
        },
    };
    // Cada partida aparece assim que termina; uma falha na tela não interrompe a medição.
    let medicao = medir(&fabrica, adversarios, condicoes, retomada, &mut |linha| {
        let _ = writeln!(saida, "{linha}");
    })?;
    let data = data_do_instante(ambiente.segundos);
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
                "versão desconhecida: 'v99' (conhecidas: v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10)"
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
