//! Perft: conta todas as posições alcançáveis até uma profundidade.
//!
//! É o teste padrão de geradores de lances: os números para posições
//! conhecidas são públicos, e qualquer erro nas regras (um roque a mais, um
//! en passant a menos) muda a contagem.

use crate::regras::posicao::Posicao;

/// Quantas posições existem depois de exatamente `profundidade` meio-lances legais.
#[must_use]
pub fn perft(posicao: &Posicao, profundidade: u32) -> u64 {
    profundidade.checked_sub(1).map_or(1, |restante| {
        posicao
            .lances_legais()
            .into_iter()
            .map(|lance| perft(&posicao.com_lance(lance), restante))
            .sum()
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::posicao::Posicao;

    #[test]
    fn na_profundidade_zero_so_existe_a_propria_posicao() {
        assert_eq!(perft(&Posicao::inicial(), 0), 1);
    }

    #[test]
    fn a_posicao_inicial_bate_com_os_valores_conhecidos_ate_a_profundidade_3() {
        let contagens = [1, 2, 3].map(|profundidade| perft(&Posicao::inicial(), profundidade));

        assert_eq!(contagens, [20, 400, 8_902]);
    }
}
