//! Quem escolhe o lance (padrão Strategy): cada versão da IA será um jogador diferente.

use crate::regras::lance::Lance;
use crate::regras::posicao::Posicao;

/// Constantes do `SplitMix64`: um sorteador simples, rápido e que aceita qualquer semente.
const PASSO_DO_SORTEIO: u64 = 0x9E37_79B9_7F4A_7C15;
const MISTURA_1: u64 = 0xBF58_476D_1CE4_E5B9;
const MISTURA_2: u64 = 0x94D0_49BB_1331_11EB;

/// Bits descartados de cada sorteio, para o número caber em `usize` em qualquer máquina.
const BITS_DESCARTADOS: u32 = 33;

/// Escolhe um lance para quem tem a vez na posição.
pub trait Jogador {
    /// O lance escolhido, ou `None` se não houver lance legal (mate ou afogamento).
    fn escolher(&mut self, posicao: &Posicao) -> Option<Lance>;

    /// Mostra as posições anteriores da partida, antes de cada lance (v9 R3).
    ///
    /// Quem não pensa na repetição ignora.
    fn ver_a_partida(&mut self, _anteriores: &[Posicao]) {}

    /// O que o jogador tem a dizer da posição depois do lance dele, para o painel.
    ///
    /// Quem não sabe nada (a v0) não tem o que dizer.
    fn comentar(&self, _depois: &Posicao) -> Option<String> {
        None
    }
}

/// A v0: não sabe nada além das regras, então sorteia um dos lances legais.
#[derive(Debug, Clone)]
pub struct Aleatorio {
    estado: u64,
}

impl Aleatorio {
    /// Um sorteador que começa pela semente: a mesma semente repete os mesmos sorteios.
    #[must_use]
    pub const fn com_semente(semente: u64) -> Self {
        Self { estado: semente }
    }

    /// O próximo número do `SplitMix64`.
    const fn proximo(&mut self) -> u64 {
        self.estado = self.estado.wrapping_add(PASSO_DO_SORTEIO);
        let misturado = (self.estado ^ (self.estado >> 30)).wrapping_mul(MISTURA_1);
        let misturado = (misturado ^ (misturado >> 27)).wrapping_mul(MISTURA_2);
        misturado ^ (misturado >> 31)
    }

    /// Um número de 0 até `quantidade - 1` (0 quando não há nada para sortear).
    fn sortear(&mut self, quantidade: usize) -> usize {
        usize::try_from(self.proximo() >> BITS_DESCARTADOS).unwrap_or_default() % quantidade.max(1)
    }

    /// Um dos lances dados, sorteado; `None` se não houver nenhum.
    pub fn sortear_entre(&mut self, lances: &[Lance]) -> Option<Lance> {
        lances.get(self.sortear(lances.len())).copied()
    }
}

impl Jogador for Aleatorio {
    fn escolher(&mut self, posicao: &Posicao) -> Option<Lance> {
        self.sortear_entre(&posicao.lances_legais())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::HashSet;

    type Resultado = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn sempre_escolhe_um_lance_legal() {
        let posicao = Posicao::inicial();
        let mut jogador = Aleatorio::com_semente(7);

        let escolhas: Vec<_> = (0..50).map(|_| jogador.escolher(&posicao)).collect();

        assert!(
            escolhas
                .iter()
                .all(|lance| lance.is_some_and(|lance| posicao.lances_legais().contains(&lance)))
        );
    }

    #[test]
    fn sorteia_so_entre_os_lances_dados() -> Resultado {
        let candidatos = [Lance::de_texto("e2e4")?, Lance::de_texto("d2d4")?];
        let mut sorteador = Aleatorio::com_semente(9);

        let escolhidos: HashSet<_> = (0..30)
            .map(|_| sorteador.sortear_entre(&candidatos))
            .collect();

        assert_eq!(escolhidos.len(), 2);
        assert!(
            escolhidos
                .iter()
                .all(|lance| lance.is_some_and(|lance| candidatos.contains(&lance)))
        );
        assert_eq!(sorteador.sortear_entre(&[]), None);
        Ok(())
    }

    #[test]
    fn a_v0_nao_tem_comentario() {
        assert_eq!(
            Aleatorio::com_semente(1).comentar(&Posicao::inicial()),
            None
        );
    }

    #[test]
    fn a_mesma_semente_repete_as_mesmas_escolhas() {
        let posicao = Posicao::inicial();
        let mut um = Aleatorio::com_semente(42);
        let mut outro = Aleatorio::com_semente(42);

        let escolhas_de_um: Vec<_> = (0..20).map(|_| um.escolher(&posicao)).collect();
        let escolhas_do_outro: Vec<_> = (0..20).map(|_| outro.escolher(&posicao)).collect();

        assert_eq!(escolhas_de_um, escolhas_do_outro);
    }

    #[test]
    fn varia_as_escolhas_entre_os_lances_legais() {
        let posicao = Posicao::inicial();
        let mut jogador = Aleatorio::com_semente(1);

        let diferentes: HashSet<_> = (0..100).map(|_| jogador.escolher(&posicao)).collect();

        assert!(diferentes.len() > 10);
    }

    #[test]
    fn a_semente_zero_tambem_sorteia() {
        let posicao = Posicao::inicial();
        let mut jogador = Aleatorio::com_semente(0);

        let diferentes: HashSet<_> = (0..100).map(|_| jogador.escolher(&posicao)).collect();

        assert!(diferentes.len() > 10);
    }

    #[test]
    fn sem_lance_legal_nao_escolhe_nada() -> Resultado {
        let mate = Posicao::de_fen("7k/6Q1/6K1/8/8/8/8/8 b - - 0 1")?;

        assert_eq!(Aleatorio::com_semente(3).escolher(&mate), None);
        Ok(())
    }
}
