//! O desenho do tabuleiro em texto, com os símbolos das peças, para o painel.

use std::iter::once;

use crate::regras::casa::Casa;
use crate::regras::tabuleiro::Tabuleiro;

/// O símbolo de cada peça: `[índice da cor][índice do tipo]` (rei, dama, torre, bispo, cavalo, peão).
const SIMBOLOS: [[char; 6]; 2] = [
    ['♔', '♕', '♖', '♗', '♘', '♙'],
    ['♚', '♛', '♜', '♝', '♞', '♟'],
];

/// O que aparece numa casa vazia.
const CASA_VAZIA: char = '·';

/// As letras das colunas, em cima e embaixo do desenho.
const LETRAS_DAS_COLUNAS: &str = "  a b c d e f g h";

/// Quantas colunas (e fileiras) o tabuleiro tem.
const LADO_DO_TABULEIRO: u8 = 8;

/// Desenha o tabuleiro visto pelas brancas, com as colunas e as fileiras nas bordas.
#[must_use]
pub fn desenhar(tabuleiro: &Tabuleiro) -> String {
    let fileiras = (0..LADO_DO_TABULEIRO)
        .rev()
        .map(|fileira| desenhar_fileira(tabuleiro, fileira));
    once(LETRAS_DAS_COLUNAS.to_owned())
        .chain(fileiras)
        .chain(once(LETRAS_DAS_COLUNAS.to_owned()))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Uma fileira, com o número dela dos dois lados.
fn desenhar_fileira(tabuleiro: &Tabuleiro, fileira: u8) -> String {
    let casas: Vec<String> = (0..LADO_DO_TABULEIRO)
        .map(|coluna| simbolo(tabuleiro, coluna, fileira).to_string())
        .collect();
    let numero = fileira + 1;
    format!("{numero} {} {numero}", casas.join(" "))
}

fn simbolo(tabuleiro: &Tabuleiro, coluna: u8, fileira: u8) -> char {
    Casa::de_coordenadas(coluna, fileira)
        .ok()
        .and_then(|casa| tabuleiro.peca_em(casa))
        .map_or(CASA_VAZIA, |peca| {
            SIMBOLOS[peca.cor.indice()][peca.tipo.indice()]
        })
}

#[cfg(test)]
mod testes {
    use super::*;

    type Resultado = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn desenha_a_posicao_inicial_vista_pelas_brancas() {
        assert_eq!(
            desenhar(&Tabuleiro::inicial()),
            "  a b c d e f g h\n\
             8 ♜ ♞ ♝ ♛ ♚ ♝ ♞ ♜ 8\n\
             7 ♟ ♟ ♟ ♟ ♟ ♟ ♟ ♟ 7\n\
             6 · · · · · · · · 6\n\
             5 · · · · · · · · 5\n\
             4 · · · · · · · · 4\n\
             3 · · · · · · · · 3\n\
             2 ♙ ♙ ♙ ♙ ♙ ♙ ♙ ♙ 2\n\
             1 ♖ ♘ ♗ ♕ ♔ ♗ ♘ ♖ 1\n\
             \x20 a b c d e f g h"
        );
    }

    #[test]
    fn desenha_cada_peca_na_sua_casa() -> Resultado {
        let tabuleiro = Tabuleiro::de_fen("8/8/8/8/8/8/8/K6k")?;

        let desenho = desenhar(&tabuleiro);

        assert_eq!(desenho.lines().nth(8), Some("1 ♔ · · · · · · ♚ 1"));
        Ok(())
    }
}
