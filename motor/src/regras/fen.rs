//! Erros de leitura do FEN, o texto padrão que descreve uma posição.
//!
//! Um FEN tem seis campos separados por espaço, por exemplo a posição inicial:
//! `rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1`
//! (peças, vez, roques, en passant, contador dos 50 lances, número do lance).

use std::fmt;

/// Em que parte do FEN o problema foi encontrado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CampoDoFen {
    /// O FEN como um todo (ex.: quantidade de campos).
    Estrutura,
    /// A disposição das peças no tabuleiro.
    Pecas,
    /// De quem é a vez.
    Vez,
    /// Os direitos de roque.
    Roques,
    /// A casa de en passant.
    EnPassant,
    /// O contador dos 50 lances.
    Contador50,
    /// O número do lance.
    NumeroDoLance,
}

impl CampoDoFen {
    /// Todos os campos, na mesma ordem de [`NOMES_DOS_CAMPOS`].
    pub const TODOS: [Self; 7] = [
        Self::Estrutura,
        Self::Pecas,
        Self::Vez,
        Self::Roques,
        Self::EnPassant,
        Self::Contador50,
        Self::NumeroDoLance,
    ];

    const fn nome(self) -> &'static str {
        NOMES_DOS_CAMPOS[self as usize]
    }
}

/// Tabela de despacho: campo → nome legível, na ordem de [`CampoDoFen::TODOS`].
const NOMES_DOS_CAMPOS: [&str; 7] = [
    "estrutura",
    "peças",
    "vez",
    "roques",
    "en passant",
    "contador dos 50 lances",
    "número do lance",
];

/// Um FEN que não pôde ser lido: em qual campo e por quê.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroDeFen {
    /// O campo com problema.
    pub campo: CampoDoFen,
    /// A explicação do problema.
    pub detalhe: String,
}

impl ErroDeFen {
    /// Cria o erro para o campo, com a explicação.
    #[must_use]
    pub fn novo(campo: CampoDoFen, detalhe: impl Into<String>) -> Self {
        Self {
            campo,
            detalhe: detalhe.into(),
        }
    }
}

impl fmt::Display for ErroDeFen {
    fn fmt(&self, formatador: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatador,
            "FEN inválido ({}): {}",
            self.campo.nome(),
            self.detalhe
        )
    }
}

impl std::error::Error for ErroDeFen {}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_erro_diz_o_campo_e_o_problema_em_portugues() {
        let erro = ErroDeFen::novo(CampoDoFen::Vez, "'x' não é 'w' nem 'b'");

        assert_eq!(erro.campo, CampoDoFen::Vez);
        assert_eq!(
            erro.to_string(),
            "FEN inválido (vez): 'x' não é 'w' nem 'b'"
        );
    }

    #[test]
    fn cada_campo_tem_um_nome_legivel() {
        let nomes = CampoDoFen::TODOS.map(|campo| ErroDeFen::novo(campo, "").to_string());

        assert_eq!(
            nomes,
            [
                "FEN inválido (estrutura): ",
                "FEN inválido (peças): ",
                "FEN inválido (vez): ",
                "FEN inválido (roques): ",
                "FEN inválido (en passant): ",
                "FEN inválido (contador dos 50 lances): ",
                "FEN inválido (número do lance): ",
            ]
        );
    }
}
