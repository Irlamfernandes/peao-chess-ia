//! As 64 casas do tabuleiro.

use std::fmt;

/// Quantas colunas (e quantas fileiras) o tabuleiro tem.
const LADO: u8 = 8;

/// Quantas casas o tabuleiro tem.
const CASAS: u8 = LADO * LADO;

/// Uma casa do tabuleiro, de a1 até h8.
///
/// Guardada como índice de 0 a 63, fileira por fileira a partir da primeira
/// fileira das brancas: a1 = 0, h1 = 7, a2 = 8, ..., h8 = 63. Esse formato vira
/// direto a posição num array de 64 casas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Casa(u8);

/// Por que uma casa não pôde ser criada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDeCasa {
    /// Coluna ou fileira maior que 7 (as coordenadas começam em 0).
    ForaDoTabuleiro {
        /// A coluna pedida.
        coluna: u8,
        /// A fileira pedida.
        fileira: u8,
    },
    /// O texto não é o nome de uma casa (letra de a a h seguida de número de 1 a 8).
    NomeInvalido(String),
}

impl Casa {
    /// Cria a casa a partir da coluna (0 = a) e da fileira (0 = 1).
    ///
    /// # Errors
    /// [`ErroDeCasa::ForaDoTabuleiro`] se a coluna ou a fileira passar de 7.
    pub const fn de_coordenadas(coluna: u8, fileira: u8) -> Result<Self, ErroDeCasa> {
        match (coluna, fileira) {
            (0..LADO, 0..LADO) => Ok(Self(fileira * LADO + coluna)),
            _ => Err(ErroDeCasa::ForaDoTabuleiro { coluna, fileira }),
        }
    }

    /// Lê a casa pelo nome algébrico, como "e4".
    ///
    /// # Errors
    /// [`ErroDeCasa::NomeInvalido`] se o texto não for de "a1" até "h8".
    pub fn de_texto(texto: &str) -> Result<Self, ErroDeCasa> {
        match texto.as_bytes() {
            [coluna @ b'a'..=b'h', fileira @ b'1'..=b'8'] => {
                Self::de_coordenadas(coluna - b'a', fileira - b'1')
            }
            _ => Err(ErroDeCasa::NomeInvalido(texto.to_owned())),
        }
    }

    /// A coluna, de 0 (coluna a) até 7 (coluna h).
    #[must_use]
    pub const fn coluna(self) -> u8 {
        self.0 % LADO
    }

    /// A fileira, de 0 (fileira 1) até 7 (fileira 8).
    #[must_use]
    pub const fn fileira(self) -> u8 {
        self.0 / LADO
    }

    /// A casa do índice, de 0 (a1) a 63 (h8); de 64 em diante, volta a contar da a1. Sem
    /// conferência, para os percursos rápidos dos mapas.
    #[must_use]
    pub const fn do_indice(indice: u8) -> Self {
        Self(indice % CASAS)
    }

    /// A posição da casa num array de 64 casas.
    #[must_use]
    pub const fn indice(self) -> usize {
        self.0 as usize
    }
}

impl fmt::Display for Casa {
    /// Escreve o nome algébrico, como "e4".
    fn fmt(&self, formatador: &mut fmt::Formatter<'_>) -> fmt::Result {
        let coluna = char::from(b'a' + self.coluna());
        let fileira = char::from(b'1' + self.fileira());
        write!(formatador, "{coluna}{fileira}")
    }
}

impl fmt::Display for ErroDeCasa {
    fn fmt(&self, formatador: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ForaDoTabuleiro { coluna, fileira } => write!(
                formatador,
                "coordenadas fora do tabuleiro: coluna {coluna}, fileira {fileira}"
            ),
            Self::NomeInvalido(texto) => {
                write!(
                    formatador,
                    "nome de casa inválido: '{texto}' (use de a1 até h8)"
                )
            }
        }
    }
}

impl std::error::Error for ErroDeCasa {}

/// Quantas casas o tabuleiro tem.
const TOTAL_DE_CASAS: u8 = LADO * LADO;

impl Casa {
    /// A casa deslocada de `colunas` e `fileiras` (podem ser negativas), ou `None` se sair do tabuleiro.
    #[must_use]
    pub fn deslocada(self, colunas: i8, fileiras: i8) -> Option<Self> {
        let coluna = self.coluna().checked_add_signed(colunas)?;
        let fileira = self.fileira().checked_add_signed(fileiras)?;
        Self::de_coordenadas(coluna, fileira).ok()
    }

    /// As 64 casas, de a1 até h8, fileira por fileira.
    pub fn todas() -> impl Iterator<Item = Self> {
        (0..TOTAL_DE_CASAS).map(Self)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_casa_do_indice_conta_de_a1_a_h8() -> Result<(), ErroDeCasa> {
        assert_eq!(Casa::do_indice(0), Casa::de_texto("a1")?);
        assert_eq!(Casa::do_indice(9), Casa::de_texto("b2")?);
        assert_eq!(Casa::do_indice(63), Casa::de_texto("h8")?);
        assert_eq!(Casa::do_indice(64), Casa::de_texto("a1")?);
        Ok(())
    }

    #[test]
    fn a_casa_a1_fica_na_primeira_coluna_e_na_primeira_fileira() -> Result<(), ErroDeCasa> {
        let casa = Casa::de_coordenadas(0, 0)?;

        assert_eq!((casa.coluna(), casa.fileira()), (0, 0));
        Ok(())
    }

    #[test]
    fn le_a_casa_pelo_nome_algebrico() -> Result<(), ErroDeCasa> {
        let casa = Casa::de_texto("e4")?;

        assert_eq!((casa.coluna(), casa.fileira()), (4, 3));
        Ok(())
    }

    #[test]
    fn escreve_a_casa_pelo_nome_algebrico() -> Result<(), ErroDeCasa> {
        assert_eq!(Casa::de_coordenadas(7, 7)?.to_string(), "h8");
        Ok(())
    }

    #[test]
    fn o_indice_vai_de_a1_ate_h8_fileira_por_fileira() -> Result<(), ErroDeCasa> {
        assert_eq!(Casa::de_texto("a1")?.indice(), 0);
        assert_eq!(Casa::de_texto("h1")?.indice(), 7);
        assert_eq!(Casa::de_texto("a2")?.indice(), 8);
        assert_eq!(Casa::de_texto("h8")?.indice(), 63);
        Ok(())
    }

    #[test]
    fn coordenadas_fora_do_tabuleiro_sao_recusadas() {
        assert_eq!(
            Casa::de_coordenadas(8, 0),
            Err(ErroDeCasa::ForaDoTabuleiro {
                coluna: 8,
                fileira: 0
            })
        );
    }

    #[test]
    fn nomes_que_nao_sao_casas_sao_recusados() {
        for texto in ["", "e", "i4", "e9", "e44", "E4"] {
            assert_eq!(
                Casa::de_texto(texto),
                Err(ErroDeCasa::NomeInvalido(texto.to_owned()))
            );
        }
    }

    #[test]
    fn os_erros_explicam_o_problema_em_portugues() {
        let fora = ErroDeCasa::ForaDoTabuleiro {
            coluna: 8,
            fileira: 0,
        };
        let nome = ErroDeCasa::NomeInvalido("i9".to_owned());

        assert_eq!(
            fora.to_string(),
            "coordenadas fora do tabuleiro: coluna 8, fileira 0"
        );
        assert_eq!(
            nome.to_string(),
            "nome de casa inválido: 'i9' (use de a1 até h8)"
        );
    }

    #[test]
    fn deslocar_a_casa_soma_colunas_e_fileiras() -> Result<(), ErroDeCasa> {
        assert_eq!(
            Casa::de_texto("e4")?.deslocada(1, 2),
            Some(Casa::de_texto("f6")?)
        );
        assert_eq!(
            Casa::de_texto("e4")?.deslocada(-4, -3),
            Some(Casa::de_texto("a1")?)
        );
        Ok(())
    }

    #[test]
    fn deslocar_para_fora_do_tabuleiro_nao_da_casa() -> Result<(), ErroDeCasa> {
        assert_eq!(Casa::de_texto("a1")?.deslocada(-1, 0), None);
        assert_eq!(Casa::de_texto("a1")?.deslocada(0, -1), None);
        assert_eq!(Casa::de_texto("h8")?.deslocada(1, 0), None);
        assert_eq!(Casa::de_texto("h8")?.deslocada(0, 1), None);
        Ok(())
    }

    #[test]
    fn todas_as_casas_vao_de_a1_ate_h8() -> Result<(), ErroDeCasa> {
        let casas: Vec<Casa> = Casa::todas().collect();

        assert_eq!(casas.len(), 64);
        assert_eq!(casas.first(), Some(&Casa::de_texto("a1")?));
        assert_eq!(casas.last(), Some(&Casa::de_texto("h8")?));
        Ok(())
    }
}
