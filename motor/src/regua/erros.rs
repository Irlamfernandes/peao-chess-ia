//! Os erros graves (REGUA R19): os lances de A que perderam 300 centipeões ou mais, com o melhor
//! lance, a resposta que pune e o tipo do erro, para saber o que a IA não enxerga.
//!
//! O Stockfish só aponta (decisão 0018): o tipo é dado pelas regras do próprio Peão.

use std::io;
use std::thread;

use crate::conhecimento::capturas::e_captura;
use crate::regras::lance::Lance;
use crate::regras::posicao::Posicao;
use crate::regua::arbitro::Desfecho;
use crate::regua::conferencia::{Hora, Juiz, perdas_da_partida};
use crate::regua::duelo::MEIOS_LANCES_DA_ABERTURA;

/// A partir de quanto a perda é um erro grave (REGUA R18 e R19).
const ERRO_GRAVE: i32 = 300;

/// Quem aponta o melhor lance de uma posição: o Stockfish, só como régua.
pub trait Analista {
    /// O melhor lance na posição depois destes lances, se houver lance.
    ///
    /// # Errors
    /// Quando a conversa com o analista falha.
    fn melhor_lance(&mut self, lances: &[Lance]) -> io::Result<Option<Lance>>;
}

/// O tipo do erro, pelas regras do Peão (REGUA R19).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    /// O lance errado foi uma captura.
    TrocouMal,
    /// A resposta que pune é uma captura.
    DeixouPeca,
    /// A resposta que pune dá xeque, sem captura.
    LevouXeque,
    /// Nenhum dos anteriores: um erro de plano ou que só aparece mais fundo.
    Outro,
}

/// Os tipos, na ordem do relato.
pub const TIPOS: [Tipo; 4] = [
    Tipo::TrocouMal,
    Tipo::DeixouPeca,
    Tipo::LevouXeque,
    Tipo::Outro,
];

impl Tipo {
    /// O nome do tipo, como aparece no relato.
    #[must_use]
    pub const fn nome(self) -> &'static str {
        const NOMES: [&str; 4] = ["trocou mal", "deixou peça", "levou xeque", "outro"];
        NOMES[self as usize]
    }
}

/// Um erro grave de A.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroGrave {
    /// O número da partida, a partir de 1.
    pub partida: usize,
    /// A posição antes do erro.
    pub antes: Posicao,
    /// O lance jogado.
    pub jogado: Lance,
    /// O melhor lance, segundo o analista.
    pub melhor: Option<Lance>,
    /// A melhor resposta depois do erro, segundo o analista.
    pub resposta: Option<Lance>,
    /// Quanto o lance perdeu, em centipeões.
    pub perda: i32,
    /// O tipo do erro.
    pub tipo: Tipo,
}

/// O tipo do erro: o primeiro que se aplica, na ordem de [`TIPOS`].
#[must_use]
pub fn tipo_do_erro(antes: &Posicao, jogado: Lance, resposta: Option<Lance>) -> Tipo {
    let depois = antes.com_lance(jogado);
    let pune_capturando = resposta.is_some_and(|lance| e_captura(&depois, lance));
    let pune_com_xeque = resposta.is_some_and(|lance| depois.com_lance(lance).em_xeque());
    let aplica = [
        e_captura(antes, jogado),
        pune_capturando,
        pune_com_xeque,
        true,
    ];
    TIPOS[aplica
        .iter()
        .position(|&sim| sim)
        .unwrap_or(TIPOS.len() - 1)]
}

/// Os erros graves de A numa partida.
///
/// # Errors
/// Quando a conversa com o juiz falha.
pub fn erros_da_partida<J: Juiz + Analista>(
    partida: usize,
    desfecho: &Desfecho,
    juiz: &mut J,
) -> io::Result<Vec<ErroGrave>> {
    let lances = &desfecho.lances;
    let perdas = perdas_da_partida(lances, juiz)?;
    perdas
        .iter()
        .enumerate()
        .map(|(indice, &perda)| (MEIOS_LANCES_DA_ABERTURA + indice, perda))
        .filter(|&(meio_lance, perda)| {
            [
                meio_lance % 2 == desfecho.cor_da_ia.indice(),
                perda >= ERRO_GRAVE,
            ] == [true; 2]
        })
        .map(|(meio_lance, perda)| {
            let antes = lances[..meio_lance]
                .iter()
                .fold(Posicao::inicial(), |posicao, &lance| {
                    posicao.com_lance(lance)
                });
            let jogado = lances[meio_lance];
            let melhor = juiz.melhor_lance(&lances[..meio_lance])?;
            let resposta = juiz.melhor_lance(&lances[..=meio_lance])?;
            Ok(ErroGrave {
                partida,
                antes,
                jogado,
                melhor,
                resposta,
                perda,
                tipo: tipo_do_erro(&antes, jogado, resposta),
            })
        })
        .collect()
}

/// Procura os erros graves de A, dividindo as partidas entre os juízes, ao mesmo tempo, em
/// ordem de partida.
///
/// # Errors
/// O primeiro erro de conversa com um juiz.
pub fn procurar_erros<J: Juiz + Analista + Send>(
    partidas: &[Desfecho],
    juizes: &mut [J],
    hora: Hora,
) -> io::Result<Vec<ErroGrave>> {
    let quantos = juizes.len().max(1);
    let por_juiz = thread::scope(|escopo| {
        let trabalhos: Vec<_> = juizes
            .iter_mut()
            .enumerate()
            .map(|(numero, juiz)| {
                escopo.spawn(move || {
                    partidas
                        .iter()
                        .enumerate()
                        .skip(numero)
                        .step_by(quantos)
                        .take_while(|_| (hora.agora)() < hora.parar_em)
                        .map(|(indice, partida)| erros_da_partida(indice + 1, partida, juiz))
                        .collect::<io::Result<Vec<Vec<ErroGrave>>>>()
                })
            })
            .collect();
        trabalhos
            .into_iter()
            .map(|trabalho| trabalho.join().unwrap_or(Err(io::Error::other(JUIZ_PAROU))))
            .collect::<io::Result<Vec<_>>>()
    });
    let mut erros: Vec<ErroGrave> = por_juiz?.into_iter().flatten().flatten().collect();
    erros.sort_by_key(|erro| {
        (
            erro.partida,
            erro.antes.numero_do_lance.get(),
            erro.antes.vez.indice(),
        )
    });
    Ok(erros)
}

/// Se a linha de execução de um juiz parar no meio (não deve acontecer).
const JUIZ_PAROU: &str = "um juiz parou no meio da procura dos erros";

/// As letras das peças em inglês, como na notação, e as do português, na mesma ordem.
const LETRAS: [(char, char); 4] = [('K', 'R'), ('Q', 'D'), ('R', 'T'), ('N', 'C')];

/// O lance em notação de xadrez com as letras do português: `Cxe4`, `Dd8+`, `e8=D`.
#[must_use]
pub fn em_portugues(posicao: &Posicao, lance: Lance) -> String {
    posicao
        .san(lance)
        .chars()
        .map(|letra| {
            LETRAS
                .iter()
                .find(|&&(ingles, _)| ingles == letra)
                .map_or(letra, |&(_, portugues)| portugues)
        })
        .collect()
}

/// `Partida 12, lance 23 das pretas: jogou Cxe4, o melhor era Td8; a resposta Bxe4 pune;
/// perdeu 340 · deixou peça`, e a posição na linha de baixo.
#[must_use]
pub fn relato_do_erro(erro: &ErroGrave) -> String {
    const CORES: [&str; 2] = ["das brancas", "das pretas"];
    let depois = erro.antes.com_lance(erro.jogado);
    let lance_ou_nada = |posicao: &Posicao, lance: Option<Lance>| {
        lance.map_or_else(|| "nenhum".to_owned(), |lance| em_portugues(posicao, lance))
    };
    format!(
        "Partida {}, lance {} {}: jogou {}, o melhor era {}; a resposta {} pune; perdeu {} · {}\n   {}",
        erro.partida,
        erro.antes.numero_do_lance.get(),
        CORES[erro.antes.vez.indice()],
        em_portugues(&erro.antes, erro.jogado),
        lance_ou_nada(&erro.antes, erro.melhor),
        lance_ou_nada(&depois, erro.resposta),
        erro.perda,
        erro.tipo.nome(),
        erro.antes.para_fen()
    )
}

/// `Erros graves de v18: 70 em 70 partidas · trocou mal 12 · deixou peça 40 · ...`.
#[must_use]
pub fn resumo_dos_erros(nome: &str, partidas: usize, erros: &[ErroGrave]) -> String {
    let por_tipo: Vec<String> = TIPOS
        .iter()
        .map(|&tipo| {
            let quantos = erros.iter().filter(|erro| erro.tipo == tipo).count();
            format!("{} {quantos}", tipo.nome())
        })
        .collect();
    format!(
        "Erros graves de {nome}: {} em {partidas} partidas · {}",
        erros.len(),
        por_tipo.join(" · ")
    )
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::cor::Cor;
    use crate::regua::arbitro::{Motivo, Resultado};

    type Erro = Box<dyn std::error::Error>;

    fn lances(textos: &[&str]) -> Result<Vec<Lance>, Erro> {
        Ok(textos
            .iter()
            .map(|texto| Lance::de_texto(texto))
            .collect::<Result<_, _>>()?)
    }

    // REGUA R19: o lance que captura e perde é "trocou mal"; o que deixa a peça para ser
    // capturada é "deixou peça"; o que deixa levar xeque é "levou xeque"; o resto é "outro".
    #[test]
    fn da_o_tipo_de_cada_erro() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("r3k3/8/8/3p4/8/2N5/8/4K2Q w - - 0 1")?;
        let lance = |texto: &str| Lance::de_texto(texto);

        let trocou = tipo_do_erro(&posicao, lance("c3d5")?, Some(lance("e8d7")?));
        let deixou = tipo_do_erro(&posicao, lance("c3e4")?, Some(lance("d5e4")?));
        let xeque = tipo_do_erro(&posicao, lance("c3a4")?, Some(lance("a8a1")?));
        let outro = tipo_do_erro(&posicao, lance("c3b1")?, Some(lance("e8f7")?));
        let sem_resposta = tipo_do_erro(&posicao, lance("c3b1")?, None);

        assert_eq!(trocou, Tipo::TrocouMal);
        assert_eq!(deixou, Tipo::DeixouPeca);
        assert_eq!(xeque, Tipo::LevouXeque);
        assert_eq!((outro, sem_resposta), (Tipo::Outro, Tipo::Outro));
        Ok(())
    }

    #[test]
    fn em_portugues_as_pecas_tem_as_letras_do_livro() -> Result<(), Erro> {
        let posicao = Posicao::inicial();

        assert_eq!(em_portugues(&posicao, Lance::de_texto("g1f3")?), "Cf3");
        assert_eq!(em_portugues(&posicao, Lance::de_texto("e2e4")?), "e4");
        Ok(())
    }

    /// Um juiz que dá a nota pelo número de lances e aponta sempre o mesmo lance.
    struct JuizDeMentira {
        notas: Vec<i32>,
        melhor: Lance,
    }

    impl Juiz for JuizDeMentira {
        fn nota(&mut self, lances: &[Lance]) -> io::Result<i32> {
            Ok(self.notas.get(lances.len()).copied().unwrap_or_default())
        }
    }

    impl Analista for JuizDeMentira {
        fn melhor_lance(&mut self, _lances: &[Lance]) -> io::Result<Option<Lance>> {
            Ok(Some(self.melhor))
        }
    }

    fn partida(cor_de_a: Cor) -> Result<Desfecho, Erro> {
        Ok(Desfecho {
            resultado: Resultado::Derrota,
            motivo: Motivo::XequeMate,
            cor_da_ia: cor_de_a,
            lances: lances(&[
                "e2e4", "e7e5", "g1f3", "b8c6", "f1c4", "g8f6", "f3g5", "d7d5",
            ])?,
        })
    }

    // REGUA R19: só os lances de A que perderam 300 ou mais: aqui, 3.Bc4 (perdeu 350), e não
    // 3...Cf6 nem 4...d5 (de B) nem 4.Cg5 (não perdeu).
    #[test]
    fn so_os_erros_graves_de_a() -> Result<(), Erro> {
        let mut juiz = JuizDeMentira {
            notas: vec![0, 0, 0, 0, 50, 300, -500, 0, 100],
            melhor: Lance::de_texto("d2d4")?,
        };

        let erros = erros_da_partida(5, &partida(Cor::Brancas)?, &mut juiz)?;

        assert_eq!(erros.len(), 1);
        assert_eq!(erros[0].jogado, Lance::de_texto("f1c4")?);
        assert_eq!((erros[0].partida, erros[0].perda), (5, 350));
        assert_eq!(erros[0].melhor, Some(Lance::de_texto("d2d4")?));
        Ok(())
    }

    // REGUA R19: os erros saem em ordem de partida, e a hora marcada para a procura.
    #[test]
    fn procura_em_varias_partidas_e_para_na_hora() -> Result<(), Erro> {
        let notas = vec![0, 0, 0, 0, 50, 300, -500, 0, 100];
        let melhor = Lance::de_texto("d2d4")?;
        let mut juizes = [
            JuizDeMentira {
                notas: notas.clone(),
                melhor,
            },
            JuizDeMentira { notas, melhor },
        ];
        let partidas = vec![partida(Cor::Brancas)?; 3];
        let sem_pressa = Hora {
            agora: || 0,
            parar_em: 1,
        };
        let sem_tempo = Hora {
            agora: || 0,
            parar_em: 0,
        };

        let erros = procurar_erros(&partidas, &mut juizes, sem_pressa)?;
        let nenhum = procurar_erros(&partidas, &mut juizes, sem_tempo)?;

        let numeros: Vec<usize> = erros.iter().map(|erro| erro.partida).collect();
        assert_eq!(numeros, [1, 2, 3]);
        assert_eq!(nenhum, Vec::new());
        Ok(())
    }

    // REGUA R19: o relato de cada erro e o resumo por tipo.
    #[test]
    fn relata_cada_erro_e_o_resumo() -> Result<(), Erro> {
        let antes = Posicao::de_fen("4k3/8/8/3p4/8/2N5/8/4K3 w - - 0 1")?;
        let erro = ErroGrave {
            partida: 12,
            antes,
            jogado: Lance::de_texto("c3d5")?,
            melhor: Some(Lance::de_texto("c3b5")?),
            resposta: None,
            perda: 340,
            tipo: Tipo::TrocouMal,
        };

        assert_eq!(
            relato_do_erro(&erro),
            "Partida 12, lance 1 das brancas: jogou Cxd5, o melhor era Cb5; a resposta nenhum \
             pune; perdeu 340 · trocou mal\n   4k3/8/8/3p4/8/2N5/8/4K3 w - - 0 1"
        );
        assert_eq!(
            resumo_dos_erros("v18", 70, &[erro]),
            "Erros graves de v18: 1 em 70 partidas · trocou mal 1 · deixou peça 0 · levou xeque 0 \
             · outro 0"
        );
        Ok(())
    }
}
