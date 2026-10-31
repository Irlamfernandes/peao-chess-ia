//! v1 · Valor das peças e contar os pontos.
//!
//! Fonte: *Xadrez Vitorioso: Estratégias*, Seirawan e Silman, cap. 1 p. 12 ("para jogar
//! melhor, é preciso saber contar os pontos") e cap. 2 p. 15–16 (os valores das peças).
//! Ficha: `docs/ENSINAMENTOS.md`, v1.

use crate::regras::cor::Cor;
use crate::regras::peca::TipoDePeca;
use crate::regras::tabuleiro::Tabuleiro;

/// Os valores do livro, na ordem de [`TipoDePeca::indice`]: rei, dama, torre, bispo, cavalo, peão.
///
/// O rei fica com 0: o livro só dá valor às outras peças, e cada lado tem sempre um rei.
const VALORES: [u32; 6] = [0, 9, 5, 3, 3, 1];

/// Quantos pontos vale a peça (v1 R1 e R2).
#[must_use]
pub const fn valor(tipo: TipoDePeca) -> u32 {
    VALORES[tipo.indice()]
}

/// A soma dos valores das peças de uma cor (v1 R3).
#[must_use]
pub fn pontos(tabuleiro: &Tabuleiro, cor: Cor) -> u32 {
    tabuleiro
        .pecas()
        .filter(|(_, peca)| peca.cor == cor)
        .map(|(_, peca)| valor(peca.tipo))
        .sum()
}

/// Os pontos da cor menos os do adversário (v1 R4).
#[must_use]
pub fn saldo(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    let meus = i64::from(pontos(tabuleiro, cor));
    let dele = i64::from(pontos(tabuleiro, cor.oposta()));
    // No máximo 103 pontos de cada lado (oito peões promovidos a dama): cabe com folga.
    i32::try_from(meus - dele).unwrap_or_default()
}

/// `Material: eu 39 × 30 adversário (saldo +9)`, do ponto de vista da cor (v1 R6).
#[must_use]
pub fn descrever_material(tabuleiro: &Tabuleiro, eu: Cor) -> String {
    let saldo = saldo(tabuleiro, eu);
    let saldo_escrito = [format!("{saldo:+}"), "0".to_owned()][usize::from(saldo == 0)].clone();
    format!(
        "Material: eu {} × {} adversário (saldo {saldo_escrito})",
        pontos(tabuleiro, eu),
        pontos(tabuleiro, eu.oposta()),
    )
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::fen::ErroDeFen;

    // v1 R1: peão 1, cavalo 3, bispo 3, torre 5, dama 9 (p. 15).
    #[test]
    fn cada_peca_vale_os_pontos_do_livro() {
        assert_eq!(valor(TipoDePeca::Peao), 1);
        assert_eq!(valor(TipoDePeca::Cavalo), 3);
        assert_eq!(valor(TipoDePeca::Bispo), 3);
        assert_eq!(valor(TipoDePeca::Torre), 5);
        assert_eq!(valor(TipoDePeca::Dama), 9);
    }

    // v1 R2: o rei não entra na conta.
    #[test]
    fn o_rei_nao_entra_na_conta() -> Result<(), ErroDeFen> {
        let so_os_reis = Tabuleiro::de_fen("4k3/8/8/8/8/8/8/4K3")?;

        assert_eq!(valor(TipoDePeca::Rei), 0);
        assert_eq!(pontos(&so_os_reis, Cor::Brancas), 0);
        assert_eq!(pontos(&so_os_reis, Cor::Pretas), 0);
        Ok(())
    }

    // v1 R1 e R3: na posição inicial, cada lado tem 39 pontos.
    #[test]
    fn na_posicao_inicial_cada_lado_tem_39_pontos() {
        let inicial = Tabuleiro::inicial();

        assert_eq!(pontos(&inicial, Cor::Brancas), 39);
        assert_eq!(pontos(&inicial, Cor::Pretas), 39);
    }

    // v1 R3: o exemplo da p. 12 (duas torres e quatro peões = 14; torre, bispo, cavalo e cinco peões = 16).
    #[test]
    fn soma_os_pontos_do_exemplo_do_livro() -> Result<(), ErroDeFen> {
        let exemplo = Tabuleiro::de_fen("r1b3k1/ppppp3/2n5/8/8/8/PPPP4/R4R1K")?;

        assert_eq!(pontos(&exemplo, Cor::Brancas), 14);
        assert_eq!(pontos(&exemplo, Cor::Pretas), 16);
        Ok(())
    }

    // v1 R6: a frase do painel, do ponto de vista de uma cor.
    #[test]
    fn descreve_o_material_de_quem_jogou() -> Result<(), ErroDeFen> {
        let exemplo = Tabuleiro::de_fen("r1b3k1/ppppp3/2n5/8/8/8/PPPP4/R4R1K")?;

        assert_eq!(
            descrever_material(&exemplo, Cor::Pretas),
            "Material: eu 16 × 14 adversário (saldo +2)"
        );
        assert_eq!(
            descrever_material(&exemplo, Cor::Brancas),
            "Material: eu 14 × 16 adversário (saldo -2)"
        );
        assert_eq!(
            descrever_material(&Tabuleiro::inicial(), Cor::Brancas),
            "Material: eu 39 × 39 adversário (saldo 0)"
        );
        Ok(())
    }

    // v1 R4: no exemplo da p. 12, as brancas estão com −2 e as pretas com +2.
    #[test]
    fn o_saldo_e_os_meus_pontos_menos_os_do_adversario() -> Result<(), ErroDeFen> {
        let exemplo = Tabuleiro::de_fen("r1b3k1/ppppp3/2n5/8/8/8/PPPP4/R4R1K")?;

        assert_eq!(saldo(&exemplo, Cor::Brancas), -2);
        assert_eq!(saldo(&exemplo, Cor::Pretas), 2);
        assert_eq!(saldo(&Tabuleiro::inicial(), Cor::Brancas), 0);
        Ok(())
    }
}
