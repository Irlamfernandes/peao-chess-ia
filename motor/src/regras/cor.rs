//! As duas cores do xadrez.

/// O lado de um jogador. As brancas sempre fazem o primeiro lance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cor {
    /// O lado que começa a partida.
    Brancas,
    /// O lado que joga em segundo.
    Pretas,
}

/// Tabela de despacho: índice da cor → cor oposta.
const OPOSTAS: [Cor; 2] = [Cor::Pretas, Cor::Brancas];

impl Cor {
    /// A cor do adversário: usada para passar a vez depois de cada lance.
    #[must_use]
    pub const fn oposta(self) -> Self {
        OPOSTAS[self.indice()]
    }

    /// Posição da cor em tabelas de duas entradas: brancas = 0, pretas = 1.
    #[must_use]
    pub const fn indice(self) -> usize {
        self as usize
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_cor_oposta_das_brancas_sao_as_pretas() {
        assert_eq!(Cor::Brancas.oposta(), Cor::Pretas);
    }

    #[test]
    fn a_cor_oposta_das_pretas_sao_as_brancas() {
        assert_eq!(Cor::Pretas.oposta(), Cor::Brancas);
    }

    #[test]
    fn cada_cor_tem_um_indice_para_tabelas() {
        assert_eq!((Cor::Brancas.indice(), Cor::Pretas.indice()), (0, 1));
    }
}
