//! O histórico das medições: uma linha JSON por medição, só acrescentada (REGUA R9).
//!
//! O arquivo (`relatorios/historico.jsonl`) é imutável: um hook bloqueia mudar o que já está lá.

use crate::regua::medicao::{Condicoes, Medicao, NivelMedido};
use crate::regua::nivel::MILISSEGUNDOS_POR_LANCE;
use crate::regua::placar::nivel_vencido;

/// Segundos num dia.
const SEGUNDOS_POR_DIA: u64 = 86_400;

/// Dias de 0000-03-01 (o começo do calendário usado na conta) até 1970-01-01.
const DIAS_ATE_1970: u64 = 719_468;

/// Dias num ciclo de 400 anos do calendário gregoriano.
const DIAS_EM_400_ANOS: u64 = 146_097;

/// Onde fica o histórico, a partir da raiz do projeto.
pub const ARQUIVO_DO_HISTORICO: &str = "relatorios/historico.jsonl";

/// O que identifica uma medição além do resultado: a versão, quando e em que código.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identificacao<'a> {
    /// A versão medida (`v0`, `v1`...).
    pub versao: &'a str,
    /// A data, como `2026-10-31`.
    pub data: &'a str,
    /// O commit do motor que jogou.
    pub commit: &'a str,
}

/// A linha do histórico para esta medição (JSON numa linha só, sem o `\n` do fim).
#[must_use]
pub fn linha_do_historico(
    identificacao: Identificacao<'_>,
    condicoes: Condicoes,
    medicao: &Medicao,
) -> String {
    let niveis: Vec<String> = medicao.niveis.iter().map(nivel_em_json).collect();
    let placares: Vec<_> = medicao
        .niveis
        .iter()
        .map(|medido| (medido.nivel, medido.placar))
        .collect();
    let vencido = nivel_vencido(&placares)
        .map_or_else(|| "null".to_owned(), |nivel| nivel.numero().to_string());
    format!(
        "{{\"versao\":{},\"data\":{},\"commit\":{},\"adversario\":{},\
         \"partidas_por_nivel\":{},\"milissegundos_por_lance\":{MILISSEGUNDOS_POR_LANCE},\
         \"semente\":{},\"niveis\":[{}],\"nivel_vencido\":{vencido}}}",
        texto_json(identificacao.versao),
        texto_json(identificacao.data),
        texto_json(identificacao.commit),
        texto_json(&medicao.adversario),
        condicoes.partidas_por_nivel,
        condicoes.semente,
        niveis.join(","),
    )
}

fn nivel_em_json(medido: &NivelMedido) -> String {
    let placar = medido.placar;
    format!(
        "{{\"nivel\":{},\"vitorias\":{},\"empates\":{},\"derrotas\":{},\"media_de_lances\":{:.1}}}",
        medido.nivel.numero(),
        placar.vitorias,
        placar.empates,
        placar.derrotas,
        placar.media_de_lances(),
    )
}

/// O texto entre aspas, com as aspas e as barras invertidas escapadas.
fn texto_json(texto: &str) -> String {
    format!("\"{}\"", texto.replace('\\', "\\\\").replace('"', "\\\""))
}

/// A data (`AAAA-MM-DD`) de um instante em segundos desde 1970-01-01, no fuso UTC.
#[must_use]
pub fn data_do_instante(segundos: u64) -> String {
    // A conta de dias para o calendário civil (Howard Hinnant, "chrono-Compatible Low-Level
    // Date Algorithms"): o ano começa em março, para o 29 de fevereiro cair no fim.
    let dias = segundos / SEGUNDOS_POR_DIA + DIAS_ATE_1970;
    let era = dias / DIAS_EM_400_ANOS;
    let dia_da_era = dias - era * DIAS_EM_400_ANOS;
    let ano_da_era =
        (dia_da_era - dia_da_era / 1460 + dia_da_era / 36_524 - dia_da_era / 146_096) / 365;
    let dia_do_ano = dia_da_era - (365 * ano_da_era + ano_da_era / 4 - ano_da_era / 100);
    let mes_desde_marco = (5 * dia_do_ano + 2) / 153;
    let dia = dia_do_ano - (153 * mes_desde_marco + 2) / 5 + 1;
    let mes = (mes_desde_marco + 2) % 12 + 1;
    let ano = ano_da_era + era * 400 + u64::from(mes <= 2);
    format!("{ano:04}-{mes:02}-{dia:02}")
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::cor::Cor;
    use crate::regua::arbitro::{Desfecho, Motivo, Resultado};
    use crate::regua::medicao::NivelMedido;
    use crate::regua::nivel::Nivel;
    use crate::regua::placar::Placar;

    type Erro = Box<dyn std::error::Error>;

    fn medicao() -> Result<Medicao, Erro> {
        let desfecho = Desfecho {
            resultado: Resultado::Derrota,
            motivo: Motivo::XequeMate,
            cor_da_ia: Cor::Brancas,
            lances: Vec::new(),
        };
        let nivel = |numero| Nivel::novo(numero).map_err(|_| "nível");
        Ok(Medicao {
            adversario: "Stockfish 16".to_owned(),
            niveis: vec![
                NivelMedido {
                    nivel: nivel(1)?,
                    placar: Placar {
                        vitorias: 2,
                        empates: 0,
                        derrotas: 0,
                        lances: 45,
                    },
                    desfechos: vec![desfecho.clone()],
                },
                NivelMedido {
                    nivel: nivel(2)?,
                    placar: Placar {
                        vitorias: 0,
                        empates: 1,
                        derrotas: 1,
                        lances: 30,
                    },
                    desfechos: vec![desfecho],
                },
            ],
        })
    }

    const CONDICOES: Condicoes = Condicoes {
        partidas_por_nivel: 2,
        semente: 42,
    };

    // REGUA R9: a linha registra as condições e o placar de cada nível.
    #[test]
    fn a_linha_registra_as_condicoes_e_o_placar_de_cada_nivel() -> Result<(), Erro> {
        let identificacao = Identificacao {
            versao: "v0",
            data: "2026-10-31",
            commit: "abc1234",
        };

        let linha = linha_do_historico(identificacao, CONDICOES, &medicao()?);

        assert_eq!(
            linha,
            "{\"versao\":\"v0\",\"data\":\"2026-10-31\",\"commit\":\"abc1234\",\
             \"adversario\":\"Stockfish 16\",\"partidas_por_nivel\":2,\
             \"milissegundos_por_lance\":100,\"semente\":42,\"niveis\":[\
             {\"nivel\":1,\"vitorias\":2,\"empates\":0,\"derrotas\":0,\"media_de_lances\":22.5},\
             {\"nivel\":2,\"vitorias\":0,\"empates\":1,\"derrotas\":1,\"media_de_lances\":15.0}\
             ],\"nivel_vencido\":1}"
        );
        Ok(())
    }

    #[test]
    fn sem_vitoria_o_nivel_vencido_e_nulo_e_aspas_sao_escapadas() -> Result<(), Erro> {
        let mut sem_vitoria = medicao()?;
        sem_vitoria.niveis[0].placar.vitorias = 0;
        sem_vitoria.adversario = "Motor \"forte\" \\ teste".to_owned();
        let identificacao = Identificacao {
            versao: "v0",
            data: "2026-10-31",
            commit: "abc1234",
        };

        let linha = linha_do_historico(identificacao, CONDICOES, &sem_vitoria);

        assert!(linha.ends_with(",\"nivel_vencido\":null}"));
        assert!(linha.contains("\"adversario\":\"Motor \\\"forte\\\" \\\\ teste\""));
        Ok(())
    }

    #[test]
    fn converte_o_instante_para_a_data() {
        assert_eq!(data_do_instante(0), "1970-01-01");
        // 2000-02-29 (ano bissexto) às 12h.
        assert_eq!(data_do_instante(951_825_600), "2000-02-29");
        // 2026-10-31 às 23h59.
        assert_eq!(data_do_instante(1_793_491_140), "2026-10-31");
    }
}
