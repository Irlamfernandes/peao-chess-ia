//! As versões da IA que podem ser medidas (padrão Factory): o nome → como criar o jogador.
//!
//! Cada versão nova do caderno (`docs/ENSINAMENTOS.md`) entra aqui quando é implementada.

use crate::jogador::{Aleatorio, Jogador};

/// Cria o jogador de uma versão, com a semente da partida.
pub type Fabrica = fn(u64) -> Box<dyn Jogador>;

/// As versões conhecidas, em ordem.
const VERSOES: [(&str, Fabrica); 1] = [("v0", v0)];

/// A v0: só as regras, sorteia um lance legal (ficha no caderno).
fn v0(semente: u64) -> Box<dyn Jogador> {
    Box::new(Aleatorio::com_semente(semente))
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
    fn versao_desconhecida_nao_tem_fabrica() {
        assert!(fabrica_da_versao("v9").is_none());
    }

    #[test]
    fn lista_as_versoes_conhecidas() {
        assert_eq!(versoes_conhecidas(), "v0");
    }
}
