//! Os comandos do aprendizado: `peao autojogo vN` e `peao ajustar vN` (v16 R4 e R5), e
//! `peao treinar` (v26 R5).

use std::io::{self, Write};

use crate::aprendizado::ajuste::{Ajuste, Limites, ajustar, em_centipeoes, separar};
use crate::aprendizado::autojogo::{Amostra, amostras_da_partida, ler_amostras, linha_da_amostra};
use crate::aprendizado::treino_da_rede::{self, Treino, melhor_escala, rede_nova, treinar};
use crate::conhecimento::aprendidos::nota_da_v25;
use crate::conhecimento::pesos::{NOMES, Pesos, QUANTAS};
use crate::regua::comando::{PARAR_DE_COMECAR_EM, PARES_DO_RAPIDO, fabrica_ou_erro};
use crate::regua::duelo::{Duelo, Ritmo};
use crate::versoes::{Fabrica, fabrica_do_autojogo, pesos_da_versao};

/// Como pedir o autojogo.
const USO_DO_AUTOJOGO: &str = "uso: peao autojogo <versão>";

/// Como pedir o ajuste.
const USO_DO_AJUSTE: &str = "uso: peao ajustar <versão>";

/// Quantos milissegundos cada lance do autojogo pode levar (v16 R4).
const MILISSEGUNDOS_POR_LANCE: u64 = 25;

/// Quantas partidas de autojogo ao mesmo tempo: uma por núcleo (v16 R4).
const PARTIDAS_DO_AUTOJOGO: usize = 4;

/// Quanto tempo o ajuste pode levar: 3 minutos (v16 R5).
const TEMPO_DO_AJUSTE: u64 = 3 * 60 * 1_000;

/// No máximo tantas rodadas de ajuste, e quantas sem melhorar na validação antes de parar.
const RODADAS_DO_AJUSTE: usize = 100_000;
const PACIENCIA: usize = 200;

/// Quanto tempo o treino da rede pode levar: 8 minutos, para caber no ciclo de 10 (v26 R5).
const TEMPO_DO_TREINO: u64 = 8 * 60 * 1_000;

/// No máximo tantas rodadas de treino, e quantas sem melhorar na validação antes de parar.
const RODADAS_DO_TREINO: usize = 1_000;
const PACIENCIA_DO_TREINO: usize = 5;

/// A semente que sorteia a rede de partida e a ordem dos exemplos.
const SEMENTE_DO_TREINO: u64 = 26;

/// Quantos pesos que mais mudaram o relato mostra.
const PESOS_NO_RELATO: usize = 10;

/// Lê `autojogo <versão>` (v16 R4).
///
/// # Errors
/// Uma mensagem em português quando falta a versão ou ela não existe.
pub fn pedido_de_autojogo(argumentos: &[String]) -> Result<(String, Fabrica), String> {
    let nome = argumentos
        .get(1)
        .ok_or_else(|| USO_DO_AUTOJOGO.to_owned())?;
    fabrica_ou_erro(nome)?;
    let fabrica = fabrica_do_autojogo(nome)
        .ok_or_else(|| format!("a versão {nome} não aprende por autojogo (só a v16 em diante)"))?;
    Ok((nome.clone(), fabrica))
}

/// A versão joga contra ela mesma até a hora, e as posições calmas vão para `guardadas`
/// (v16 R4).
///
/// # Errors
/// O erro de escrita na saída ou nas posições guardadas.
pub fn autojogar_e_guardar(
    (nome, versao): &(String, Fabrica),
    semente: u64,
    agora: fn() -> u64,
    saida: &mut dyn Write,
    guardadas: &mut dyn Write,
) -> io::Result<()> {
    let cabecalho = format!(
        "Autojogo: {nome} contra ela mesma, {MILISSEGUNDOS_POR_LANCE} ms por lance, \
         {PARTIDAS_DO_AUTOJOGO} partidas de um núcleo ao mesmo tempo, até 10 minutos"
    );
    writeln!(saida, "{cabecalho}")?;
    let duelo = Duelo {
        versao_a: *versao,
        versao_b: *versao,
        pares: PARES_DO_RAPIDO,
        semente,
        simultaneas: PARTIDAS_DO_AUTOJOGO,
        ritmo: Ritmo {
            agora,
            por_lance: Some(MILISSEGUNDOS_POR_LANCE),
            parar_em: agora() + PARAR_DE_COMECAR_EM,
        },
    };
    let partidas = duelo.jogar_e_guardar(&mut |_| ())?;
    let amostras: Vec<Amostra> = partidas
        .iter()
        .enumerate()
        .flat_map(|(numero, desfecho)| amostras_da_partida(numero, desfecho))
        .collect();
    amostras
        .iter()
        .try_for_each(|amostra| writeln!(guardadas, "{}", linha_da_amostra(amostra)))?;
    writeln!(
        saida,
        "{} partidas, {} posições calmas guardadas",
        partidas.len(),
        amostras.len()
    )
}

/// Lê `ajustar <versão>`: a versão precisa ter pesos ajustáveis (v16 R5).
///
/// # Errors
/// Uma mensagem em português quando falta a versão, ela não existe ou não tem pesos.
pub fn pedido_de_ajuste(argumentos: &[String]) -> Result<(String, Pesos), String> {
    let nome = argumentos.get(1).ok_or_else(|| USO_DO_AJUSTE.to_owned())?;
    fabrica_ou_erro(nome)?;
    let pesos = pesos_da_versao(nome)
        .ok_or_else(|| format!("a versão {nome} não tem pesos ajustáveis (só a v16 em diante)"))?;
    Ok((nome.clone(), pesos))
}

/// Ajusta os pesos com as posições de autojogo, relata o que mudou e escreve os pesos novos em
/// `resultado`, um por linha, com o nome (v16 R5).
///
/// # Errors
/// Sem posições, a mensagem diz o que rodar antes; e os erros de escrita.
pub fn ajustar_e_relatar(
    (nome, pesos): &(String, Pesos),
    textos: &[String],
    agora: fn() -> u64,
    saida: &mut dyn Write,
    resultado: &mut dyn Write,
) -> io::Result<()> {
    let amostras: Vec<Amostra> = textos
        .iter()
        .flat_map(|texto| ler_amostras(texto))
        .collect();
    (!amostras.is_empty()).then_some(()).ok_or_else(|| {
        io::Error::other(format!(
            "nenhuma posição de autojogo: rode antes `peao autojogo {nome}`"
        ))
    })?;
    let [para_ajustar, para_validar] = separar(&amostras);
    let limites = Limites {
        agora,
        parar_em: agora() + TEMPO_DO_AJUSTE,
        rodadas: RODADAS_DO_AJUSTE,
        paciencia: PACIENCIA,
    };
    let ajuste = ajustar(pesos, &para_ajustar, &para_validar, limites);
    let cabecalho = format!(
        "Ajuste dos pesos da {nome}: {} posições ({} no ajuste, {} na validação), K = {}",
        amostras.len(),
        para_ajustar.len(),
        para_validar.len(),
        decimal(ajuste.escala, 2)
    );
    writeln!(saida, "{cabecalho}")?;
    writeln!(saida, "{}", relato_dos_erros(&ajuste))?;
    writeln!(saida, "Os pesos que mais mudaram (centipeões):")?;
    mais_mudaram(&em_centipeoes(pesos), &ajuste.pesos)
        .iter()
        .try_for_each(|linha| writeln!(saida, "  {linha}"))?;
    let novos = crate::aprendizado::ajuste::em_escala(&ajuste.pesos);
    novos
        .iter()
        .zip(NOMES)
        .try_for_each(|(peso, nome)| writeln!(resultado, "{peso} {nome}"))
}

/// Quantas posições o treino usa, as mais novas (v39 R1): cabem nos 4 GB (decisão 0019).
pub const POSICOES_DO_TREINO: usize = 5_000_000;

/// Os nomes dos arquivos de autojogo do mais antigo ao mais novo: pela versão no nome, depois
/// pelo nome (v39 R1).
#[must_use]
pub fn em_ordem_de_versao(mut nomes: Vec<String>) -> Vec<String> {
    nomes.sort_by_key(|nome| (numero_da_versao(nome), nome.clone()));
    nomes
}

/// O número da versão no começo do nome (`v38-nuvem-1.txt` → 38); sem número, 0.
fn numero_da_versao(nome: &str) -> u32 {
    nome.strip_prefix('v')
        .and_then(|resto| {
            let digitos: String = resto.chars().take_while(char::is_ascii_digit).collect();
            digitos.parse().ok()
        })
        .unwrap_or_default()
}

/// Os textos dos arquivos mais novos que bastam para `limite` posições, do mais antigo ao mais
/// novo; os mais antigos, que não cabem, nem são lidos (v39 R1).
///
/// # Errors
/// Os erros de leitura.
pub fn textos_que_bastam(
    nomes: &[String],
    ler: impl Fn(&str) -> io::Result<String>,
    limite: usize,
) -> io::Result<Vec<String>> {
    let lidos = nomes
        .iter()
        .rev()
        .scan(0, |linhas, nome| {
            (*linhas < limite).then(|| {
                let texto = ler(nome);
                *linhas += texto.as_ref().map_or(0, |texto| texto.lines().count());
                texto
            })
        })
        .collect::<io::Result<Vec<String>>>()?;
    Ok(lidos.into_iter().rev().collect())
}

/// As `limite` amostras mais novas dos textos, que vêm do mais antigo ao mais novo (v39 R1).
#[must_use]
pub fn amostras_mais_novas(textos: &[String], limite: usize) -> Vec<Amostra> {
    let mut novas: Vec<Amostra> = textos
        .iter()
        .rev()
        .flat_map(|texto| ler_amostras(texto).into_iter().rev())
        .take(limite)
        .collect();
    novas.reverse();
    novas
}

/// Treina a rede sobre a nota da v25 com as posições de autojogo, relata os erros e escreve a
/// rede em `resultado`, em bytes (v26 R5).
///
/// # Errors
/// Sem posições, a mensagem diz o que rodar antes; e os erros de escrita.
pub fn treinar_e_relatar(
    textos: &[String],
    agora: fn() -> u64,
    saida: &mut dyn Write,
    resultado: &mut dyn Write,
) -> io::Result<()> {
    let amostras = amostras_mais_novas(textos, POSICOES_DO_TREINO);
    (!amostras.is_empty()).then_some(()).ok_or_else(|| {
        io::Error::other("nenhuma posição de autojogo: rode antes `peao autojogo v25`")
    })?;
    let [para_treinar, para_validar] = treino_da_rede::separar(&amostras, nota_da_v25);
    let escala = melhor_escala(&para_treinar);
    let limites = Limites {
        agora,
        parar_em: agora() + TEMPO_DO_TREINO,
        rodadas: RODADAS_DO_TREINO,
        paciencia: PACIENCIA_DO_TREINO,
    };
    let treino = treinar(
        &rede_nova(SEMENTE_DO_TREINO),
        (&para_treinar, &para_validar),
        escala,
        limites,
        SEMENTE_DO_TREINO,
    );
    let cabecalho = format!(
        "Treino da rede sobre a nota da v25: {} posições, {} com os espelhos \
         ({} no treino, {} na validação), K = {}",
        amostras.len(),
        para_treinar.len() + para_validar.len(),
        para_treinar.len(),
        para_validar.len(),
        decimal(f64::from(escala), 2)
    );
    writeln!(saida, "{cabecalho}")?;
    writeln!(saida, "{}", relato_do_treino(&treino))?;
    resultado.write_all(&treino.rede.em_bytes())
}

/// `Erro no treino: 0,1118 → 0,1091 · na validação: 0,1094 → 0,1085 (9 rodadas)`.
fn relato_do_treino(treino: &Treino) -> String {
    format!(
        "Erro no treino: {} → {} · na validação: {} → {} ({} rodadas)",
        decimal(treino.antes[0], 4),
        decimal(treino.depois[0], 4),
        decimal(treino.antes[1], 4),
        decimal(treino.depois[1], 4),
        treino.rodadas
    )
}

/// O número com tantas casas decimais e vírgula.
fn decimal(numero: f64, casas: usize) -> String {
    format!("{numero:.casas$}").replace('.', ",")
}

/// `Erro no ajuste: 0,1234 → 0,1200 · na validação: 0,1250 → 0,1230 (812 rodadas)`.
fn relato_dos_erros(ajuste: &Ajuste) -> String {
    format!(
        "Erro no ajuste: {} → {} · na validação: {} → {} ({} rodadas)",
        decimal(ajuste.antes[0], 4),
        decimal(ajuste.depois[0], 4),
        decimal(ajuste.antes[1], 4),
        decimal(ajuste.depois[1], 4),
        ajuste.rodadas
    )
}

/// `cavalo: 300,0 → 341,5`, dos que mais mudaram para os que menos mudaram.
fn mais_mudaram(antes: &[f64; QUANTAS], depois: &[f64; QUANTAS]) -> Vec<String> {
    let mut mudancas: Vec<(f64, usize)> = (0..QUANTAS)
        .map(|indice| ((depois[indice] - antes[indice]).abs(), indice))
        .collect();
    mudancas.sort_by(|uma, outra| outra.0.total_cmp(&uma.0));
    mudancas
        .iter()
        .take(PESOS_NO_RELATO)
        .map(|&(_, indice)| {
            format!(
                "{}: {} → {}",
                NOMES[indice],
                decimal(antes[indice], 1),
                decimal(depois[indice], 1)
            )
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::pesos::PESOS_DOS_LIVROS;

    type Erro = Box<dyn std::error::Error>;

    fn argumentos(textos: &[&str]) -> Vec<String> {
        textos.iter().map(|&texto| texto.to_owned()).collect()
    }

    // v16 R4: o autojogo lê a versão.
    #[test]
    fn le_o_pedido_de_autojogo() {
        let pedido = pedido_de_autojogo(&argumentos(&["autojogo", "v16"]));

        assert_eq!(pedido.map(|(nome, _)| nome), Ok("v16".to_owned()));
        assert_eq!(
            pedido_de_autojogo(&argumentos(&["autojogo"])).err(),
            Some(USO_DO_AUTOJOGO.to_owned())
        );
        assert!(pedido_de_autojogo(&argumentos(&["autojogo", "v99"])).is_err());
        assert_eq!(
            pedido_de_autojogo(&argumentos(&["autojogo", "v15"])).err(),
            Some("a versão v15 não aprende por autojogo (só a v16 em diante)".to_owned())
        );
    }

    /// Um relógio que anda um minuto cada vez que é consultado.
    static RELOGIO_DE_MINUTOS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

    fn um_minuto_por_consulta() -> u64 {
        RELOGIO_DE_MINUTOS.fetch_add(60_000, std::sync::atomic::Ordering::Relaxed)
    }

    // v16 R4: o autojogo joga até a hora e guarda as posições calmas, que voltam iguais.
    #[test]
    fn autojoga_e_guarda_as_posicoes() -> Result<(), Erro> {
        let pedido = pedido_de_autojogo(&argumentos(&["autojogo", "v16"]))?;
        let (mut saida, mut guardadas) = (Vec::new(), Vec::new());

        let relogio = um_minuto_por_consulta;
        autojogar_e_guardar(&pedido, 3, relogio, &mut saida, &mut guardadas)?;

        let relato = String::from_utf8(saida)?;
        let amostras = ler_amostras(&String::from_utf8(guardadas)?);
        assert!(relato.starts_with(
            "Autojogo: v16 contra ela mesma, 25 ms por lance, 4 partidas de um núcleo"
        ));
        assert!(relato.contains(&format!("{} posições calmas guardadas", amostras.len())));
        assert_ne!(amostras.len(), 0);
        Ok(())
    }

    // v16 R5: só as versões com pesos podem ser ajustadas.
    #[test]
    fn le_o_pedido_de_ajuste() {
        let pedido = pedido_de_ajuste(&argumentos(&["ajustar", "v16"]));

        assert_eq!(pedido, Ok(("v16".to_owned(), PESOS_DOS_LIVROS)));
        assert_eq!(
            pedido_de_ajuste(&argumentos(&["ajustar"])).err(),
            Some(USO_DO_AJUSTE.to_owned())
        );
        assert_eq!(
            pedido_de_ajuste(&argumentos(&["ajustar", "v15"])).err(),
            Some("a versão v15 não tem pesos ajustáveis (só a v16 em diante)".to_owned())
        );
        assert!(pedido_de_ajuste(&argumentos(&["ajustar", "v99"])).is_err());
    }

    // v16 R5: o ajuste relata os erros e os pesos que mudaram, e escreve um peso por linha.
    #[test]
    fn ajusta_e_relata() -> Result<(), Erro> {
        let pedido = pedido_de_ajuste(&argumentos(&["ajustar", "v16"]))?;
        let posicoes = [
            "0 1 4k3/8/8/8/8/8/8/1N2K1N1 w - - 0 1",
            "1 0 1n2k1n1/8/8/8/8/8/8/4K3 w - - 0 1",
            "4 0.5 4k3/8/8/8/8/8/8/4K3 w - - 0 1",
        ];
        let textos = [posicoes.join("\n")];
        let (mut saida, mut resultado) = (Vec::new(), Vec::new());

        ajustar_e_relatar(&pedido, &textos, || 0, &mut saida, &mut resultado)?;

        let relato = String::from_utf8(saida)?;
        assert!(relato.starts_with(
            "Ajuste dos pesos da v16: 3 posições (2 no ajuste, 1 na validação), K = "
        ));
        assert!(relato.contains("\nErro no ajuste: "));
        assert!(relato.contains("\n  "));
        let linhas = String::from_utf8(resultado)?;
        assert_eq!(linhas.lines().count(), QUANTAS);
        assert!(linhas.starts_with("1600 peão\n"));
        Ok(())
    }

    // v16 R5: sem posições, diz o que rodar antes.
    #[test]
    fn sem_posicoes_pede_o_autojogo_antes() -> Result<(), Erro> {
        let pedido = pedido_de_ajuste(&argumentos(&["ajustar", "v16"]))?;

        let erro = ajustar_e_relatar(&pedido, &[], || 0, &mut Vec::new(), &mut Vec::new());

        assert_eq!(
            erro.map_err(|erro| erro.to_string()),
            Err("nenhuma posição de autojogo: rode antes `peao autojogo v16`".to_owned())
        );
        Ok(())
    }

    // v26 R5: o treino relata o erro antes e depois e escreve a rede inteira.
    #[test]
    fn o_treino_relata_e_escreve_a_rede() -> Result<(), Erro> {
        let posicoes = [
            "0 1 4k3/8/8/8/8/8/8/1N2K1N1 w - - 0 1",
            "1 0 1n2k1n1/8/8/8/8/8/8/4K3 w - - 0 1",
            "4 0.5 4k3/8/8/8/8/8/8/4K3 w - - 0 1",
        ];
        let textos = [posicoes.join("\n")];
        let (mut saida, mut resultado) = (Vec::new(), Vec::new());

        treinar_e_relatar(&textos, || 0, &mut saida, &mut resultado)?;

        let relato = String::from_utf8(saida)?;
        assert!(relato.starts_with(
            "Treino da rede sobre a nota da v25: 3 posições, 6 com os espelhos \
             (4 no treino, 2 na validação), K = "
        ));
        assert!(relato.contains("\nErro no treino: "));
        assert_eq!(resultado.len(), crate::conhecimento::rede::BYTES_DA_REDE);
        Ok(())
    }

    // v26 R5: sem posições, diz o que rodar antes.
    #[test]
    fn o_treino_sem_posicoes_diz_o_que_rodar() {
        let erro = treinar_e_relatar(&[], || 0, &mut Vec::new(), &mut Vec::new());

        assert_eq!(
            erro.map_err(|erro| erro.to_string()),
            Err("nenhuma posição de autojogo: rode antes `peao autojogo v25`".to_owned())
        );
    }

    // v39 R1: os arquivos vão do mais antigo ao mais novo, pela versão no nome.
    #[test]
    fn os_arquivos_vao_do_mais_antigo_ao_mais_novo() {
        let nomes = [
            "v38-nuvem-2.txt",
            "v9.txt",
            "v38-nuvem-1.txt",
            "v100.txt",
            "v24.txt",
        ];

        let ordem = em_ordem_de_versao(nomes.map(str::to_owned).to_vec());

        assert_eq!(
            ordem,
            [
                "v9.txt",
                "v24.txt",
                "v38-nuvem-1.txt",
                "v38-nuvem-2.txt",
                "v100.txt"
            ]
        );
    }

    // v39 R1: lê do mais novo para trás só até ter posições bastantes.
    #[test]
    fn le_so_os_arquivos_mais_novos_que_bastam() -> io::Result<()> {
        let nomes = ["velho", "meio", "novo"].map(str::to_owned);

        let textos = textos_que_bastam(&nomes, ler_de_mentira, 4)?;

        assert_eq!(textos, ["c\nd", "e\nf\ng"]);
        Ok(())
    }

    /// Três arquivos de mentira; qualquer outro nome não existe.
    fn ler_de_mentira(nome: &str) -> io::Result<String> {
        [("velho", "a\nb"), ("meio", "c\nd"), ("novo", "e\nf\ng")]
            .iter()
            .find(|(chave, _)| *chave == nome)
            .map(|(_, texto)| (*texto).to_owned())
            .ok_or_else(|| io::Error::other("não existe"))
    }

    // v39 R1: um arquivo que não se lê vira erro, e não um treino com menos posições.
    #[test]
    fn um_erro_de_leitura_aparece() {
        let nomes = ["sumiu".to_owned()];

        let lido = textos_que_bastam(&nomes, ler_de_mentira, 4);

        assert_eq!(
            lido.map_err(|erro| erro.to_string()),
            Err("não existe".to_owned())
        );
    }

    // v39 R1: o treino usa só as posições mais novas, até o limite.
    #[test]
    fn treina_so_com_as_posicoes_mais_novas() {
        let textos = [
            "1 1 8/8/8/8/8/8/8/K1k5 w - - 0 1\n2 0 8/8/8/8/8/8/8/K2k4 w - - 0 1",
            "3 0.5 8/8/8/8/8/8/8/K3k3 w - - 0 1",
        ]
        .map(str::to_owned);

        let partidas: Vec<usize> = amostras_mais_novas(&textos, 2)
            .iter()
            .map(|amostra| amostra.partida)
            .collect();

        assert_eq!(partidas, [2, 3]);
    }
}
