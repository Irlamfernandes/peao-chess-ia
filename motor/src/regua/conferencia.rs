//! A qualidade das jogadas (REGUA R18): o Stockfish, só como juiz, dá a nota de cada posição das
//! partidas de um duelo, e cada lance perde o quanto a nota de quem jogou caiu.
//!
//! A nota do juiz nunca treina a IA (decisão 0018): ela só mostra a evolução lance a lance.

use std::io;
use std::thread;

use crate::regras::lance::Lance;
use crate::regua::arbitro::Desfecho;
use crate::regua::duelo::MEIOS_LANCES_DA_ABERTURA;

/// Quem dá a nota das posições: o Stockfish, só como régua.
pub trait Juiz {
    /// A nota da posição depois destes lances, para quem tem a vez, em centipeões.
    ///
    /// # Errors
    /// Quando a conversa com o juiz falha.
    fn nota(&mut self, lances: &[Lance]) -> io::Result<i32>;
}

/// A qualidade dos lances de uma versão.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Qualidade {
    /// Quantas partidas foram conferidas.
    pub partidas: u32,
    /// Quantos lances foram conferidos.
    pub lances: u32,
    /// A soma das perdas, em centipeões.
    pub perda_total: i64,
    /// Os lances que perderam de 100 a 299 centipeões.
    pub erros: u32,
    /// Os lances que perderam 300 centipeões ou mais.
    pub erros_graves: u32,
}

/// A profundidade, em meios-lances, com que o Stockfish confere cada posição (REGUA R18).
pub const PROFUNDIDADE_DO_JUIZ: u8 = 10;

/// A nota mais alta ou mais baixa que conta: mais que isso, a partida já está decidida.
const LIMITE_DA_NOTA: i32 = 1_000;

/// A partir de quanto a perda de um lance é um erro, e um erro grave (REGUA R18).
const ERRO: i32 = 100;
const ERRO_GRAVE: i32 = 300;

/// Como ler cada tipo de nota do UCI: `cp` (centipeões) e `mate` (em quantos lances).
const LEITURAS: [fn(i32) -> i32; 2] = [nota_em_centipeoes, nota_de_mate];

fn nota_em_centipeoes(centipeoes: i32) -> i32 {
    centipeoes.clamp(-LIMITE_DA_NOTA, LIMITE_DA_NOTA)
}

/// Mate a favor (positivo) vale o limite; contra, ou já levado (zero), menos o limite.
fn nota_de_mate(lances: i32) -> i32 {
    [-LIMITE_DA_NOTA, LIMITE_DA_NOTA][usize::from(lances > 0)]
}

/// O tipo e o valor depois de `score`, se a linha tiver.
fn nota_da_linha(linha: &str) -> Option<(&str, i32)> {
    let mut depois = linha
        .split_whitespace()
        .skip_while(|&palavra| palavra != "score")
        .skip(1);
    Some((depois.next()?, depois.next()?.parse().ok()?))
}

/// A nota da última linha `info` com `score`, limitada; sem nota, zero.
#[must_use]
pub fn nota_da_resposta(linhas: &[String]) -> i32 {
    let (tipo, valor) = linhas
        .iter()
        .rev()
        .find_map(|linha| nota_da_linha(linha))
        .unwrap_or(("cp", 0));
    LEITURAS[usize::from(tipo == "mate")](valor)
}

/// A perda de cada lance da partida depois da abertura sorteada, em ordem.
///
/// A nota depois do lance é do adversário, então quem jogou perdeu `antes + depois`.
///
/// # Errors
/// Quando a conversa com o juiz falha.
pub fn perdas_da_partida(lances: &[Lance], juiz: &mut dyn Juiz) -> io::Result<Vec<i32>> {
    let notas = (MEIOS_LANCES_DA_ABERTURA.min(lances.len())..=lances.len())
        .map(|jogados| juiz.nota(&lances[..jogados]))
        .collect::<io::Result<Vec<i32>>>()?;
    Ok(notas
        .windows(2)
        .map(|par| (par[0] + par[1]).max(0))
        .collect())
}

impl Qualidade {
    /// Esta qualidade com mais um lance, com a perda dada.
    fn com_lance(self, perda: i32) -> Self {
        Self {
            lances: self.lances + 1,
            perda_total: self.perda_total + i64::from(perda),
            erros: self.erros + u32::from((ERRO..ERRO_GRAVE).contains(&perda)),
            erros_graves: self.erros_graves + u32::from(perda >= ERRO_GRAVE),
            ..self
        }
    }

    /// As duas qualidades somadas.
    const fn mais(self, outra: Self) -> Self {
        Self {
            partidas: self.partidas + outra.partidas,
            lances: self.lances + outra.lances,
            perda_total: self.perda_total + outra.perda_total,
            erros: self.erros + outra.erros,
            erros_graves: self.erros_graves + outra.erros_graves,
        }
    }
}

/// Se a linha de execução de um juiz parar no meio (não deve acontecer).
const JUIZ_PAROU: &str = "um juiz parou no meio da conferência";

/// Uma partida conferida, ainda sem lances.
const UMA_PARTIDA: Qualidade = Qualidade {
    partidas: 1,
    lances: 0,
    perda_total: 0,
    erros: 0,
    erros_graves: 0,
};

/// Nenhuma partida conferida, para A e B.
const NADA: [Qualidade; 2] = [Qualidade {
    partidas: 0,
    ..UMA_PARTIDA
}; 2];

/// A qualidade dos lances de A e de B numa partida: `[A, B]`.
///
/// # Errors
/// Quando a conversa com o juiz falha.
pub fn qualidade_da_partida(
    desfecho: &Desfecho,
    juiz: &mut dyn Juiz,
) -> io::Result<[Qualidade; 2]> {
    let perdas = perdas_da_partida(&desfecho.lances, juiz)?;
    Ok(perdas
        .iter()
        .enumerate()
        .fold([UMA_PARTIDA; 2], |mut qualidades, (indice, &perda)| {
            let meio_lance = MEIOS_LANCES_DA_ABERTURA + indice;
            let de_quem = usize::from(meio_lance % 2 != desfecho.cor_da_ia.indice());
            qualidades[de_quem] = qualidades[de_quem].com_lance(perda);
            qualidades
        }))
}

/// As qualidades de A e de B somadas.
const fn somadas(uma: [Qualidade; 2], outra: [Qualidade; 2]) -> [Qualidade; 2] {
    [uma[0].mais(outra[0]), uma[1].mais(outra[1])]
}

/// Quando parar de conferir partidas novas.
#[derive(Debug, Clone, Copy)]
pub struct Hora {
    /// Os milissegundos de agora.
    pub agora: fn() -> u64,
    /// A partir de quando nenhuma partida nova é conferida.
    pub parar_em: u64,
}

/// Confere as partidas dividindo-as entre os juízes, ao mesmo tempo: `[A, B]`.
///
/// # Errors
/// O primeiro erro de conversa com um juiz.
pub fn conferir<J: Juiz + Send>(
    partidas: &[Desfecho],
    juizes: &mut [J],
    hora: Hora,
) -> io::Result<[Qualidade; 2]> {
    let quantos = juizes.len().max(1);
    thread::scope(|escopo| {
        let trabalhos: Vec<_> = juizes
            .iter_mut()
            .enumerate()
            .map(|(numero, juiz)| {
                escopo.spawn(move || {
                    partidas
                        .iter()
                        .skip(numero)
                        .step_by(quantos)
                        .take_while(|_| (hora.agora)() < hora.parar_em)
                        .try_fold(NADA, |soma, partida| {
                            Ok(somadas(soma, qualidade_da_partida(partida, juiz)?))
                        })
                })
            })
            .collect();
        trabalhos
            .into_iter()
            .map(|trabalho| trabalho.join().unwrap_or(Err(io::Error::other(JUIZ_PAROU))))
            .try_fold(NADA, |soma, parcial| Ok(somadas(soma, parcial?)))
    })
}

/// `v15: 37,9 centipeões perdidos por lance · 1,9 erro e 0,7 erro grave por partida (2400 lances)`.
#[must_use]
pub fn relato_da_qualidade(nome: &str, qualidade: Qualidade) -> String {
    let por_partida = |quantos: u32| {
        format!(
            "{:.1}",
            f64::from(quantos) / f64::from(qualidade.partidas.max(1))
        )
        .replace('.', ",")
    };
    let decimos = 10 * qualidade.perda_total / i64::from(qualidade.lances.max(1));
    format!(
        "{nome}: {},{} centipeões perdidos por lance · {} erro e {} erro grave por partida ({} \
         lances)",
        decimos / 10,
        decimos % 10,
        por_partida(qualidade.erros),
        por_partida(qualidade.erros_graves),
        qualidade.lances
    )
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::cor::Cor;
    use crate::regua::arbitro::{Motivo, Resultado};
    use std::sync::atomic::{AtomicU64, Ordering};

    type Erro = Box<dyn std::error::Error>;

    fn linhas(textos: &[&str]) -> Vec<String> {
        textos.iter().map(|&texto| texto.to_owned()).collect()
    }

    // REGUA R18: a nota é a da última linha com score, em centipeões, limitada a ±1000.
    #[test]
    fn le_a_nota_do_stockfish() {
        let normal = linhas(&[
            "info depth 9 score cp 12 nodes 100",
            "info depth 10 seldepth 14 multipv 1 score cp 35 nodes 2000 pv e2e4",
            "bestmove e2e4",
        ]);
        let enorme = linhas(&["info depth 10 score cp -2400", "bestmove e2e4"]);

        assert_eq!(nota_da_resposta(&normal), 35);
        assert_eq!(nota_da_resposta(&enorme), -1_000);
        assert_eq!(nota_da_resposta(&linhas(&["bestmove (none)"])), 0);
    }

    // REGUA R18: mate a favor vale +1000; mate contra, ou já levado, −1000.
    #[test]
    fn o_mate_vale_o_limite() {
        let dou_mate = linhas(&["info depth 10 score mate 3 pv d1h5"]);
        let levo_mate = linhas(&["info depth 10 score mate -2 pv g8f6"]);
        let ja_levei = linhas(&["info depth 0 score mate 0", "bestmove (none)"]);

        assert_eq!(nota_da_resposta(&dou_mate), 1_000);
        assert_eq!(nota_da_resposta(&levo_mate), -1_000);
        assert_eq!(nota_da_resposta(&ja_levei), -1_000);
    }

    /// Um juiz que dá a nota pelo número de lances jogados e conta as consultas.
    struct JuizDeMentira {
        notas: Vec<i32>,
        consultas: usize,
    }

    impl JuizDeMentira {
        fn novo(notas: &[i32]) -> Self {
            Self {
                notas: notas.to_vec(),
                consultas: 0,
            }
        }
    }

    impl Juiz for JuizDeMentira {
        fn nota(&mut self, lances: &[Lance]) -> io::Result<i32> {
            self.consultas += 1;
            Ok(self.notas.get(lances.len()).copied().unwrap_or_default())
        }
    }

    fn lances(quantos: usize) -> Result<Vec<Lance>, Erro> {
        Ok(vec![Lance::de_texto("e2e4")?; quantos])
    }

    // REGUA R18: quem estava com +50 e deixa o adversário com +30 perdeu 80; quem estava com +30
    // e deixa o adversário com −100 não perdeu nada.
    #[test]
    fn a_perda_e_a_queda_da_nota_de_quem_jogou() -> Result<(), Erro> {
        let mut juiz = JuizDeMentira::novo(&[0, 0, 0, 0, 50, 30, -100]);

        let perdas = perdas_da_partida(&lances(6)?, &mut juiz)?;

        assert_eq!(perdas, vec![80, 0]);
        Ok(())
    }

    // REGUA R18: os 4 meios-lances sorteados não contam e nem são conferidos.
    #[test]
    fn a_abertura_sorteada_nao_conta() -> Result<(), Erro> {
        let mut juiz = JuizDeMentira::novo(&[]);

        let perdas = perdas_da_partida(&lances(4)?, &mut juiz)?;

        assert_eq!(perdas, Vec::<i32>::new());
        assert_eq!(juiz.consultas, 1);
        Ok(())
    }

    fn partida(cor_de_a: Cor, quantos: usize) -> Result<Desfecho, Erro> {
        Ok(Desfecho {
            resultado: Resultado::Empate,
            motivo: Motivo::RepeticaoTripla,
            cor_da_ia: cor_de_a,
            lances: lances(quantos)?,
        })
    }

    // REGUA R18: com A de pretas, o 5º e o 7º meios-lances são de B (brancas); o 6º e o 8º, de A.
    // B: perdas 150 e 0 → um erro. A: perdas 0 e 350 → um erro grave.
    #[test]
    fn separa_os_lances_de_cada_versao() -> Result<(), Erro> {
        let mut juiz = JuizDeMentira::novo(&[0, 0, 0, 0, 100, 50, -50, -100, 450]);

        let [a, b] = qualidade_da_partida(&partida(Cor::Pretas, 8)?, &mut juiz)?;

        assert_eq!(
            a,
            Qualidade {
                partidas: 1,
                lances: 2,
                perda_total: 350,
                erros: 0,
                erros_graves: 1,
            }
        );
        assert_eq!(
            b,
            Qualidade {
                partidas: 1,
                lances: 2,
                perda_total: 150,
                erros: 1,
                erros_graves: 0,
            }
        );
        Ok(())
    }

    // REGUA R18: o relato dá a perda média por lance e os erros por partida.
    #[test]
    fn relata_a_qualidade_de_cada_versao() {
        let qualidade = Qualidade {
            partidas: 2,
            lances: 4,
            perda_total: 200,
            erros: 1,
            erros_graves: 3,
        };

        assert_eq!(
            relato_da_qualidade("v15", qualidade),
            "v15: 50,0 centipeões perdidos por lance · 0,5 erro e 1,5 erro grave por partida \
             (4 lances)"
        );
        assert_eq!(
            relato_da_qualidade("v0", Qualidade::default()),
            "v0: 0,0 centipeões perdidos por lance · 0,0 erro e 0,0 erro grave por partida \
             (0 lances)"
        );
    }

    /// Um relógio que anda um milissegundo cada vez que é consultado.
    static RELOGIO_QUE_ANDA: AtomicU64 = AtomicU64::new(0);

    fn anda() -> u64 {
        RELOGIO_QUE_ANDA.fetch_add(1, Ordering::Relaxed)
    }

    // REGUA R18: na hora marcada, nenhuma partida nova é conferida.
    #[test]
    fn para_de_conferir_na_hora_marcada() -> Result<(), Erro> {
        let partidas = vec![partida(Cor::Brancas, 6)?; 3];
        let mut juizes = [JuizDeMentira::novo(&[0, 0, 0, 0, 50, 30, -100])];
        let hora = Hora {
            agora: anda,
            parar_em: 2,
        };

        let [a, b] = conferir(&partidas, &mut juizes, hora)?;

        assert_eq!((a.partidas, b.partidas), (2, 2));
        assert_eq!((a.perda_total, b.perda_total), (160, 0));
        Ok(())
    }

    // REGUA R18: com dois juízes, as partidas se dividem e o total é o mesmo.
    #[test]
    fn os_juizes_dividem_as_partidas() -> Result<(), Erro> {
        let partidas = vec![partida(Cor::Brancas, 6)?; 3];
        let notas = [0, 0, 0, 0, 50, 30, -100];
        let mut juizes = [JuizDeMentira::novo(&notas), JuizDeMentira::novo(&notas)];
        let sem_pressa = Hora {
            agora: || 0,
            parar_em: 1,
        };

        let [a, _] = conferir(&partidas, &mut juizes, sem_pressa)?;

        assert_eq!((a.partidas, a.perda_total), (3, 240));
        assert!(juizes.iter().all(|juiz| juiz.consultas > 0));
        Ok(())
    }
}
