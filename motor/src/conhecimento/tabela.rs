//! A tabela de posições já calculadas, dividida entre as linhas de execução da busca (v14 R1).
//! Ficha: `docs/ENSINAMENTOS.md`, v14.
//!
//! Cada entrada são dois números de 64 bits: os dados e a chave misturada aos dados (XOR). Quem
//! lê confere se a mistura devolve a chave; se outra linha de execução gravou só uma das duas
//! metades, a conta não fecha e a entrada é ignorada. Assim não há trava nenhuma.

use std::sync::atomic::{AtomicU64, Ordering};

use crate::regras::casa::Casa;
use crate::regras::lance::Lance;
use crate::regras::peca::TipoDePeca;

/// O que um valor guardado garante: `[no máximo, exato, no mínimo]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limite {
    /// O valor verdadeiro é no máximo este (nenhum lance chegou a `alfa`).
    Superior,
    /// O valor verdadeiro é este.
    Exato,
    /// O valor verdadeiro é no mínimo este (um lance cortou a poda em `beta`).
    Inferior,
}

/// Os limites, pelo número com que vão para a tabela.
const LIMITES: [Limite; 3] = [Limite::Superior, Limite::Exato, Limite::Inferior];

/// Uma posição já calculada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Guardada {
    /// A chave da posição.
    pub chave: u64,
    /// Quantos meios-lances faltavam quando ela foi calculada.
    pub restantes: u8,
    /// O valor, para quem tinha a vez, com o mate contado a partir dela.
    pub valor: i32,
    /// O que o valor garante.
    pub limite: Limite,
    /// O melhor lance achado.
    pub lance: Lance,
}

/// O bit que marca a entrada como ocupada: dados zerados são uma entrada vazia.
const OCUPADA: u64 = 1 << 63;

/// Onde cada parte fica dentro dos dados.
const DESLOCAMENTO_DOS_RESTANTES: u32 = 32;
const DESLOCAMENTO_DO_LIMITE: u32 = 40;
const DESLOCAMENTO_DO_LANCE: u32 = 42;

/// Seis bits por casa, três para a promoção.
const BITS_DA_CASA: u32 = 6;
const MASCARA_DA_CASA: u64 = 0x3F;
const MASCARA_DA_PROMOCAO: u64 = 0x7;
const MASCARA_DO_LIMITE: u64 = 0x3;
const MASCARA_DOS_RESTANTES: u64 = 0xFF;
const MASCARA_DO_VALOR: u64 = 0xFFFF_FFFF;

/// A tabela: um lugar por resto da chave, e quem chega por último fica.
#[derive(Debug)]
pub struct Tabela {
    entradas: Vec<[AtomicU64; 2]>,
}

impl Tabela {
    /// Uma tabela vazia com tantos lugares.
    #[must_use]
    pub fn nova(lugares: usize) -> Self {
        Self {
            entradas: (0..lugares)
                .map(|_| [AtomicU64::new(0), AtomicU64::new(0)])
                .collect(),
        }
    }

    fn lugar(&self, chave: u64) -> usize {
        usize::try_from(chave % self.entradas.len() as u64).unwrap_or_default()
    }

    /// Guarda a posição, ou apaga o lugar dela com `None`.
    pub fn guardar(&self, chave: u64, guardada: Option<Guardada>) {
        let dados = guardada.map_or(0, empacotar);
        let [misturada, so_dados] = &self.entradas[self.lugar(chave)];
        misturada.store(chave ^ dados, Ordering::Relaxed);
        so_dados.store(dados, Ordering::Relaxed);
    }

    /// A posição guardada com esta chave, se houver.
    #[must_use]
    pub fn consultar(&self, chave: u64) -> Option<Guardada> {
        let [misturada, so_dados] = &self.entradas[self.lugar(chave)];
        let dados = so_dados.load(Ordering::Relaxed);
        Some(dados)
            .filter(|&dados| misturada.load(Ordering::Relaxed) ^ dados == chave)
            .filter(|&dados| dados & OCUPADA != 0)
            .and_then(|dados| desempacotar(chave, dados))
    }
}

/// Os dados da posição num número só.
fn empacotar(guardada: Guardada) -> u64 {
    OCUPADA
        | u64::from(guardada.valor.cast_unsigned())
        | u64::from(guardada.restantes) << DESLOCAMENTO_DOS_RESTANTES
        | (guardada.limite as u64) << DESLOCAMENTO_DO_LIMITE
        | codigo_do_lance(guardada.lance) << DESLOCAMENTO_DO_LANCE
}

/// O inverso de [`empacotar`].
fn desempacotar(chave: u64, dados: u64) -> Option<Guardada> {
    Some(Guardada {
        chave,
        valor: ((dados & MASCARA_DO_VALOR) as u32).cast_signed(),
        restantes: (dados >> DESLOCAMENTO_DOS_RESTANTES & MASCARA_DOS_RESTANTES) as u8,
        limite: *LIMITES.get((dados >> DESLOCAMENTO_DO_LIMITE & MASCARA_DO_LIMITE) as usize)?,
        lance: lance_do_codigo(dados >> DESLOCAMENTO_DO_LANCE)?,
    })
}

/// Origem, destino e promoção (zero para nenhuma, ou o índice do tipo mais um).
fn codigo_do_lance(lance: Lance) -> u64 {
    let promocao = lance.promocao.map_or(0, |tipo| tipo.indice() as u64 + 1);
    lance.origem.indice() as u64
        | (lance.destino.indice() as u64) << BITS_DA_CASA
        | promocao << (2 * BITS_DA_CASA)
}

/// O inverso de [`codigo_do_lance`].
fn lance_do_codigo(codigo: u64) -> Option<Lance> {
    let casa = |deslocamento: u32| {
        let indice = (codigo >> deslocamento & MASCARA_DA_CASA) as u8;
        Casa::de_coordenadas(indice % 8, indice / 8).ok()
    };
    let promocao = (codigo >> (2 * BITS_DA_CASA) & MASCARA_DA_PROMOCAO) as usize;
    Some(Lance {
        origem: casa(0)?,
        destino: casa(BITS_DA_CASA)?,
        promocao: [
            None,
            TipoDePeca::TODOS.get(promocao.wrapping_sub(1)).copied(),
        ][usize::from(promocao > 0)],
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::lance::Lance;
    use std::sync::atomic::Ordering;
    use std::thread;

    type Erro = Box<dyn std::error::Error>;

    fn exemplo(lance: &str, valor: i32) -> Result<Guardada, Erro> {
        Ok(Guardada {
            chave: 0xDEAD_BEEF_1234_5678,
            restantes: 7,
            valor,
            limite: Limite::Inferior,
            lance: Lance::de_texto(lance)?,
        })
    }

    // v14 R1: o que se guarda volta igual, com promoção e com valor de mate negativo.
    #[test]
    fn guarda_e_devolve_igual() -> Result<(), Erro> {
        let tabela = Tabela::nova(64);
        let promocao = exemplo("e7e8n", -99_990)?;

        tabela.guardar(promocao.chave, Some(promocao));

        assert_eq!(tabela.consultar(promocao.chave), Some(promocao));
        Ok(())
    }

    // v14 R1: outra posição que cai no mesmo lugar não lê o que não é dela.
    #[test]
    fn outra_chave_nao_le() -> Result<(), Erro> {
        let tabela = Tabela::nova(64);
        let guardada = exemplo("g1f3", 35)?;

        tabela.guardar(guardada.chave, Some(guardada));

        assert_eq!(tabela.consultar(guardada.chave + 64), None);
        Ok(())
    }

    // v14 R1: se só metade da entrada foi trocada, a chave não confere e nada é lido.
    #[test]
    fn entrada_rasgada_nao_vale() -> Result<(), Erro> {
        let tabela = Tabela::nova(64);
        let guardada = exemplo("g1f3", 35)?;
        tabela.guardar(guardada.chave, Some(guardada));

        tabela.entradas[tabela.lugar(guardada.chave)][1].fetch_xor(1, Ordering::Relaxed);

        assert_eq!(tabela.consultar(guardada.chave), None);
        Ok(())
    }

    // v14 R1: guardar nada apaga o que havia, como na tabela das versões anteriores.
    #[test]
    fn apagar_esvazia() -> Result<(), Erro> {
        let tabela = Tabela::nova(64);
        let guardada = exemplo("g1f3", 35)?;
        tabela.guardar(guardada.chave, Some(guardada));

        tabela.guardar(guardada.chave, None);

        assert_eq!(tabela.consultar(guardada.chave), None);
        Ok(())
    }

    // v14 R1: o que uma linha de execução guarda, a outra lê.
    #[test]
    fn outra_linha_de_execucao_le_o_que_foi_guardado() -> Result<(), Erro> {
        let tabela = Tabela::nova(64);
        let guardada = exemplo("a2a4", 0)?;

        thread::scope(|escopo| {
            escopo.spawn(|| tabela.guardar(guardada.chave, Some(guardada)));
        });

        assert_eq!(tabela.consultar(guardada.chave), Some(guardada));
        Ok(())
    }
}
