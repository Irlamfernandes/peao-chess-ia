//! v43 · Quatro ajustes da busca (pacote): a busca da v42 com a tabela entre lances, sem repetir
//! a conta, com o passe maior e sem conferir o afogamento nas capturas. Técnica da busca
//! (decisão 0016). Ficha: `docs/ENSINAMENTOS.md`, v43.

use crate::conhecimento::pensar::Ajustes;
use crate::conhecimento::rodada_incompleta::AJUSTES_DA_V42;

/// Os ajustes com que a v43 joga: tudo da v42 e os quatro ajustes da busca (v43 R5).
pub const AJUSTES_DA_V43: Ajustes = Ajustes {
    tabela_entre_lances: true,
    sem_repetir_a_conta: true,
    passe_maior: true,
    capturas_sem_afogamento: true,
    ..AJUSTES_DA_V42
};

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::pensar::refletir;
    use crate::regras::posicao::Posicao;

    // v43 R5: com o mesmo orçamento, a v43 tem lance para jogar e conclui numa rodada.
    #[test]
    fn a_v43_pensa_e_tem_lance() {
        let ajustes = Ajustes {
            orcamento: 20_000,
            nucleos: 1,
            ..AJUSTES_DA_V43
        };

        let reflexao = refletir(&Posicao::inicial(), ajustes);

        assert_ne!(reflexao.melhores.len(), 0);
        assert!(reflexao.rodadas > 0);
    }
}
