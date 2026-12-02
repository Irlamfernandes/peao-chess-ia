//! A medição em andamento: as partidas já terminadas, para retomar depois de desligar o PC
//! (REGUA R13).

use std::collections::BTreeMap;

use crate::regras::cor::Cor;
use crate::regras::lance::Lance;
use crate::regua::arbitro::{Desfecho, Motivo, Resultado};

/// Marca a primeira linha do arquivo.
const MARCA: &str = "andamento";

/// Marca o fim de uma linha de partida: sem ela, a gravação foi cortada no meio.
const FIM_DA_LINHA: &str = "fim";

/// Os resultados, pela ordem do enum.
const RESULTADOS: [Resultado; 3] = [Resultado::Vitoria, Resultado::Empate, Resultado::Derrota];

/// Os motivos, pela ordem do enum.
const MOTIVOS: [Motivo; 8] = [
    Motivo::XequeMate,
    Motivo::Afogamento,
    Motivo::RegraDos50Lances,
    Motivo::MaterialInsuficiente,
    Motivo::RepeticaoTripla,
    Motivo::LimiteDeLances,
    Motivo::LanceIlegalDaIa,
    Motivo::LanceIlegalDoAdversario,
];

/// As cores, pelo índice da cor.
const CORES: [Cor; 2] = [Cor::Brancas, Cor::Pretas];

/// As partidas já terminadas, por nível e índice da partida.
pub type JaJogadas = BTreeMap<(u8, usize), Desfecho>;

/// O que identifica a medição no arquivo, além do commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cabecalho {
    /// A semente da medição.
    pub semente: u64,
    /// Quantas partidas em cada nível.
    pub partidas_por_nivel: usize,
}

/// A medição que dá para retomar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Andamento {
    /// A semente da medição interrompida.
    pub semente: u64,
    /// As partidas que ela já jogou.
    pub jogadas: JaJogadas,
}

/// A primeira linha do arquivo.
#[must_use]
pub fn linha_do_cabecalho(cabecalho: Cabecalho, commit: &str) -> String {
    format!(
        "{MARCA} {} {} {commit}",
        cabecalho.semente, cabecalho.partidas_por_nivel
    )
}

/// A linha de uma partida terminada.
#[must_use]
pub fn linha_da_partida(nivel: u8, indice: usize, desfecho: &Desfecho) -> String {
    let lances: Vec<String> = desfecho.lances.iter().map(ToString::to_string).collect();
    format!(
        "{nivel} {indice} {} {} {} {} {FIM_DA_LINHA}",
        desfecho.resultado as usize,
        desfecho.motivo as usize,
        desfecho.cor_da_ia.indice(),
        lances.join(",")
    )
}

/// O andamento guardado, se ele for desta medição: mesmo commit e mesmo número de partidas.
#[must_use]
pub fn ler_andamento(texto: &str, partidas_por_nivel: usize, commit: &str) -> Option<Andamento> {
    let mut linhas = texto.lines();
    let esperado = format!("{partidas_por_nivel} {commit}");
    let semente = linhas
        .next()?
        .strip_prefix(MARCA)?
        .trim_start()
        .split_once(' ')
        .filter(|(_, resto)| *resto == esperado)?
        .0
        .parse()
        .ok()?;
    Some(Andamento {
        semente,
        jogadas: linhas.filter_map(ler_partida).collect(),
    })
}

/// As partidas de um arquivo de partidas, em ordem; as linhas estragadas não contam (REGUA R17).
#[must_use]
pub fn ler_partidas_guardadas(texto: &str) -> Vec<Desfecho> {
    texto
        .lines()
        .filter_map(ler_partida)
        .map(|(_, desfecho)| desfecho)
        .collect()
}

/// Lê uma linha de partida; uma linha cortada ou estragada não conta.
fn ler_partida(linha: &str) -> Option<((u8, usize), Desfecho)> {
    let campos: [&str; 7] = linha.split(' ').collect::<Vec<_>>().try_into().ok()?;
    let [nivel, indice, resultado, motivo, cor, lances, fim] = campos;
    let desfecho = Desfecho {
        resultado: *RESULTADOS.get(resultado.parse::<usize>().ok()?)?,
        motivo: *MOTIVOS.get(motivo.parse::<usize>().ok()?)?,
        cor_da_ia: *CORES.get(cor.parse::<usize>().ok()?)?,
        lances: ler_lances(lances)?,
    };
    let chave = (nivel.parse().ok()?, indice.parse().ok()?);
    (fim == FIM_DA_LINHA).then_some((chave, desfecho))
}

/// Os lances separados por vírgula.
fn ler_lances(texto: &str) -> Option<Vec<Lance>> {
    texto
        .split(',')
        .filter(|lance| !lance.is_empty())
        .map(Lance::de_texto)
        .collect::<Result<_, _>>()
        .ok()
}

#[cfg(test)]
mod testes {
    use super::*;

    type Erro = Box<dyn std::error::Error>;

    const CONDICOES: Cabecalho = Cabecalho {
        semente: 42,
        partidas_por_nivel: 10,
    };

    fn desfecho() -> Result<Desfecho, Erro> {
        Ok(Desfecho {
            resultado: Resultado::Derrota,
            motivo: Motivo::RepeticaoTripla,
            cor_da_ia: Cor::Pretas,
            lances: vec![Lance::de_texto("e2e4")?, Lance::de_texto("e7e8q")?],
        })
    }

    fn texto(commit: &str) -> Result<String, Erro> {
        Ok(format!(
            "{}\n{}\n",
            linha_do_cabecalho(CONDICOES, commit),
            linha_da_partida(4, 5, &desfecho()?)
        ))
    }

    // REGUA R13: o que foi guardado volta igual, com a semente da medição.
    #[test]
    fn le_de_volta_o_que_guardou() -> Result<(), Erro> {
        let andamento = ler_andamento(&texto("abc1234")?, 10, "abc1234").ok_or("sem andamento")?;

        assert_eq!(andamento.semente, 42);
        assert_eq!(andamento.jogadas.get(&(4, 5)), Some(&desfecho()?));
        Ok(())
    }

    // REGUA R17: as partidas guardadas voltam em ordem, sem cabeçalho e sem as linhas estragadas.
    #[test]
    fn le_as_partidas_guardadas() -> Result<(), Erro> {
        let guardadas = format!(
            "{}\n{}\nlinha estragada\n",
            linha_da_partida(0, 0, &desfecho()?),
            linha_da_partida(0, 1, &desfecho()?)
        );

        let partidas = ler_partidas_guardadas(&guardadas);

        assert_eq!(partidas, vec![desfecho()?, desfecho()?]);
        Ok(())
    }

    // REGUA R13: outro motor não pode somar partidas com o anterior.
    #[test]
    fn outro_commit_recomeca() -> Result<(), Erro> {
        assert!(ler_andamento(&texto("abc1234")?, 10, "def5678").is_none());
        Ok(())
    }

    // REGUA R13: outro número de partidas por nível é outra medição.
    #[test]
    fn outro_numero_de_partidas_recomeca() -> Result<(), Erro> {
        assert!(ler_andamento(&texto("abc1234")?, 4, "abc1234").is_none());
        Ok(())
    }

    #[test]
    fn sem_cabecalho_nao_ha_andamento() {
        assert!(ler_andamento("", 10, "abc1234").is_none());
        assert!(ler_andamento("lixo\n", 10, "abc1234").is_none());
    }

    // REGUA R13: se o PC desligou no meio da gravação, só aquela partida se perde.
    #[test]
    fn uma_linha_cortada_no_meio_e_ignorada() -> Result<(), Erro> {
        let cortado = format!(
            "{}4 6 2\n4 7 9 9 0 e2e4 fim\n4 8 0 0 0 zz fim\n4 9 0 0 0 e2e4\n",
            texto("abc1234")?
        );

        let andamento = ler_andamento(&cortado, 10, "abc1234").ok_or("sem andamento")?;

        assert_eq!(andamento.jogadas.len(), 1);
        Ok(())
    }

    #[test]
    fn partida_sem_lances_tambem_volta() -> Result<(), Erro> {
        let sem_lances = Desfecho {
            lances: Vec::new(),
            ..desfecho()?
        };
        let guardado = format!(
            "{}\n{}\n",
            linha_do_cabecalho(CONDICOES, "abc1234"),
            linha_da_partida(1, 0, &sem_lances)
        );

        let andamento = ler_andamento(&guardado, 10, "abc1234").ok_or("sem andamento")?;

        assert_eq!(andamento.jogadas.get(&(1, 0)), Some(&sem_lances));
        Ok(())
    }
}
