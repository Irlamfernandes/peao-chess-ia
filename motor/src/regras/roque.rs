//! Direitos de roque: que roques ainda são permitidos na partida.
//!
//! Cada lado pode rocar pequeno (com a torre do lado do rei) ou grande (com a
//! torre do lado da dama). O direito se perde para sempre quando o rei ou a
//! torre daquele lado se movem.

use crate::regras::cor::Cor;
use crate::regras::fen::{CampoDoFen, ErroDeFen};

/// De que lado é o roque.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LadoDoRoque {
    /// Com a torre do lado do rei (coluna h).
    Pequeno,
    /// Com a torre do lado da dama (coluna a).
    Grande,
}

/// Tabela de despacho: letra do FEN → (cor, lado), na ordem em que o FEN as escreve.
const LETRAS_DE_ROQUE: [(char, Cor, LadoDoRoque); 4] = [
    ('K', Cor::Brancas, LadoDoRoque::Pequeno),
    ('Q', Cor::Brancas, LadoDoRoque::Grande),
    ('k', Cor::Pretas, LadoDoRoque::Pequeno),
    ('q', Cor::Pretas, LadoDoRoque::Grande),
];

/// Que roques ainda são permitidos, por cor e por lado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DireitosDeRoque {
    /// `permitidos[indice da cor][lado]`.
    permitidos: [[bool; 2]; 2],
}

impl DireitosDeRoque {
    /// Nenhum roque permitido.
    #[must_use]
    pub const fn nenhum() -> Self {
        Self {
            permitidos: [[false; 2]; 2],
        }
    }

    /// Os quatro roques permitidos, como no começo da partida.
    #[must_use]
    pub const fn todos() -> Self {
        Self {
            permitidos: [[true; 2]; 2],
        }
    }

    /// Esse roque ainda é permitido?
    #[must_use]
    pub const fn tem(self, cor: Cor, lado: LadoDoRoque) -> bool {
        self.permitidos[cor.indice()][lado as usize]
    }

    /// Lê o campo de roques do FEN, como `KQkq`, `Kq` ou `-`.
    ///
    /// # Errors
    /// [`ErroDeFen`] no campo [`CampoDoFen::Roques`] se o texto não for letras
    /// de `KQkq` (sem repetir, nessa ordem) ou `-`.
    pub fn de_fen(texto: &str) -> Result<Self, ErroDeFen> {
        // Liga os direitos das letras conhecidas e confere se, reescrito, o
        // resultado é igual ao texto: assim letra estranha, repetida, fora de
        // ordem ou texto vazio caem todos na mesma verificação.
        let direitos = texto.chars().fold(Self::nenhum(), Self::com_letra);
        (direitos.para_fen() == texto)
            .then_some(direitos)
            .ok_or_else(|| {
                ErroDeFen::novo(
                    CampoDoFen::Roques,
                    format!("'{texto}' não é válido (use letras de KQkq nessa ordem, ou -)"),
                )
            })
    }

    /// Escreve o campo de roques do FEN (`-` quando não há nenhum).
    #[must_use]
    pub fn para_fen(self) -> String {
        let letras: String = LETRAS_DE_ROQUE
            .iter()
            .filter(|(_, cor, lado)| self.tem(*cor, *lado))
            .map(|(letra, _, _)| letra)
            .collect();
        Some(letras)
            .filter(|letras| !letras.is_empty())
            .unwrap_or_else(|| "-".to_owned())
    }

    /// Liga o direito correspondente à letra (letras desconhecidas não mudam nada).
    fn com_letra(self, letra: char) -> Self {
        LETRAS_DE_ROQUE
            .iter()
            .filter(|(candidata, _, _)| *candidata == letra)
            .fold(self, |direitos, &(_, cor, lado)| direitos.com(cor, lado))
    }

    const fn com(self, cor: Cor, lado: LadoDoRoque) -> Self {
        let mut permitidos = self.permitidos;
        permitidos[cor.indice()][lado as usize] = true;
        Self { permitidos }
    }
}

impl DireitosDeRoque {
    /// Os mesmos direitos, sem o roque indicado (ex.: quando a torre daquele lado se move).
    #[must_use]
    pub const fn sem(self, cor: Cor, lado: LadoDoRoque) -> Self {
        let mut permitidos = self.permitidos;
        permitidos[cor.indice()][lado as usize] = false;
        Self { permitidos }
    }
}

/// A coluna onde o rei começa (e), de onde sai todo roque.
pub(crate) const COLUNA_DO_REI: u8 = 4;

/// A fileira do rei e das torres no começo, por índice da cor: 1 para as brancas, 8 para as pretas.
pub(crate) const FILEIRA_DO_REI: [u8; 2] = [0, 7];

/// A geometria de um roque: quanto o rei anda, de onde para onde vai a torre, e que casas importam.
pub(crate) struct Roque {
    /// Que lado é.
    pub(crate) lado: LadoDoRoque,
    /// Quantas colunas o rei anda (+2 para o lado do rei, -2 para o lado da dama).
    pub(crate) salto_do_rei: i8,
    /// Coluna onde a torre começa.
    pub(crate) coluna_da_torre: u8,
    /// Coluna para onde a torre vai (do outro lado do rei).
    pub(crate) coluna_nova_da_torre: u8,
    /// Colunas que precisam estar vazias entre o rei e a torre.
    pub(crate) colunas_livres: &'static [u8],
    /// Colunas por onde o rei passa (inclusive onde está e onde chega), que não podem estar atacadas.
    pub(crate) colunas_seguras: &'static [u8],
}

/// Os dois roques: pequeno (e→g, torre h→f) e grande (e→c, torre a→d).
pub(crate) const ROQUES: [Roque; 2] = [
    Roque {
        lado: LadoDoRoque::Pequeno,
        salto_do_rei: 2,
        coluna_da_torre: 7,
        coluna_nova_da_torre: 5,
        colunas_livres: &[5, 6],
        colunas_seguras: &[4, 5, 6],
    },
    Roque {
        lado: LadoDoRoque::Grande,
        salto_do_rei: -2,
        coluna_da_torre: 0,
        coluna_nova_da_torre: 3,
        colunas_livres: &[1, 2, 3],
        colunas_seguras: &[4, 3, 2],
    },
];

/// Casas (pelo índice, a1 = 0) cujo rei ou torre, ao sair ou ser capturado, tira um direito de roque.
pub(crate) const CASAS_QUE_TIRAM_ROQUE: [(usize, Cor, LadoDoRoque); 8] = [
    (4, Cor::Brancas, LadoDoRoque::Pequeno),
    (4, Cor::Brancas, LadoDoRoque::Grande),
    (7, Cor::Brancas, LadoDoRoque::Pequeno),
    (0, Cor::Brancas, LadoDoRoque::Grande),
    (60, Cor::Pretas, LadoDoRoque::Pequeno),
    (60, Cor::Pretas, LadoDoRoque::Grande),
    (63, Cor::Pretas, LadoDoRoque::Pequeno),
    (56, Cor::Pretas, LadoDoRoque::Grande),
];

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn com_todos_os_direitos_os_quatro_roques_sao_permitidos() -> Result<(), ErroDeFen> {
        let direitos = DireitosDeRoque::de_fen("KQkq")?;

        assert!(direitos.tem(Cor::Brancas, LadoDoRoque::Pequeno));
        assert!(direitos.tem(Cor::Brancas, LadoDoRoque::Grande));
        assert!(direitos.tem(Cor::Pretas, LadoDoRoque::Pequeno));
        assert!(direitos.tem(Cor::Pretas, LadoDoRoque::Grande));
        assert_eq!(direitos, DireitosDeRoque::todos());
        Ok(())
    }

    #[test]
    fn tracinho_quer_dizer_nenhum_roque() -> Result<(), ErroDeFen> {
        assert_eq!(DireitosDeRoque::de_fen("-")?, DireitosDeRoque::nenhum());
        assert!(!DireitosDeRoque::nenhum().tem(Cor::Brancas, LadoDoRoque::Pequeno));
        Ok(())
    }

    #[test]
    fn direitos_parciais_valem_so_para_os_roques_indicados() -> Result<(), ErroDeFen> {
        let direitos = DireitosDeRoque::de_fen("Kq")?;

        assert!(direitos.tem(Cor::Brancas, LadoDoRoque::Pequeno));
        assert!(!direitos.tem(Cor::Brancas, LadoDoRoque::Grande));
        assert!(!direitos.tem(Cor::Pretas, LadoDoRoque::Pequeno));
        assert!(direitos.tem(Cor::Pretas, LadoDoRoque::Grande));
        Ok(())
    }

    #[test]
    fn escreve_os_direitos_no_formato_do_fen() -> Result<(), ErroDeFen> {
        for texto in ["KQkq", "Kq", "Q", "-"] {
            assert_eq!(DireitosDeRoque::de_fen(texto)?.para_fen(), texto);
        }
        Ok(())
    }

    #[test]
    fn recusa_textos_que_nao_sao_direitos_de_roque() {
        for texto in ["", "KX", "KK", "qk", "K-"] {
            assert_eq!(
                DireitosDeRoque::de_fen(texto),
                Err(ErroDeFen::novo(
                    CampoDoFen::Roques,
                    format!("'{texto}' não é válido (use letras de KQkq nessa ordem, ou -)")
                ))
            );
        }
    }

    #[test]
    fn tirar_um_direito_mantem_os_outros() {
        let direitos = DireitosDeRoque::todos().sem(Cor::Brancas, LadoDoRoque::Grande);

        assert!(!direitos.tem(Cor::Brancas, LadoDoRoque::Grande));
        assert!(direitos.tem(Cor::Brancas, LadoDoRoque::Pequeno));
        assert!(direitos.tem(Cor::Pretas, LadoDoRoque::Grande));
    }
}
