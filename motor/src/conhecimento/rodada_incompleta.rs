//! v42 · A rodada incompleta aproveitada: a busca da v41, e, quando o tempo acaba no meio de
//! uma rodada, valem os lances da raiz que ela já terminou. Técnica da busca (decisão 0016).
//! Ficha: `docs/ENSINAMENTOS.md`, v42.

use crate::conhecimento::combinacoes::AJUSTES_DA_V41;
use crate::conhecimento::pensar::Ajustes;

/// Os ajustes com que a v42 joga: tudo da v41, aproveitando a rodada incompleta (v42 R3).
pub const AJUSTES_DA_V42: Ajustes = Ajustes {
    rodada_incompleta: true,
    ..AJUSTES_DA_V41
};

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::pensar::refletir;
    use crate::regras::posicao::Posicao;

    // v42 R1 e R3: com o mesmo orçamento, a v42 conclui numa rodada igual ou uma acima da v41,
    // e com algum lance para jogar.
    #[test]
    fn a_v42_conclui_ate_uma_rodada_alem_da_v41() {
        let posicao = Posicao::inicial();
        let com_orcamento = |ajustes: Ajustes| Ajustes {
            orcamento: 20_000,
            nucleos: 1,
            ..ajustes
        };

        let v42 = refletir(&posicao, com_orcamento(AJUSTES_DA_V42));
        let v41 = refletir(&posicao, com_orcamento(AJUSTES_DA_V41));

        assert!([v41.rodadas, v41.rodadas + 1].contains(&v42.rodadas));
        assert_ne!(v42.melhores.len(), 0);
    }
}
