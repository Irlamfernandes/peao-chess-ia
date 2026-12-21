//! v44 · A ordem escolhida aos poucos: a busca da v43, escolhendo o próximo lance da fila a cada
//! passo, em vez de ordenar todos antes. Técnica da busca (decisão 0016). Ficha:
//! `docs/ENSINAMENTOS.md`, v44.

use crate::conhecimento::pensar::Ajustes;
use crate::conhecimento::quatro_ajustes::AJUSTES_DA_V43;

/// Os ajustes com que a v44 joga: tudo da v43, com a ordem aos poucos (v44 R3).
pub const AJUSTES_DA_V44: Ajustes = Ajustes {
    ordem_aos_poucos: true,
    ..AJUSTES_DA_V43
};

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::pensar::refletir;
    use crate::regras::posicao::Posicao;

    // v44 R2 e R3: com o mesmo orçamento, a v44 pensa como a v43.
    #[test]
    fn a_v44_pensa_como_a_v43() {
        let com_orcamento = |ajustes: Ajustes| Ajustes {
            orcamento: 20_000,
            nucleos: 1,
            ..ajustes
        };

        let v44 = refletir(&Posicao::inicial(), com_orcamento(AJUSTES_DA_V44));
        let v43 = refletir(&Posicao::inicial(), com_orcamento(AJUSTES_DA_V43));

        assert_eq!(v44, v43);
    }
}
