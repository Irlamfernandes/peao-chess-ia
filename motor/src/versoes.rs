//! As versões da IA que podem ser medidas (padrão Factory): o nome → como criar o jogador.
//!
//! Cada versão nova do caderno (`docs/ENSINAMENTOS.md`) entra aqui quando é implementada.

use crate::conhecimento::contar_pontos::ContadorDePontos;
use crate::conhecimento::resposta::PensaNaResposta;
use crate::jogador::{Aleatorio, Jogador};

/// Cria o jogador de uma versão, com a semente da partida.
pub type Fabrica = fn(u64) -> Box<dyn Jogador>;

/// As versões conhecidas, em ordem: a última é a mais recente.
const VERSOES: [(&str, Fabrica); 3] = [("v0", v0), ("v1", v1), ("v2", v2)];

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

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::posicao::Posicao;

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
        assert!(fabrica_da_versao("v9").is_none());
    }

    #[test]
    fn lista_as_versoes_conhecidas() {
        assert_eq!(versoes_conhecidas(), "v0, v1, v2");
    }

    #[test]
    fn a_v2_pensa_na_resposta_do_adversario() {
        let fabrica = fabrica_da_versao("v2");

        let comentario = fabrica.and_then(|criar| criar(3).comentar(&Posicao::inicial()));

        assert!(comentario.is_some_and(|texto| texto.starts_with("Espero: ")));
    }

    #[test]
    fn a_mais_recente_e_a_ultima_do_caderno() {
        let (nome, _) = mais_recente();

        assert_eq!(nome, "v2");
    }
}
