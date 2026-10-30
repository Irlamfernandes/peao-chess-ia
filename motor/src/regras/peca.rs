//! As peças do xadrez e suas letras no FEN.

use std::fmt;

use crate::regras::cor::Cor;

/// O que a peça é, sem a cor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoDePeca {
    /// Anda uma casa em qualquer direção; se não tiver como escapar do xeque, a partida acaba.
    Rei,
    /// Anda quantas casas quiser em linha reta ou na diagonal.
    Dama,
    /// Anda quantas casas quiser em linha reta.
    Torre,
    /// Anda quantas casas quiser na diagonal.
    Bispo,
    /// Anda em "L" e é a única peça que pula as outras.
    Cavalo,
    /// Anda para a frente e captura na diagonal.
    Peao,
}

impl TipoDePeca {
    /// Todos os tipos, na mesma ordem de [`LETRAS`].
    pub const TODOS: [Self; 6] = [
        Self::Rei,
        Self::Dama,
        Self::Torre,
        Self::Bispo,
        Self::Cavalo,
        Self::Peao,
    ];

    /// A letra do FEN em minúscula (a das pretas).
    const fn letra_minuscula(self) -> char {
        LETRAS[self as usize]
    }
}

/// Tabela de despacho: tipo de peça → letra do FEN (minúscula), na ordem de [`TipoDePeca::TODOS`].
const LETRAS: [char; 6] = ['k', 'q', 'r', 'b', 'n', 'p'];

/// Tabela de despacho: índice da cor → como escrever a letra (brancas maiúsculas, pretas minúsculas).
const CAIXA_POR_COR: [fn(&char) -> char; 2] = [char::to_ascii_uppercase, char::to_ascii_lowercase];

/// Tabela de despacho: a letra é maiúscula? (0 = não, 1 = sim) → cor da peça.
const COR_POR_CAIXA: [Cor; 2] = [Cor::Pretas, Cor::Brancas];

/// Uma peça: um tipo e uma cor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Peca {
    /// O que a peça é.
    pub tipo: TipoDePeca,
    /// De quem é a peça.
    pub cor: Cor,
}

/// Por que uma peça não pôde ser lida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDePeca {
    /// A letra não é de nenhuma peça no FEN.
    LetraInvalida(char),
}

impl Peca {
    /// Cria a peça a partir do tipo e da cor.
    #[must_use]
    pub const fn nova(tipo: TipoDePeca, cor: Cor) -> Self {
        Self { tipo, cor }
    }

    /// A letra do FEN: maiúscula para as brancas, minúscula para as pretas.
    #[must_use]
    pub fn letra(self) -> char {
        CAIXA_POR_COR[self.cor.indice()](&self.tipo.letra_minuscula())
    }

    /// Lê a peça pela letra do FEN, como 'K' (rei branco) ou 'p' (peão preto).
    ///
    /// # Errors
    /// [`ErroDePeca::LetraInvalida`] se a letra não for de nenhuma peça.
    pub fn de_letra(letra: char) -> Result<Self, ErroDePeca> {
        let cor = COR_POR_CAIXA[usize::from(letra.is_ascii_uppercase())];
        LETRAS
            .iter()
            .position(|&candidata| candidata == letra.to_ascii_lowercase())
            .map(|indice| Self::nova(TipoDePeca::TODOS[indice], cor))
            .ok_or(ErroDePeca::LetraInvalida(letra))
    }
}

impl fmt::Display for ErroDePeca {
    fn fmt(&self, formatador: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::LetraInvalida(letra) = self;
        write!(
            formatador,
            "letra de peça inválida: '{letra}' (use K Q R B N P ou k q r b n p)"
        )
    }
}

impl std::error::Error for ErroDePeca {}

impl TipoDePeca {
    /// Posição do tipo em tabelas de seis entradas, na ordem de [`TipoDePeca::TODOS`].
    #[must_use]
    pub const fn indice(self) -> usize {
        self as usize
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn pecas_brancas_tem_letra_maiuscula() {
        assert_eq!(Peca::nova(TipoDePeca::Rei, Cor::Brancas).letra(), 'K');
        assert_eq!(Peca::nova(TipoDePeca::Cavalo, Cor::Brancas).letra(), 'N');
    }

    #[test]
    fn pecas_pretas_tem_letra_minuscula() {
        assert_eq!(Peca::nova(TipoDePeca::Dama, Cor::Pretas).letra(), 'q');
        assert_eq!(Peca::nova(TipoDePeca::Peao, Cor::Pretas).letra(), 'p');
    }

    #[test]
    fn le_a_peca_pela_letra() -> Result<(), ErroDePeca> {
        assert_eq!(
            Peca::de_letra('R')?,
            Peca::nova(TipoDePeca::Torre, Cor::Brancas)
        );
        assert_eq!(
            Peca::de_letra('b')?,
            Peca::nova(TipoDePeca::Bispo, Cor::Pretas)
        );
        Ok(())
    }

    #[test]
    fn todas_as_doze_letras_vao_e_voltam() -> Result<(), ErroDePeca> {
        for letra in "KQRBNPkqrbnp".chars() {
            assert_eq!(Peca::de_letra(letra)?.letra(), letra);
        }
        Ok(())
    }

    #[test]
    fn letra_que_nao_e_peca_e_recusada() {
        assert_eq!(Peca::de_letra('x'), Err(ErroDePeca::LetraInvalida('x')));
        assert_eq!(Peca::de_letra('é'), Err(ErroDePeca::LetraInvalida('é')));
    }

    #[test]
    fn o_erro_explica_o_problema_em_portugues() {
        assert_eq!(
            ErroDePeca::LetraInvalida('x').to_string(),
            "letra de peça inválida: 'x' (use K Q R B N P ou k q r b n p)"
        );
    }

    #[test]
    fn cada_tipo_tem_um_indice_para_tabelas() {
        let indices = TipoDePeca::TODOS.map(TipoDePeca::indice);

        assert_eq!(indices, [0, 1, 2, 3, 4, 5]);
    }
}
