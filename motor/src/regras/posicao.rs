//! A posição completa: tabuleiro, vez, roques, en passant e contadores (o FEN inteiro).

use std::num::NonZeroU32;
use std::str::FromStr;

use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::fen::{CampoDoFen, ErroDeFen};
use crate::regras::roque::DireitosDeRoque;
use crate::regras::tabuleiro::Tabuleiro;

/// O FEN da posição do começo da partida.
pub const FEN_INICIAL: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

/// Tabela de despacho: letra da vez no FEN ↔ cor, na ordem do índice da cor.
const LETRAS_DA_VEZ: [(&str, Cor); 2] = [("w", Cor::Brancas), ("b", Cor::Pretas)];

/// Tudo o que define uma posição: com isso dá para continuar a partida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Posicao {
    /// Onde está cada peça.
    pub tabuleiro: Tabuleiro,
    /// De quem é o próximo lance.
    pub vez: Cor,
    /// Que roques ainda são permitidos.
    pub roques: DireitosDeRoque,
    /// A casa onde um peão pode ser capturado en passant neste lance, se houver.
    pub en_passant: Option<Casa>,
    /// Meio-lances desde a última captura ou lance de peão (regra dos 50 lances).
    pub contador_dos_50_lances: u32,
    /// Número do lance: começa em 1 e sobe depois de cada lance das pretas.
    pub numero_do_lance: NonZeroU32,
}

impl Posicao {
    /// A posição do começo da partida.
    #[must_use]
    pub fn inicial() -> Self {
        Self {
            tabuleiro: Tabuleiro::inicial(),
            vez: Cor::Brancas,
            roques: DireitosDeRoque::todos(),
            en_passant: None,
            contador_dos_50_lances: 0,
            numero_do_lance: NonZeroU32::MIN,
        }
    }

    /// Lê o FEN completo, com os seis campos separados por espaço.
    ///
    /// # Errors
    /// [`ErroDeFen`] indicando o campo com problema.
    pub fn de_fen(texto: &str) -> Result<Self, ErroDeFen> {
        let [pecas, vez, roques, en_passant, contador, numero]: [&str; 6] = texto
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|campos: Vec<&str>| {
                ErroDeFen::novo(
                    CampoDoFen::Estrutura,
                    format!(
                        "são 6 campos separados por espaço, mas vieram {}",
                        campos.len()
                    ),
                )
            })?;
        Ok(Self {
            tabuleiro: Tabuleiro::de_fen(pecas)?,
            vez: ler_vez(vez)?,
            roques: DireitosDeRoque::de_fen(roques)?,
            en_passant: ler_en_passant(en_passant)?,
            contador_dos_50_lances: ler_numero(contador, CampoDoFen::Contador50)?,
            numero_do_lance: ler_numero(numero, CampoDoFen::NumeroDoLance)?,
        })
    }

    /// Escreve o FEN completo da posição.
    #[must_use]
    pub fn para_fen(&self) -> String {
        let (vez, _) = LETRAS_DA_VEZ[self.vez.indice()];
        let en_passant = self
            .en_passant
            .map_or_else(|| "-".to_owned(), |casa| casa.to_string());
        format!(
            "{} {vez} {} {en_passant} {} {}",
            self.tabuleiro.para_fen(),
            self.roques.para_fen(),
            self.contador_dos_50_lances,
            self.numero_do_lance
        )
    }
}

fn ler_vez(texto: &str) -> Result<Cor, ErroDeFen> {
    LETRAS_DA_VEZ
        .iter()
        .find(|(letra, _)| *letra == texto)
        .map(|&(_, cor)| cor)
        .ok_or_else(|| {
            ErroDeFen::novo(
                CampoDoFen::Vez,
                format!("'{texto}' não é válido (use w para as brancas ou b para as pretas)"),
            )
        })
}

/// `-` quer dizer que não há en passant; qualquer outra coisa precisa ser uma casa.
fn ler_en_passant(texto: &str) -> Result<Option<Casa>, ErroDeFen> {
    (texto != "-")
        .then(|| Casa::de_texto(texto))
        .transpose()
        .map_err(|erro| ErroDeFen::novo(CampoDoFen::EnPassant, erro.to_string()))
}

/// Lê um número do FEN; o tipo de destino decide o que é válido (ex.: `NonZeroU32` recusa o 0).
fn ler_numero<T: FromStr>(texto: &str, campo: CampoDoFen) -> Result<T, ErroDeFen> {
    texto.parse().map_err(|_| {
        ErroDeFen::novo(
            campo,
            format!("'{texto}' não é um número válido para este campo"),
        )
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::roque::LadoDoRoque;

    type Resultado = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn le_todos_os_campos_da_posicao_inicial() -> Resultado {
        let posicao = Posicao::de_fen(FEN_INICIAL)?;

        assert_eq!(posicao.tabuleiro, Tabuleiro::inicial());
        assert_eq!(posicao.vez, Cor::Brancas);
        assert_eq!(posicao.roques, DireitosDeRoque::todos());
        assert_eq!(posicao.en_passant, None);
        assert_eq!(posicao.contador_dos_50_lances, 0);
        assert_eq!(posicao.numero_do_lance.get(), 1);
        Ok(())
    }

    #[test]
    fn a_posicao_inicial_e_a_mesma_do_fen_inicial() -> Resultado {
        assert_eq!(Posicao::inicial(), Posicao::de_fen(FEN_INICIAL)?);
        Ok(())
    }

    #[test]
    fn le_a_vez_os_roques_o_en_passant_e_os_contadores() -> Resultado {
        let posicao = Posicao::de_fen("r3k2r/8/8/3pP3/8/8/8/R3K2R b Kq d6 12 40")?;

        assert_eq!(posicao.vez, Cor::Pretas);
        assert!(posicao.roques.tem(Cor::Brancas, LadoDoRoque::Pequeno));
        assert!(!posicao.roques.tem(Cor::Brancas, LadoDoRoque::Grande));
        assert_eq!(posicao.en_passant, Some(Casa::de_texto("d6")?));
        assert_eq!(posicao.contador_dos_50_lances, 12);
        assert_eq!(posicao.numero_do_lance.get(), 40);
        Ok(())
    }

    #[test]
    fn escreve_o_mesmo_fen_que_leu() -> Resultado {
        let fens = [
            FEN_INICIAL,
            "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6 0 2",
            "r3k2r/8/8/3pP3/8/8/8/R3K2R b Kq d6 12 40",
            "8/8/8/8/8/8/8/K6k w - - 0 1",
        ];
        for fen in fens {
            assert_eq!(Posicao::de_fen(fen)?.para_fen(), fen);
        }
        Ok(())
    }

    fn campo_do_erro(fen: &str) -> Option<CampoDoFen> {
        Posicao::de_fen(fen).err().map(|erro| erro.campo)
    }

    #[test]
    fn aponta_o_campo_errado_do_fen() {
        let casos = [
            ("8/8/8/8/8/8/8/8 w - - 0", CampoDoFen::Estrutura),
            ("8/8/8/8/8/8/8 w - - 0 1", CampoDoFen::Pecas),
            ("8/8/8/8/8/8/8/8 x - - 0 1", CampoDoFen::Vez),
            ("8/8/8/8/8/8/8/8 w KX - 0 1", CampoDoFen::Roques),
            ("8/8/8/8/8/8/8/8 w - e9 0 1", CampoDoFen::EnPassant),
            ("8/8/8/8/8/8/8/8 w - - -1 1", CampoDoFen::Contador50),
            ("8/8/8/8/8/8/8/8 w - - 0 0", CampoDoFen::NumeroDoLance),
        ];
        for (fen, campo) in casos {
            assert_eq!(campo_do_erro(fen), Some(campo), "FEN: {fen}");
        }
    }

    #[test]
    fn as_mensagens_explicam_o_problema() {
        let mensagem = |fen: &str| Posicao::de_fen(fen).err().map(|erro| erro.to_string());

        assert_eq!(
            mensagem("8/8/8/8/8/8/8/8 w - - 0"),
            Some(
                "FEN inválido (estrutura): são 6 campos separados por espaço, mas vieram 5"
                    .to_owned()
            )
        );
        assert_eq!(
            mensagem("8/8/8/8/8/8/8/8 x - - 0 1"),
            Some(
                "FEN inválido (vez): 'x' não é válido (use w para as brancas ou b para as pretas)"
                    .to_owned()
            )
        );
        assert_eq!(
            mensagem("8/8/8/8/8/8/8/8 w - e9 0 1"),
            Some(
                "FEN inválido (en passant): nome de casa inválido: 'e9' (use de a1 até h8)"
                    .to_owned()
            )
        );
        assert_eq!(
            mensagem("8/8/8/8/8/8/8/8 w - - 0 0"),
            Some(
                "FEN inválido (número do lance): '0' não é um número válido para este campo"
                    .to_owned()
            )
        );
    }
}
