//! Um lance: de que casa para que casa, e em que peça o peão se promove.

use std::fmt;

use crate::regras::casa::Casa;
use crate::regras::peca::TipoDePeca;

/// Tabela de despacho: sufixo do texto do lance ↔ promoção (sem sufixo = sem promoção).
const PROMOCOES_POR_SUFIXO: [(&str, Option<TipoDePeca>); 5] = [
    ("", None),
    ("q", Some(TipoDePeca::Dama)),
    ("r", Some(TipoDePeca::Torre)),
    ("b", Some(TipoDePeca::Bispo)),
    ("n", Some(TipoDePeca::Cavalo)),
];

/// Um lance: a peça da origem vai para o destino; um peão que chega ao fim vira a peça da promoção.
///
/// Roque e en passant não precisam de marca: o roque é o rei andando duas
/// colunas, e o en passant é o peão capturando na casa de en passant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Lance {
    /// De onde a peça sai.
    pub origem: Casa,
    /// Para onde a peça vai.
    pub destino: Casa,
    /// Em que o peão se transforma ao chegar à última fileira, se for o caso.
    pub promocao: Option<TipoDePeca>,
}

/// Um texto que não é um lance válido, ou um lance que não pode ser jogado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroDeLance(pub String);

impl Lance {
    /// Um lance sem promoção.
    #[must_use]
    pub const fn novo(origem: Casa, destino: Casa) -> Self {
        Self {
            origem,
            destino,
            promocao: None,
        }
    }

    /// O mesmo lance, promovendo o peão à peça indicada.
    #[must_use]
    pub const fn com_promocao(self, tipo: TipoDePeca) -> Self {
        Self {
            promocao: Some(tipo),
            ..self
        }
    }

    /// Lê o lance na notação do protocolo UCI: `e2e4`, ou `e7e8q` para promover.
    ///
    /// # Errors
    /// [`ErroDeLance`] se o texto não for duas casas seguidas, opcionalmente, de `q`, `r`, `b` ou `n`.
    pub fn de_texto(texto: &str) -> Result<Self, ErroDeLance> {
        let erro = || {
            ErroDeLance(format!(
                "lance inválido: '{texto}' (use a notação e2e4, ou e7e8q para promover)"
            ))
        };
        let casa = |trecho: Option<&str>| trecho.and_then(|nome| Casa::de_texto(nome).ok());
        let origem = casa(texto.get(0..2)).ok_or_else(erro)?;
        let destino = casa(texto.get(2..4)).ok_or_else(erro)?;
        let sufixo = texto.get(4..).unwrap_or("-");
        let (_, promocao) = PROMOCOES_POR_SUFIXO
            .iter()
            .find(|(candidato, _)| *candidato == sufixo)
            .ok_or_else(erro)?;
        Ok(Self {
            origem,
            destino,
            promocao: *promocao,
        })
    }
}

impl fmt::Display for Lance {
    /// Escreve na notação do protocolo UCI, como `e2e4` ou `e7e8q`.
    fn fmt(&self, formatador: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sufixo = PROMOCOES_POR_SUFIXO
            .iter()
            .find(|(_, promocao)| *promocao == self.promocao)
            .map_or("", |&(sufixo, _)| sufixo);
        write!(formatador, "{}{}{sufixo}", self.origem, self.destino)
    }
}

impl fmt::Display for ErroDeLance {
    fn fmt(&self, formatador: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatador.write_str(&self.0)
    }
}

impl std::error::Error for ErroDeLance {}

#[cfg(test)]
mod testes {
    use super::*;

    type Resultado = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn le_o_lance_pela_origem_e_pelo_destino() -> Resultado {
        let lance = Lance::de_texto("e2e4")?;

        assert_eq!(lance.origem, Casa::de_texto("e2")?);
        assert_eq!(lance.destino, Casa::de_texto("e4")?);
        assert_eq!(lance.promocao, None);
        Ok(())
    }

    #[test]
    fn le_a_promocao_pela_letra_no_fim() -> Resultado {
        let lance = Lance::de_texto("e7e8n")?;

        assert_eq!(
            lance,
            Lance::novo(Casa::de_texto("e7")?, Casa::de_texto("e8")?)
                .com_promocao(TipoDePeca::Cavalo)
        );
        Ok(())
    }

    #[test]
    fn escreve_o_mesmo_texto_que_leu() -> Resultado {
        for texto in ["e2e4", "g1f3", "a7a8q", "h2h1r", "b7c8b", "d7d8n"] {
            assert_eq!(Lance::de_texto(texto)?.to_string(), texto);
        }
        Ok(())
    }

    #[test]
    fn recusa_textos_que_nao_sao_lances() {
        for texto in ["", "e2", "e2e", "e2e9", "x2e4", "e7e8k", "e7e8qq", "e2e4 "] {
            assert_eq!(
                Lance::de_texto(texto),
                Err(ErroDeLance(format!(
                    "lance inválido: '{texto}' (use a notação e2e4, ou e7e8q para promover)"
                )))
            );
        }
    }

    #[test]
    fn o_erro_mostra_a_mensagem() {
        assert_eq!(ErroDeLance("motivo".to_owned()).to_string(), "motivo");
    }
}
