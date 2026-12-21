//! As versões da IA que podem ser medidas (padrão Factory): o nome → como criar o jogador.
//!
//! Cada versão nova do caderno (`docs/ENSINAMENTOS.md`) entra aqui quando é implementada.

use crate::conhecimento::apoio::AJUSTES_DA_V10;
use crate::conhecimento::aprendidos::{
    AJUSTES_DA_V17, AJUSTES_DA_V18, AJUSTES_DA_V25, PESOS_DA_V17, PESOS_DA_V18, PESOS_DA_V25,
};
use crate::conhecimento::ataque_duplo::VeOAtaqueDuplo;
use crate::conhecimento::baterias::AJUSTES_DA_V15;
use crate::conhecimento::bispo_aberto::AJUSTES_DA_V35;
use crate::conhecimento::busca_melhor::{AJUSTES_DA_V11, AJUSTES_DA_V12};
use crate::conhecimento::combinacoes::{AJUSTES_DA_V40, AJUSTES_DA_V41};
use crate::conhecimento::contar_pontos::ContadorDePontos;
use crate::conhecimento::desenvolvimento::DesenvolveAsPecas;
use crate::conhecimento::finais::AJUSTES_DA_V30;
use crate::conhecimento::guardar_peoes::AJUSTES_DA_V34;
use crate::conhecimento::mate::nao_deixa_levar_mate;
use crate::conhecimento::nota_em_bloco::AJUSTES_DA_V21;
use crate::conhecimento::nota_numa_passada::AJUSTES_DA_V24;
use crate::conhecimento::nota_rapida::AJUSTES_DA_V19;
use crate::conhecimento::nucleos::AJUSTES_DA_V14;
use crate::conhecimento::ordem_aos_poucos::AJUSTES_DA_V44;
use crate::conhecimento::pacote::EstudouOsLivros;
use crate::conhecimento::pacote_dos_finais::AJUSTES_DA_V31;
use crate::conhecimento::pensar::{
    AJUSTES_DA_V20, AJUSTES_DA_V22, AJUSTES_DA_V23, Ajustes, NaoJogaForaAVitoria, PensaMelhor,
};
use crate::conhecimento::pesos::{AJUSTES_DA_V16, PESOS_DOS_LIVROS, Pesos};
use crate::conhecimento::quatro_ajustes::AJUSTES_DA_V43;
use crate::conhecimento::rede::{AJUSTES_DA_V26, AJUSTES_DA_V27, AJUSTES_DA_V28, AJUSTES_DA_V29};
use crate::conhecimento::rede_de_novo::AJUSTES_DA_V38;
use crate::conhecimento::rei_contra_o_peao::AJUSTES_DA_V32;
use crate::conhecimento::rei_seguro::AJUSTES_DA_V13;
use crate::conhecimento::resposta::PensaNaResposta;
use crate::conhecimento::resto_dos_finais::AJUSTES_DA_V37;
use crate::conhecimento::rodada_incompleta::AJUSTES_DA_V42;
use crate::conhecimento::trocar_pecas::AJUSTES_DA_V36;
use crate::conhecimento::trocar_peoes::AJUSTES_DA_V33;
use crate::conhecimento::trocas::TrocaPecas;
use crate::jogador::{Aleatorio, Jogador};

/// Cria o jogador de uma versão, com a semente da partida.
pub type Fabrica = fn(u64) -> Box<dyn Jogador>;

/// As versões conhecidas, em ordem: a última é a mais recente.
const VERSOES: [(&str, Fabrica); 44] = [
    ("v0", v0),
    ("v1", v1),
    ("v2", v2),
    ("v3", v3),
    ("v4", v4),
    ("v5", v5),
    ("v6", v6),
    ("v7", v7),
    ("v8", v8),
    ("v9", v9),
    ("v10", v10),
    ("v11", v11),
    ("v12", v12),
    ("v13", v13),
    ("v14", v14),
    ("v15", v15),
    ("v16", v16),
    ("v17", v17),
    ("v18", v18),
    ("v19", v19),
    ("v20", v20),
    ("v21", v21),
    ("v22", v22),
    ("v23", v23),
    ("v24", v24),
    ("v25", v25),
    ("v26", v26),
    ("v27", v27),
    ("v28", v28),
    ("v29", v29),
    ("v30", v30),
    ("v31", v31),
    ("v32", v32),
    ("v33", v33),
    ("v34", v34),
    ("v35", v35),
    ("v36", v36),
    ("v37", v37),
    ("v38", v38),
    ("v40", v40),
    ("v41", v41),
    ("v42", v42),
    ("v43", v43),
    ("v44", v44),
];

/// A versão pedida pelo nome ou, sem pedido conhecido, a mais recente.
#[must_use]
pub fn versao_pedida(nome: Option<&str>) -> (&'static str, Fabrica) {
    VERSOES
        .iter()
        .find(|(versao, _)| Some(*versao) == nome)
        .copied()
        .unwrap_or_else(mais_recente)
}

/// As versões que aprendem por autojogo: os pesos da nota e o jogador de um núcleo só, para
/// caberem 4 partidas ao mesmo tempo (v16 R4 e R5).
const QUE_APRENDEM: [(&str, Pesos, Fabrica); 28] = [
    ("v16", PESOS_DOS_LIVROS, v16_com_um_nucleo),
    ("v17", PESOS_DA_V17, v17_com_um_nucleo),
    ("v18", PESOS_DA_V18, v18_com_um_nucleo),
    ("v19", PESOS_DA_V18, v19_com_um_nucleo),
    ("v20", PESOS_DA_V18, v20_com_um_nucleo),
    ("v21", PESOS_DA_V18, v21_com_um_nucleo),
    ("v22", PESOS_DA_V18, v22_com_um_nucleo),
    ("v23", PESOS_DA_V18, v23_com_um_nucleo),
    ("v24", PESOS_DA_V18, v24_com_um_nucleo),
    ("v25", PESOS_DA_V25, v25_com_um_nucleo),
    ("v26", PESOS_DA_V25, v26_com_um_nucleo),
    ("v27", PESOS_DA_V25, v27_com_um_nucleo),
    ("v28", PESOS_DA_V25, v28_com_um_nucleo),
    ("v29", PESOS_DA_V25, v29_com_um_nucleo),
    ("v30", PESOS_DA_V25, v30_com_um_nucleo),
    ("v31", PESOS_DA_V25, v31_com_um_nucleo),
    ("v32", PESOS_DA_V25, v32_com_um_nucleo),
    ("v33", PESOS_DA_V25, v33_com_um_nucleo),
    ("v34", PESOS_DA_V25, v34_com_um_nucleo),
    ("v35", PESOS_DA_V25, v35_com_um_nucleo),
    ("v36", PESOS_DA_V25, v36_com_um_nucleo),
    ("v37", PESOS_DA_V25, v37_com_um_nucleo),
    ("v38", PESOS_DA_V25, v38_com_um_nucleo),
    ("v40", PESOS_DA_V25, v40_com_um_nucleo),
    ("v41", PESOS_DA_V25, v41_com_um_nucleo),
    ("v42", PESOS_DA_V25, v42_com_um_nucleo),
    ("v43", PESOS_DA_V25, v43_com_um_nucleo),
    ("v44", PESOS_DA_V25, v44_com_um_nucleo),
];

/// A versão que aprende, se for uma delas.
fn que_aprende(nome: &str) -> Option<&'static (&'static str, Pesos, Fabrica)> {
    QUE_APRENDEM.iter().find(|(versao, _, _)| *versao == nome)
}

/// Os pesos da versão, se a nota dela for a das características (v16 R5).
#[must_use]
pub fn pesos_da_versao(nome: &str) -> Option<Pesos> {
    que_aprende(nome).map(|&(_, pesos, _)| pesos)
}

/// O jogador da versão no autojogo, com um núcleo só (v16 R4).
#[must_use]
pub fn fabrica_do_autojogo(nome: &str) -> Option<Fabrica> {
    que_aprende(nome).map(|&(_, _, fabrica)| fabrica)
}

/// As versões de vários núcleos que não aprendem, com um núcleo só (REGUA R20).
const DE_UM_NUCLEO: [(&str, Fabrica); 2] = [("v14", v14_com_um_nucleo), ("v15", v15_com_um_nucleo)];

/// O jogador da versão com um núcleo só, para o duelo rápido (REGUA R20): o do autojogo, o
/// das versões de vários núcleos que não aprendem ou, até a v13, que já usam um, o de sempre.
#[must_use]
pub fn fabrica_de_um_nucleo(nome: &str) -> Option<Fabrica> {
    fabrica_do_autojogo(nome)
        .or_else(|| {
            DE_UM_NUCLEO
                .iter()
                .find(|(versao, _)| *versao == nome)
                .map(|&(_, fabrica)| fabrica)
        })
        .or_else(|| fabrica_da_versao(nome))
}

/// A v14 com um núcleo só, para o duelo rápido.
fn v14_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V14
        },
    ))
}

/// A v15 com um núcleo só, para o duelo rápido.
fn v15_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V15
        },
    ))
}

/// A v24 com um núcleo só, para o autojogo.
fn v24_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V24
        },
    ))
}

/// A v25 com um núcleo, para o autojogo e o duelo rápido (v25 R2).
fn v25_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V25
        },
    ))
}

/// A v26 com um núcleo, para o autojogo e o duelo rápido (v26 R6).
fn v26_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V26
        },
    ))
}

/// A v27 com um núcleo, para o autojogo e o duelo rápido (v27 R3).
fn v27_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V27
        },
    ))
}

/// A v28 com um núcleo, para o autojogo e o duelo rápido (v28 R2).
fn v28_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V28
        },
    ))
}

/// A v29 com um núcleo, para o autojogo e o duelo rápido (v29 R4).
fn v29_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V29
        },
    ))
}

/// A v30 com um núcleo, para o autojogo e o duelo rápido (v30 R4).
fn v30_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V30
        },
    ))
}

/// A v31 com um núcleo, para o autojogo e o duelo rápido (v31 R5).
fn v31_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V31
        },
    ))
}

/// A v32 com um núcleo, para o autojogo e o duelo rápido (v32 R2).
fn v32_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V32
        },
    ))
}

/// A v33 com um núcleo, para o autojogo e o duelo rápido (v33 R2).
fn v33_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V33
        },
    ))
}

/// A v23 com um núcleo só, para o autojogo.
fn v23_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V23
        },
    ))
}

/// A v22 com um núcleo só, para o autojogo.
fn v22_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V22
        },
    ))
}

/// A v21 com um núcleo só, para o autojogo.
fn v21_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V21
        },
    ))
}

/// A v20 com um núcleo só, para o autojogo.
fn v20_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V20
        },
    ))
}

/// A v19 com um núcleo só, para o autojogo.
fn v19_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V19
        },
    ))
}

/// A v18 com um núcleo só, para o autojogo.
fn v18_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V18
        },
    ))
}

/// A v17 com um núcleo só, para o autojogo.
fn v17_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V17
        },
    ))
}

/// A v16 com um núcleo só, para o autojogo.
fn v16_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V16
        },
    ))
}

/// A v0: só as regras, sorteia um lance legal (ficha no caderno).
fn v0(semente: u64) -> Box<dyn Jogador> {
    Box::new(Aleatorio::com_semente(semente))
}

/// A v1: valor das peças e contar os pontos (ficha no caderno).
fn v1(semente: u64) -> Box<dyn Jogador> {
    Box::new(ContadorDePontos::com_semente(semente))
}

/// A v2: pensar na resposta do adversário (ficha no caderno).
fn v2(semente: u64) -> Box<dyn Jogador> {
    Box::new(PensaNaResposta::com_semente(semente))
}

/// A v3: nenhum material vale o mate (ficha no caderno).
fn v3(semente: u64) -> Box<dyn Jogador> {
    Box::new(nao_deixa_levar_mate(semente))
}

/// A v4: desenvolver as peças (ficha no caderno).
fn v4(semente: u64) -> Box<dyn Jogador> {
    Box::new(DesenvolveAsPecas::com_semente(semente))
}

/// A v5: o ataque duplo, olhando 4 meios-lances (ficha no caderno).
fn v5(semente: u64) -> Box<dyn Jogador> {
    Box::new(VeOAtaqueDuplo::com_semente(semente))
}

/// A v6: à frente em material, trocar peças (ficha no caderno).
fn v6(semente: u64) -> Box<dyn Jogador> {
    Box::new(TrocaPecas::com_semente(semente))
}

/// A v7: o pacote dos três livros (ficha no caderno, decisão 0015).
fn v7(semente: u64) -> Box<dyn Jogador> {
    Box::new(EstudouOsLivros::com_semente(semente))
}

/// A v8: pensar melhor, com a nota da v7 (ficha no caderno).
fn v8(semente: u64) -> Box<dyn Jogador> {
    Box::new(PensaMelhor::com_semente(semente))
}

/// A v9: não jogar fora a vitória (ficha no caderno).
fn v9(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_semente(semente))
}

/// A v10: o resto dos livros (ficha no caderno).
fn v10(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V10))
}

/// A v11: pensar pelo relógio e buscar melhor (ficha no caderno).
fn v11(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V11))
}

/// A v12: não passar a vez perto do horizonte (ficha no caderno).
fn v12(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V12))
}

/// A v13: o rei sem proteção (ficha no caderno).
fn v13(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V13))
}

/// A v14: pensar com os quatro núcleos (ficha no caderno).
fn v14(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V14))
}

/// A v15: as torres ativas e as baterias (ficha no caderno).
fn v15(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V15))
}

/// A v16: os pesos que a experiência ajusta (ficha no caderno).
fn v16(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V16))
}

/// A v17: os primeiros pesos aprendidos (ficha no caderno).
fn v17(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V17))
}

/// A v18: os pesos aprendidos, com o material do livro (ficha no caderno).
fn v18(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V18))
}

/// A v19: a nota rápida (ficha no caderno).
fn v19(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V19))
}

/// A v20: a geração rápida (ficha no caderno).
fn v20(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V20))
}

/// A v21: a nota em bloco (ficha no caderno).
fn v21(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V21))
}

/// A v22: a chave rápida e as notas guardadas (ficha no caderno).
fn v22(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V22))
}

/// A v23: os lances conferidos sem jogar e ordenados de uma vez (ficha no caderno).
fn v23(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V23))
}

/// A v24: a nota numa passada (ficha no caderno).
fn v24(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V24))
}

/// A v25: a v24 com os pesos aprendidos no autojogo dela (v25 R2).
fn v25(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V25))
}

/// A v26: a v25 com a nota corrigida pela rede pequena (v26 R6).
fn v26(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V26))
}

/// A v27: a v25 com a nota corrigida pela rede com freio (v27 R3).
fn v27(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V27))
}

/// A v28: a v27 com o freio mais curto (v28 R2).
fn v28(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V28))
}

/// A v29: a v28 que guarda a sequência esperada enquanto pensa (v29 R4).
fn v29(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V29))
}

/// A v30: a v29 que sabe que, no final, a torre vai atrás do peão passado (v30 R4).
fn v30(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V30))
}

/// A v31: a v30 com o pacote dos finais (o mate básico, o rei e o peão) (v31 R5).
fn v31(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V31))
}

/// A v32: a v31 que leva o rei na direção do peão passado dele (v32 R2).
fn v32(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V32))
}

/// A v33: a v32 que, à frente em material, guarda os peões (v33 R2).
fn v33(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V33))
}

/// A versão mais recente (a que joga no jogo): o nome e como criar o jogador.
#[must_use]
pub const fn mais_recente() -> (&'static str, Fabrica) {
    VERSOES[VERSOES.len() - 1]
}

/// Como criar o jogador da versão, se ela existir.
#[must_use]
pub fn fabrica_da_versao(versao: &str) -> Option<Fabrica> {
    VERSOES
        .iter()
        .find(|(nome, _)| *nome == versao)
        .map(|&(_, fabrica)| fabrica)
}

/// Os nomes das versões conhecidas, separados por vírgula (para as mensagens de erro).
#[must_use]
pub fn versoes_conhecidas() -> String {
    VERSOES
        .iter()
        .map(|(nome, _)| *nome)
        .collect::<Vec<_>>()
        .join(", ")
}

/// A v34 com um núcleo, para o autojogo e o duelo rápido.
fn v34_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V34
        },
    ))
}

/// A v34: a v32 que, no final de verdade, guarda os peões quando está à frente (v34 R3).
fn v34(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V34))
}

/// A v35 com um núcleo, para o autojogo e o duelo rápido.
fn v35_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V35
        },
    ))
}

/// A v35: a v34 em que, no final de verdade, o bispo cresce quando os peões saem (v35 R2).
fn v35(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V35))
}

/// A v36 com um núcleo, para o autojogo e o duelo rápido.
fn v36_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V36
        },
    ))
}

/// A v36: com material a mais, trocar peças.
fn v36(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V36))
}

/// A v37 com um núcleo, para o autojogo e o duelo rápido.
fn v37_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V37
        },
    ))
}

/// A v37: o resto do livro de finais, em pacote.
fn v37(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V37))
}

/// A v38 com um núcleo, para o autojogo e o duelo rápido.
fn v38_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V38
        },
    ))
}

/// A v38: a rede treinada de novo, com freio de 75.
fn v38(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V38))
}

/// A v40 com um núcleo, para o autojogo e o duelo rápido.
fn v40_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V40
        },
    ))
}

/// A v40: o livro de combinações, em pacote (a v39 não entrou).
fn v40(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V40))
}

/// A v41 com um núcleo, para o autojogo e o duelo rápido.
fn v41_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V41
        },
    ))
}

/// A v41: as combinações que os dados confirmaram.
fn v41(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V41))
}

/// A v42 com um núcleo, para o autojogo e o duelo rápido.
fn v42_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V42
        },
    ))
}

/// A v42: a rodada incompleta aproveitada.
fn v42(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V42))
}

/// A v43 com um núcleo, para o autojogo e o duelo rápido.
fn v43_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V43
        },
    ))
}

/// A v43: quatro ajustes da busca (pacote).
fn v43(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V43))
}

/// A v44 com um núcleo, para o autojogo e o duelo rápido.
fn v44_com_um_nucleo(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(
        semente,
        Ajustes {
            nucleos: 1,
            ..AJUSTES_DA_V44
        },
    ))
}

/// A v44: a ordem escolhida aos poucos.
fn v44(semente: u64) -> Box<dyn Jogador> {
    Box::new(NaoJogaForaAVitoria::com_ajustes(semente, AJUSTES_DA_V44))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::aprendidos::nota_da_v25;
    use crate::conhecimento::bispo_aberto::nota_da_v35;
    use crate::conhecimento::capturas::ordem_da_captura;
    use crate::conhecimento::combinacoes::{nota_da_v40, nota_da_v41};
    use crate::conhecimento::finais::nota_da_v30;
    use crate::conhecimento::guardar_peoes::nota_da_v34;
    use crate::conhecimento::nota_numa_passada::nota_da_v24;
    use crate::conhecimento::pacote_dos_finais::nota_da_v31;
    use crate::conhecimento::pensar::{LUGARES_DAS_NOTAS, ORDEM_DE_UMA_VEZ};
    use crate::conhecimento::rede::{nota_da_v26, nota_da_v27, nota_da_v28};
    use crate::conhecimento::rede_de_novo::nota_da_v38;
    use crate::conhecimento::rei_contra_o_peao::nota_da_v32;
    use crate::conhecimento::resposta::Avaliacao;
    use crate::conhecimento::resto_dos_finais::nota_da_v37;
    use crate::conhecimento::trocar_pecas::nota_da_v36;
    use crate::conhecimento::trocar_peoes::nota_da_v33;
    use crate::regras::cor::Cor;
    use crate::regras::posicao::Posicao;
    use std::cmp::Reverse;

    #[test]
    fn a_v0_e_o_jogador_aleatorio() {
        let fabrica = fabrica_da_versao("v0");

        let lance = fabrica.and_then(|criar| criar(3).escolher(&Posicao::inicial()));

        assert_eq!(
            lance,
            crate::jogador::Aleatorio::com_semente(3).escolher(&Posicao::inicial())
        );
    }

    #[test]
    fn a_v1_e_o_contador_de_pontos() {
        let fabrica = fabrica_da_versao("v1");

        let comentario = fabrica.and_then(|criar| criar(3).comentar(&Posicao::inicial()));

        assert_eq!(
            comentario,
            Some("Material: eu 39 × 39 adversário (saldo 0)".to_owned())
        );
    }

    #[test]
    fn versao_desconhecida_nao_tem_fabrica() {
        assert!(fabrica_da_versao("v99").is_none());
    }

    #[test]
    fn sem_pedido_conhecido_joga_a_mais_recente() {
        assert_eq!(versao_pedida(Some("v3")).0, "v3");
        assert_eq!(versao_pedida(Some("v99")).0, mais_recente().0);
        assert_eq!(versao_pedida(None).0, mais_recente().0);
    }

    #[test]
    fn lista_as_versoes_conhecidas() {
        assert_eq!(
            versoes_conhecidas(),
            "v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v40, v41, v42, v43, v44"
        );
    }

    #[test]
    fn a_v2_pensa_na_resposta_do_adversario() {
        let fabrica = fabrica_da_versao("v2");

        let comentario = fabrica.and_then(|criar| criar(3).comentar(&Posicao::inicial()));

        assert!(comentario.is_some_and(|texto| texto.starts_with("Espero: ")));
    }

    #[test]
    fn a_v3_nao_deixa_levar_mate() -> Result<(), crate::regras::fen::ErroDeFen> {
        // Depois de 1.f3 e5, g4 permitiria o mate do louco.
        let posicao =
            Posicao::de_fen("rnbqkbnr/pppp1ppp/8/4p3/8/5P2/PPPPP1PP/RNBQKBNR w KQkq e6 0 2")?;
        let g4 = crate::regras::lance::Lance::de_texto("g2g4").ok();

        let escolhas: Vec<_> = (0..20)
            .filter_map(|semente| fabrica_da_versao("v3").map(|criar| criar(semente)))
            .map(|mut jogador| jogador.escolher(&posicao))
            .collect();

        assert_eq!(escolhas.len(), 20);
        assert!(escolhas.iter().all(|escolha| *escolha != g4));
        Ok(())
    }

    #[test]
    fn a_v4_desenvolve_as_pecas() {
        let fabrica = fabrica_da_versao("v4");

        let comentario = fabrica.and_then(|criar| criar(3).comentar(&Posicao::inicial()));

        assert!(
            comentario.is_some_and(|texto| texto.ends_with("Desenvolvidas: eu 0 × 0 adversário"))
        );
    }

    #[test]
    fn a_v5_ve_o_ataque_duplo() -> Result<(), crate::regras::fen::ErroDeFen> {
        // Diagrama 10 de Táticas (p. 27): o garfo Cc7+ ganha a torre.
        let posicao = Posicao::de_fen("r3k3/5ppp/5n2/1N6/8/8/5PPP/5RK1 w - - 0 1")?;
        let garfo = crate::regras::lance::Lance::de_texto("b5c7").ok();

        let escolha = fabrica_da_versao("v5").and_then(|criar| criar(3).escolher(&posicao));

        assert_eq!(escolha, garfo);
        Ok(())
    }

    #[test]
    fn a_v6_troca_pecas_quando_esta_a_frente() -> Result<(), crate::regras::fen::ErroDeFen> {
        // As brancas, com um peão a mais, acabaram de jogar.
        let a_frente = Posicao::de_fen("4k3/8/8/8/8/8/P7/4K3 b - - 0 1")?;

        let comentario = fabrica_da_versao("v6").and_then(|criar| criar(3).comentar(&a_frente));

        assert!(comentario.is_some_and(|texto| texto.ends_with("À frente: busco trocas")));
        Ok(())
    }

    #[test]
    fn a_v7_e_o_pacote_dos_livros() -> Result<(), crate::regras::fen::ErroDeFen> {
        // As brancas acabaram de dar mate com a dama.
        let mate = Posicao::de_fen("Q6k/8/6K1/8/8/8/8/8 b - - 0 1")?;

        let comentario = fabrica_da_versao("v7").and_then(|criar| criar(3).comentar(&mate));

        assert!(comentario.is_some_and(|texto| texto.ends_with("Nota: mate a favor")));
        Ok(())
    }

    #[test]
    fn a_v8_conta_ate_onde_olhou() -> Result<(), crate::regras::fen::ErroDeFen> {
        let mate = Posicao::de_fen("Q6k/8/6K1/8/8/8/8/8 b - - 0 1")?;

        let comentario = fabrica_da_versao("v8").and_then(|criar| criar(3).comentar(&mate));

        assert!(comentario.is_some_and(|texto| texto.contains(" · Olhei ")));
        Ok(())
    }

    #[test]
    fn a_v9_e_a_v10_contam_a_sequencia_da_busca() -> Result<(), crate::regras::fen::ErroDeFen> {
        let mate = Posicao::de_fen("Q6k/8/6K1/8/8/8/8/8 b - - 0 1")?;
        let comentario =
            |versao| fabrica_da_versao(versao).and_then(|criar| criar(3).comentar(&mate));

        assert!(comentario("v9").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v10").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v11").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v12").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v13").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v14").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v15").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v16").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v17").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v18").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v19").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v20").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v22").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v21").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v23").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v24").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v25").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        assert!(comentario("v26").is_some_and(|texto| texto.starts_with("Xeque-mate")));
        Ok(())
    }

    // v16 R5: só as versões com a nota de características têm pesos ajustáveis.
    #[test]
    fn so_a_v16_em_diante_tem_pesos() {
        assert_eq!(pesos_da_versao("v16"), Some(PESOS_DOS_LIVROS));
        assert_eq!(pesos_da_versao("v17"), Some(PESOS_DA_V17));
        assert_eq!(pesos_da_versao("v18"), Some(PESOS_DA_V18));
        assert_eq!(pesos_da_versao("v19"), Some(PESOS_DA_V18));
        assert_eq!(pesos_da_versao("v20"), Some(PESOS_DA_V18));
        assert_eq!(pesos_da_versao("v21"), Some(PESOS_DA_V18));
        assert_eq!(pesos_da_versao("v22"), Some(PESOS_DA_V18));
        assert_eq!(pesos_da_versao("v23"), Some(PESOS_DA_V18));
        assert_eq!(pesos_da_versao("v24"), Some(PESOS_DA_V18));
        assert_eq!(pesos_da_versao("v25"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v26"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v27"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v28"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v29"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v30"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v31"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v32"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v33"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v34"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v35"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v36"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v37"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v38"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v40"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v41"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v42"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v43"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v44"), Some(PESOS_DA_V25));
        assert_eq!(pesos_da_versao("v15"), None);
    }

    // v16 R4: no autojogo, a versão joga com um núcleo só, para caberem 4 partidas ao mesmo tempo.
    #[test]
    fn no_autojogo_a_versao_usa_um_nucleo() {
        let nucleos: Vec<Option<usize>> = [
            "v16", "v17", "v18", "v19", "v20", "v21", "v22", "v23", "v24", "v25", "v26", "v27",
            "v28", "v29", "v30", "v31", "v32", "v33", "v34", "v35", "v36", "v37", "v38", "v40",
            "v41", "v42", "v43", "v44",
        ]
        .iter()
        .map(|nome| fabrica_do_autojogo(nome).map(|criar| criar(0).nucleos()))
        .collect();

        assert_eq!(nucleos, [Some(1); 28]);
        assert!(fabrica_do_autojogo("v15").is_none());
    }

    // REGUA R20: no duelo rápido, toda versão joga com um núcleo só, para caberem 8 partidas ao
    // mesmo tempo.
    #[test]
    fn toda_versao_tem_a_forma_de_um_nucleo() {
        let nucleos: Vec<Option<usize>> = VERSOES
            .iter()
            .map(|(nome, _)| fabrica_de_um_nucleo(nome).map(|criar| criar(0).nucleos()))
            .collect();

        assert_eq!(nucleos, vec![Some(1); VERSOES.len()]);
        assert!(fabrica_de_um_nucleo("v99").is_none());
    }

    #[test]
    fn a_mais_recente_e_a_ultima_do_caderno() {
        let (nome, _) = mais_recente();

        assert_eq!(nome, "v44");
    }

    // v20 R4: a v20 é a v19 com a geração rápida: mesma busca, mesma nota e mesmos pesos.
    #[test]
    fn a_v20_e_a_v19_com_a_geracao_rapida() -> Result<(), crate::regras::fen::ErroDeFen> {
        let [v20, v19] = [AJUSTES_DA_V20, AJUSTES_DA_V19];
        let kiwipete = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
        let posicoes = [Posicao::inicial(), Posicao::de_fen(kiwipete)?];
        let notas =
            |ajustes: Ajustes| posicoes.map(|posicao| (ajustes.avaliacao)(&posicao, posicao.vez));
        let busca = |ajustes: Ajustes| {
            (
                ajustes.orcamento,
                ajustes.rodadas,
                ajustes.nucleos,
                ajustes.tabela_funda,
            )
        };

        assert_eq!(notas(v20), notas(v19));
        assert_eq!(busca(v20), busca(v19));
        Ok(())
    }

    // v21 R3: a v21 é a v20 com a nota em bloco: mesma busca, mesma geração e a mesma nota.
    #[test]
    fn a_v21_e_a_v20_com_a_nota_em_bloco() -> Result<(), crate::regras::fen::ErroDeFen> {
        let [v21, v20] = [AJUSTES_DA_V21, AJUSTES_DA_V20];
        let kiwipete = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
        let posicao = Posicao::de_fen(kiwipete)?;
        let notas = |ajustes: Ajustes| (ajustes.avaliacao)(&posicao, posicao.vez);
        let busca = |ajustes: Ajustes| {
            (
                ajustes.orcamento,
                ajustes.rodadas,
                ajustes.nucleos,
                (ajustes.geracao.lances)(&posicao).len(),
            )
        };

        assert_eq!(notas(v21), notas(v20));
        assert_eq!(busca(v21), busca(v20));
        Ok(())
    }

    // v22 R4: a v22 é a v21 com a chave rápida e as notas guardadas; a v21 não guarda.
    #[test]
    fn a_v22_e_a_v21_com_a_chave_rapida_e_as_notas_guardadas()
    -> Result<(), crate::regras::fen::ErroDeFen> {
        let [v22, v21] = [AJUSTES_DA_V22, AJUSTES_DA_V21];
        let kiwipete = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
        let posicao = Posicao::de_fen(kiwipete)?;
        let igual = |ajustes: Ajustes| {
            (
                (ajustes.avaliacao)(&posicao, posicao.vez),
                (ajustes.geracao.chave)(&posicao),
                (ajustes.geracao.lances)(&posicao).len(),
                ajustes.orcamento,
                ajustes.nucleos,
            )
        };

        assert_eq!(igual(v22), igual(v21));
        assert_eq!(
            (v22.notas_guardadas, v21.notas_guardadas),
            (LUGARES_DAS_NOTAS, 0)
        );
        Ok(())
    }

    // v23 R4: a v23 é a v22 com a geração conferida e a ordem de uma vez; a v22 continua com a
    // geração rápida e as duas ordenações.
    #[test]
    fn a_v23_e_a_v22_com_os_lances_conferidos_e_ordenados_de_uma_vez()
    -> Result<(), crate::regras::fen::ErroDeFen> {
        let [v23, v22] = [AJUSTES_DA_V23, AJUSTES_DA_V22];
        let kiwipete = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
        let posicao = Posicao::de_fen(kiwipete)?;
        let lance = (v22.geracao.lances)(&posicao)[0];
        let igual = |ajustes: Ajustes| {
            (
                (ajustes.avaliacao)(&posicao, posicao.vez),
                (ajustes.geracao.chave)(&posicao),
                (ajustes.geracao.lances)(&posicao),
                (ajustes.geracao.capturas)(&posicao),
                ajustes.orcamento,
                ajustes.nucleos,
                ajustes.notas_guardadas,
            )
        };
        let funcoes = |ajustes: Ajustes| {
            (
                std::ptr::fn_addr_eq(
                    ajustes.geracao.lances,
                    Posicao::lances_conferidos as fn(&Posicao) -> Vec<_>,
                ),
                std::ptr::fn_addr_eq(ajustes.ordem.antes, ORDEM_DE_UMA_VEZ.antes),
                (ajustes.ordem.desempate)(&posicao, lance),
            )
        };

        assert_eq!(igual(v23), igual(v22));
        assert_eq!(
            funcoes(v23),
            (true, true, ordem_da_captura(&posicao, lance))
        );
        assert_eq!(funcoes(v22), (false, false, (Reverse(0), 0)));
        Ok(())
    }

    // v24 R3: a v24 é a v23 com a nota numa passada; a v23 continua com a nota em bloco.
    #[test]
    fn a_v24_e_a_v23_com_a_nota_numa_passada() -> Result<(), crate::regras::fen::ErroDeFen> {
        let [v24, v23] = [AJUSTES_DA_V24, AJUSTES_DA_V23];
        let kiwipete = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
        let posicao = Posicao::de_fen(kiwipete)?;
        let igual = |ajustes: Ajustes| {
            (
                (ajustes.avaliacao)(&posicao, posicao.vez),
                (ajustes.geracao.chave)(&posicao),
                (ajustes.geracao.lances)(&posicao),
                (ajustes.geracao.capturas)(&posicao),
                std::ptr::fn_addr_eq(ajustes.ordem.antes, ORDEM_DE_UMA_VEZ.antes),
                ajustes.orcamento,
                ajustes.nucleos,
                ajustes.notas_guardadas,
            )
        };
        let numa_passada =
            |ajustes: Ajustes| std::ptr::fn_addr_eq(ajustes.avaliacao, nota_da_v24 as Avaliacao);

        assert_eq!(igual(v24), igual(v23));
        assert_eq!([numa_passada(v24), numa_passada(v23)], [true, false]);
        Ok(())
    }

    // v25 R2: a v25 é a v24 com os pesos aprendidos, e aprende a partir deles.
    #[test]
    fn a_v25_e_a_v24_com_os_pesos_aprendidos() -> Result<(), crate::regras::fen::ErroDeFen> {
        let [v25, v24] = [AJUSTES_DA_V25, AJUSTES_DA_V24];
        let kiwipete = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
        let posicao = Posicao::de_fen(kiwipete)?;
        let igual = |ajustes: Ajustes| {
            (
                (ajustes.geracao.chave)(&posicao),
                (ajustes.geracao.lances)(&posicao),
                (ajustes.geracao.capturas)(&posicao),
                std::ptr::fn_addr_eq(ajustes.ordem.antes, ORDEM_DE_UMA_VEZ.antes),
                ajustes.orcamento,
                ajustes.nucleos,
                ajustes.notas_guardadas,
            )
        };
        let aprendida =
            |ajustes: Ajustes| std::ptr::fn_addr_eq(ajustes.avaliacao, nota_da_v25 as Avaliacao);

        assert_eq!(igual(v25), igual(v24));
        assert_eq!([aprendida(v25), aprendida(v24)], [true, false]);
        assert_eq!(pesos_da_versao("v25"), Some(PESOS_DA_V25));
        Ok(())
    }

    // v26 R6: a v26 é a v25 com a rede, e o autojogo dela parte dos pesos da v25.
    #[test]
    fn a_v26_e_a_v25_com_a_rede() -> Result<(), crate::regras::fen::ErroDeFen> {
        let [v26, v25] = [AJUSTES_DA_V26, AJUSTES_DA_V25];
        let kiwipete = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
        let posicao = Posicao::de_fen(kiwipete)?;
        let igual = |ajustes: Ajustes| {
            (
                (ajustes.geracao.chave)(&posicao),
                (ajustes.geracao.lances)(&posicao),
                (ajustes.geracao.capturas)(&posicao),
                std::ptr::fn_addr_eq(ajustes.ordem.antes, ORDEM_DE_UMA_VEZ.antes),
                ajustes.orcamento,
                ajustes.nucleos,
                ajustes.notas_guardadas,
            )
        };
        let com_a_rede =
            |ajustes: Ajustes| std::ptr::fn_addr_eq(ajustes.avaliacao, nota_da_v26 as Avaliacao);

        assert_eq!(igual(v26), igual(v25));
        assert_eq!([com_a_rede(v26), com_a_rede(v25)], [true, false]);
        assert_eq!(pesos_da_versao("v26"), Some(PESOS_DA_V25));
        Ok(())
    }

    // v27 R3: a v27 é a v25 com a rede com freio, e o autojogo dela parte dos pesos da v25.
    #[test]
    fn a_v27_e_a_v25_com_a_rede_com_freio() -> Result<(), crate::regras::fen::ErroDeFen> {
        let [v27, v25] = [AJUSTES_DA_V27, AJUSTES_DA_V25];
        let kiwipete = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
        let posicao = Posicao::de_fen(kiwipete)?;
        let igual = |ajustes: Ajustes| {
            (
                (ajustes.geracao.chave)(&posicao),
                (ajustes.geracao.lances)(&posicao),
                (ajustes.geracao.capturas)(&posicao),
                std::ptr::fn_addr_eq(ajustes.ordem.antes, ORDEM_DE_UMA_VEZ.antes),
                ajustes.orcamento,
                ajustes.nucleos,
                ajustes.notas_guardadas,
            )
        };
        let com_freio =
            |ajustes: Ajustes| std::ptr::fn_addr_eq(ajustes.avaliacao, nota_da_v27 as Avaliacao);

        assert_eq!(igual(v27), igual(v25));
        assert_eq!([com_freio(v27), com_freio(v25)], [true, false]);
        assert_eq!(
            fabrica_da_versao("v27").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
        Ok(())
    }

    // v28 R2: a v28 é a v27 com o freio mais curto: tudo igual, menos a nota.
    #[test]
    fn a_v28_e_a_v27_com_o_freio_mais_curto() -> Result<(), crate::regras::fen::ErroDeFen> {
        let [v28, v27] = [AJUSTES_DA_V28, AJUSTES_DA_V27];
        let kiwipete = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
        let posicao = Posicao::de_fen(kiwipete)?;
        let igual = |ajustes: Ajustes| {
            (
                (ajustes.geracao.chave)(&posicao),
                (ajustes.geracao.lances)(&posicao),
                (ajustes.geracao.capturas)(&posicao),
                std::ptr::fn_addr_eq(ajustes.ordem.antes, ORDEM_DE_UMA_VEZ.antes),
                ajustes.orcamento,
                ajustes.nucleos,
                ajustes.notas_guardadas,
            )
        };
        let freio_curto =
            |ajustes: Ajustes| std::ptr::fn_addr_eq(ajustes.avaliacao, nota_da_v28 as Avaliacao);

        assert_eq!(igual(v28), igual(v27));
        assert_eq!([freio_curto(v28), freio_curto(v27)], [true, false]);
        assert_eq!(
            fabrica_da_versao("v28").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
        Ok(())
    }

    // v29 R4: a v29 é a v28 que guarda a sequência: a mesma nota e a mesma busca; só ela e as
    // seguintes guardam a sequência.
    #[test]
    fn a_v29_e_a_v28_com_a_sequencia_guardada() {
        let [v29, v28] = [AJUSTES_DA_V29, AJUSTES_DA_V28];

        assert!(std::ptr::fn_addr_eq(v29.avaliacao, v28.avaliacao));
        assert_eq!(
            (v29.orcamento, v29.nucleos, v29.notas_guardadas),
            (v28.orcamento, v28.nucleos, v28.notas_guardadas)
        );
        assert_eq!(
            [v29.sequencia_guardada, v28.sequencia_guardada],
            [true, false]
        );
        assert_eq!(
            fabrica_da_versao("v29").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
    }

    // v30 R4: a v30 é a v29 com a nota da torre atrás do peão passado: a mesma busca, a mesma
    // sequência guardada; só a nota muda.
    #[test]
    fn a_v30_e_a_v29_com_a_torre_atras_do_peao_passado() {
        let [v30, v29] = [AJUSTES_DA_V30, AJUSTES_DA_V29];

        assert!(std::ptr::fn_addr_eq(
            v30.avaliacao,
            nota_da_v30 as fn(&Posicao, Cor) -> i32
        ));
        assert_eq!(
            (
                v30.orcamento,
                v30.nucleos,
                v30.notas_guardadas,
                v30.sequencia_guardada
            ),
            (
                v29.orcamento,
                v29.nucleos,
                v29.notas_guardadas,
                v29.sequencia_guardada
            )
        );
        assert_eq!(
            fabrica_da_versao("v30").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
    }

    // v31 R5: a v31 é a v30 com a nota do pacote dos finais: a mesma busca; só a nota muda.
    #[test]
    fn a_v31_e_a_v30_com_o_pacote_dos_finais() {
        let [v31, v30] = [AJUSTES_DA_V31, AJUSTES_DA_V30];

        assert!(std::ptr::fn_addr_eq(
            v31.avaliacao,
            nota_da_v31 as fn(&Posicao, Cor) -> i32
        ));
        assert_eq!(
            (
                v31.orcamento,
                v31.nucleos,
                v31.notas_guardadas,
                v31.sequencia_guardada
            ),
            (
                v30.orcamento,
                v30.nucleos,
                v30.notas_guardadas,
                v30.sequencia_guardada
            )
        );
        assert_eq!(
            fabrica_da_versao("v31").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
    }

    // v32 R2: a v32 é a v31 com a nota do rei contra o peão: a mesma busca; só a nota muda.
    #[test]
    fn a_v32_e_a_v31_com_o_rei_contra_o_peao() {
        let [v32, v31] = [AJUSTES_DA_V32, AJUSTES_DA_V31];

        assert!(std::ptr::fn_addr_eq(
            v32.avaliacao,
            nota_da_v32 as fn(&Posicao, Cor) -> i32
        ));
        assert_eq!(
            (
                v32.orcamento,
                v32.nucleos,
                v32.notas_guardadas,
                v32.sequencia_guardada
            ),
            (
                v31.orcamento,
                v31.nucleos,
                v31.notas_guardadas,
                v31.sequencia_guardada
            )
        );
        assert_eq!(
            fabrica_da_versao("v32").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
    }

    // v33 R2: a v33 é a v32 com a nota dos peões para quem está à frente: só a nota muda.
    #[test]
    fn a_v33_e_a_v32_com_os_peoes() {
        let [v33, v32] = [AJUSTES_DA_V33, AJUSTES_DA_V32];

        assert!(std::ptr::fn_addr_eq(
            v33.avaliacao,
            nota_da_v33 as fn(&Posicao, Cor) -> i32
        ));
        assert_eq!(
            (
                v33.orcamento,
                v33.nucleos,
                v33.notas_guardadas,
                v33.sequencia_guardada
            ),
            (
                v32.orcamento,
                v32.nucleos,
                v32.notas_guardadas,
                v32.sequencia_guardada
            )
        );
        assert_eq!(
            fabrica_da_versao("v33").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
    }

    // v34 R3: a v34 é a v32 com os peões guardados no final de verdade: a mesma busca; só a
    // nota muda.
    #[test]
    fn a_v34_e_a_v32_com_os_peoes_guardados() {
        let [nova, base] = [AJUSTES_DA_V34, AJUSTES_DA_V32];

        assert!(std::ptr::fn_addr_eq(
            nova.avaliacao,
            nota_da_v34 as fn(&Posicao, Cor) -> i32
        ));
        assert_eq!(
            (
                nova.orcamento,
                nova.nucleos,
                nova.notas_guardadas,
                nova.sequencia_guardada
            ),
            (
                base.orcamento,
                base.nucleos,
                base.notas_guardadas,
                base.sequencia_guardada
            )
        );
        assert_eq!(
            fabrica_da_versao("v34").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
    }

    // v35 R2: a v35 é a v34 com o bispo aberto no final de verdade: a mesma busca; só a nota
    // muda.
    #[test]
    fn a_v35_e_a_v34_com_o_bispo_aberto() {
        let [nova, base] = [AJUSTES_DA_V35, AJUSTES_DA_V34];

        assert!(std::ptr::fn_addr_eq(
            nova.avaliacao,
            nota_da_v35 as fn(&Posicao, Cor) -> i32
        ));
        assert_eq!(
            (
                nova.orcamento,
                nova.nucleos,
                nova.notas_guardadas,
                nova.sequencia_guardada
            ),
            (
                base.orcamento,
                base.nucleos,
                base.notas_guardadas,
                base.sequencia_guardada
            )
        );
        assert_eq!(
            fabrica_da_versao("v35").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
    }

    // v36 R2: a v36 é a v34 com a nota_da_v36: a mesma busca; só a nota muda.
    #[test]
    fn a_v36_e_a_v34_com_as_trocas() {
        let [nova, base] = [AJUSTES_DA_V36, AJUSTES_DA_V34];

        assert!(std::ptr::fn_addr_eq(
            nova.avaliacao,
            nota_da_v36 as fn(&Posicao, Cor) -> i32
        ));
        assert_eq!(
            (
                nova.orcamento,
                nova.nucleos,
                nova.notas_guardadas,
                nova.sequencia_guardada
            ),
            (
                base.orcamento,
                base.nucleos,
                base.notas_guardadas,
                base.sequencia_guardada
            )
        );
        assert_eq!(
            fabrica_da_versao("v36").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
    }

    // v37 R6: a v37 é a v36 com a nota_da_v37: a mesma busca; só a nota muda.
    #[test]
    fn a_v37_e_a_v36_com_o_pacote() {
        let [nova, base] = [AJUSTES_DA_V37, AJUSTES_DA_V36];

        assert!(std::ptr::fn_addr_eq(
            nova.avaliacao,
            nota_da_v37 as fn(&Posicao, Cor) -> i32
        ));
        assert_eq!(
            (
                nova.orcamento,
                nova.nucleos,
                nova.notas_guardadas,
                nova.sequencia_guardada
            ),
            (
                base.orcamento,
                base.nucleos,
                base.notas_guardadas,
                base.sequencia_guardada
            )
        );
        assert_eq!(
            fabrica_da_versao("v37").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
    }

    // v38 R4: a v38 é a v36 com a nota_da_v38: a mesma busca; só a nota muda.
    #[test]
    fn a_v38_e_a_v36_com_a_rede_nova() {
        let [nova, base] = [AJUSTES_DA_V38, AJUSTES_DA_V36];

        assert!(std::ptr::fn_addr_eq(
            nova.avaliacao,
            nota_da_v38 as fn(&Posicao, Cor) -> i32
        ));
        assert_eq!(
            (
                nova.orcamento,
                nova.nucleos,
                nova.notas_guardadas,
                nova.sequencia_guardada
            ),
            (
                base.orcamento,
                base.nucleos,
                base.notas_guardadas,
                base.sequencia_guardada
            )
        );
        assert_eq!(
            fabrica_da_versao("v38").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
    }

    // v40 R6: a v40 é a v38 com a nota_da_v40: a mesma busca; só a nota muda.
    #[test]
    fn a_v40_e_a_v38_com_as_combinacoes() {
        let [nova, base] = [AJUSTES_DA_V40, AJUSTES_DA_V38];

        assert!(std::ptr::fn_addr_eq(
            nova.avaliacao,
            nota_da_v40 as fn(&Posicao, Cor) -> i32
        ));
        assert_eq!(
            (
                nova.orcamento,
                nova.nucleos,
                nova.notas_guardadas,
                nova.sequencia_guardada
            ),
            (
                base.orcamento,
                base.nucleos,
                base.notas_guardadas,
                base.sequencia_guardada
            )
        );
        assert_eq!(
            fabrica_da_versao("v40").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
    }

    // v41 R2: a v41 é a v38 com a nota_da_v41: a mesma busca; só a nota muda.
    #[test]
    fn a_v41_e_a_v38_com_o_cavalo_e_a_torre() {
        let [nova, base] = [AJUSTES_DA_V41, AJUSTES_DA_V38];

        assert!(std::ptr::fn_addr_eq(
            nova.avaliacao,
            nota_da_v41 as fn(&Posicao, Cor) -> i32
        ));
        assert_eq!(
            (
                nova.orcamento,
                nova.nucleos,
                nova.notas_guardadas,
                nova.sequencia_guardada
            ),
            (
                base.orcamento,
                base.nucleos,
                base.notas_guardadas,
                base.sequencia_guardada
            )
        );
        assert_eq!(
            fabrica_da_versao("v41").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
    }

    // v42 R3: a v42 é a v41 aproveitando a rodada incompleta: a mesma nota e a mesma busca; a
    // v41 e as anteriores só aproveitam a rodada completa.
    #[test]
    fn a_v42_e_a_v41_aproveitando_a_rodada_incompleta() {
        let [nova, base] = [AJUSTES_DA_V42, AJUSTES_DA_V41];

        assert!(std::ptr::fn_addr_eq(nova.avaliacao, base.avaliacao));
        assert_eq!(
            (
                nova.orcamento,
                nova.nucleos,
                nova.notas_guardadas,
                nova.sequencia_guardada
            ),
            (
                base.orcamento,
                base.nucleos,
                base.notas_guardadas,
                base.sequencia_guardada
            )
        );
        assert!(nova.rodada_incompleta);
        assert!(!base.rodada_incompleta);
        assert_eq!(
            fabrica_da_versao("v42").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
    }

    // v43 R5: a v43 é a v42 com os quatro ajustes da busca; a v42 e as anteriores, sem eles.
    #[test]
    fn a_v43_e_a_v42_com_os_quatro_ajustes() {
        let [nova, base] = [AJUSTES_DA_V43, AJUSTES_DA_V42];
        let ajustes = |a: Ajustes| {
            [
                a.tabela_entre_lances,
                a.sem_repetir_a_conta,
                a.passe_maior,
                a.capturas_sem_afogamento,
            ]
        };

        assert!(std::ptr::fn_addr_eq(nova.avaliacao, base.avaliacao));
        assert_eq!(
            (nova.orcamento, nova.nucleos, nova.rodada_incompleta),
            (base.orcamento, base.nucleos, base.rodada_incompleta)
        );
        assert_eq!(ajustes(nova), [true; 4]);
        assert_eq!(ajustes(base), [false; 4]);
        assert_eq!(
            fabrica_da_versao("v43").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
    }

    // v44 R3: a v44 é a v43 com a ordem aos poucos; a v43 e as anteriores ordenam tudo.
    #[test]
    fn a_v44_e_a_v43_com_a_ordem_aos_poucos() {
        let [nova, base] = [AJUSTES_DA_V44, AJUSTES_DA_V43];

        assert!(std::ptr::fn_addr_eq(nova.avaliacao, base.avaliacao));
        assert_eq!(
            (
                nova.orcamento,
                nova.nucleos,
                nova.rodada_incompleta,
                nova.tabela_entre_lances
            ),
            (
                base.orcamento,
                base.nucleos,
                base.rodada_incompleta,
                base.tabela_entre_lances
            )
        );
        assert!(nova.ordem_aos_poucos);
        assert!(!base.ordem_aos_poucos);
        assert_eq!(
            fabrica_da_versao("v44").map(|criar| criar(0).nucleos() > 0),
            Some(true)
        );
    }
}
