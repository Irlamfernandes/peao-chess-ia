//! v14 · Pensar com os quatro núcleos: a busca da v13 com ajudantes que dividem a mesma tabela
//! e aproveitando da tabela o que já foi calculado mais fundo (decisão 0018, etapa 2).
//! Ficha: `docs/ENSINAMENTOS.md`, v14.

use crate::conhecimento::pensar::Ajustes;
use crate::conhecimento::rei_seguro::AJUSTES_DA_V13;

/// Quantas linhas de execução a v14 usa: os quatro núcleos do notebook do usuário.
const NUCLEOS_DA_V14: u8 = 4;

/// Os ajustes com que a v14 joga: a busca da v13 com a tabela funda e os ajudantes (v14 R3 e R4).
pub const AJUSTES_DA_V14: Ajustes = Ajustes {
    tabela_funda: true,
    nucleos: NUCLEOS_DA_V14,
    ..AJUSTES_DA_V13
};

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::pensar::{NaoJogaForaAVitoria, refletir};
    use crate::jogador::Jogador;
    use crate::regras::lance::Lance;
    use crate::regras::posicao::Posicao;

    type Erro = Box<dyn std::error::Error>;

    // v14 R4: com orçamento pequeno, a principal termina logo; os ajudantes, que não têm
    // orçamento, param com ela (senão a busca não voltaria).
    #[test]
    fn os_ajudantes_param_com_a_principal() {
        let pouco = Ajustes {
            orcamento: 2_000,
            ..AJUSTES_DA_V14
        };
        let inicial = Posicao::inicial();

        let reflexao = refletir(&inicial, pouco);

        assert!(reflexao.rodadas >= 1);
        assert!(
            reflexao
                .melhores
                .iter()
                .all(|lance| inicial.lances_legais().contains(lance))
        );
    }

    // v14 R4 e R6: com os ajudantes, ela continua vendo o garfo, o mate e a troca ruim, e não
    // pega o cavalo do lance 28 da derrota da v12.
    #[test]
    fn com_ajudantes_continua_sabendo() -> Result<(), Erro> {
        let escolha =
            |fen| -> Result<Option<Lance>, Erro> {
                Ok(NaoJogaForaAVitoria::com_ajustes(1, AJUSTES_DA_V14)
                    .escolher(&Posicao::de_fen(fen)?))
            };
        let diagrama_10 = "r3k3/5ppp/5n2/1N6/8/8/5PPP/5RK1 w - - 0 1";
        let mate_em_um = "7k/8/6K1/8/8/8/8/Q7 w - - 0 1";
        let peao_defendido = "4k3/8/4p3/3p4/8/8/3Q4/4K3 w - - 0 1";
        let lance_28 = "r3r1k1/1pp2p2/1p2b2p/nNqp4/8/3P3P/2P2PP1/B1Q1RBK1 b - - 6 28";

        assert_eq!(escolha(diagrama_10)?, Some(Lance::de_texto("b5c7")?));
        assert_eq!(escolha(mate_em_um)?, Some(Lance::de_texto("a1a8")?));
        assert_ne!(escolha(peao_defendido)?, Some(Lance::de_texto("d2d5")?));
        assert_ne!(escolha(lance_28)?, Some(Lance::de_texto("c5b5")?));
        Ok(())
    }
}
