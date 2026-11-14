//! A notação algébrica padrão (SAN) de um lance, como `Nf3`, `exd5`, `O-O` e `e8=Q+`.
//!
//! O PGN, que o `PyChess` lê, exige as letras do inglês (K, Q, R, B, N): é o formato do arquivo,
//! não um texto para o usuário ler. O painel continua narrando em português.

use crate::regras::lance::Lance;
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;

/// As letras do PGN, na ordem de [`TipoDePeca::indice`]: o peão não tem letra.
const LETRAS: [&str; 6] = ["K", "Q", "R", "B", "N", ""];

/// O roque pelo lado: `[grande, pequeno]`.
const ROQUES: [&str; 2] = ["O-O-O", "O-O"];

/// O fim do lance, por `[sem xeque, xeque, xeque-mate]`.
const SUFIXOS: [&str; 3] = ["", "+", "#"];

impl Posicao {
    /// O lance na notação algébrica padrão. O lance precisa ser legal nesta posição.
    #[must_use]
    pub fn san(&self, lance: Lance) -> String {
        let corpo = self
            .tabuleiro
            .peca_em(lance.origem)
            .map_or_else(|| lance.to_string(), |peca| self.corpo(lance, peca));
        format!("{corpo}{}", self.sufixo(lance))
    }

    /// O lance sem o sinal de xeque: o roque, ou a peça, o desempate, a captura e a casa.
    fn corpo(&self, lance: Lance, peca: Peca) -> String {
        let colunas = lance.destino.coluna().abs_diff(lance.origem.coluna());
        let e_roque = [peca.tipo == TipoDePeca::Rei, colunas == 2] == [true; 2];
        let roque = ROQUES[usize::from(lance.destino.coluna() > lance.origem.coluna())];
        [self.comum(lance, peca), roque.to_owned()][usize::from(e_roque)].clone()
    }

    /// `Nbd7`, `exd5`, `e8=Q`.
    fn comum(&self, lance: Lance, peca: Peca) -> String {
        let peao = peca.tipo == TipoDePeca::Peao;
        let captura = self.tabuleiro.peca_em(lance.destino).is_some()
            | (peao & (lance.origem.coluna() != lance.destino.coluna()));
        let origem = lance.origem.to_string();
        let coluna_de_origem = &origem[..1];
        let desempate = [self.desempate(lance, peca), coluna_de_origem.to_owned()]
            [usize::from(peao & captura)]
        .clone();
        let promocao = lance
            .promocao
            .map_or_else(String::new, |tipo| format!("={}", LETRAS[tipo.indice()]));
        format!(
            "{}{desempate}{}{}{promocao}",
            LETRAS[peca.tipo.indice()],
            ["", "x"][usize::from(captura)],
            lance.destino
        )
    }

    /// Outra peça igual que também vai para a casa: a coluna desempata; senão, a fileira;
    /// senão, as duas. O peão nunca precisa.
    fn desempate(&self, lance: Lance, peca: Peca) -> String {
        let rivais: Vec<_> = self
            .lances_legais()
            .into_iter()
            .filter(|outro| {
                [outro.destino == lance.destino, outro.origem != lance.origem] == [true; 2]
            })
            .filter(|outro| self.tabuleiro.peca_em(outro.origem) == Some(peca))
            .filter(|_| peca.tipo != TipoDePeca::Peao)
            .collect();
        let mesma_coluna = rivais
            .iter()
            .any(|outro| outro.origem.coluna() == lance.origem.coluna());
        let mesma_fileira = rivais
            .iter()
            .any(|outro| outro.origem.fileira() == lance.origem.fileira());
        let origem = lance.origem.to_string();
        let opcoes = [
            String::new(),
            origem[..1].to_owned(),
            origem[1..].to_owned(),
            origem.clone(),
        ];
        let indice = usize::from(!rivais.is_empty())
            * (1 + usize::from(mesma_coluna) * (1 + usize::from(mesma_fileira)));
        opcoes[indice].clone()
    }

    /// `+` se o lance dá xeque, `#` se dá mate.
    fn sufixo(&self, lance: Lance) -> &'static str {
        let depois = self.com_lance(lance);
        let xeque = depois.em_xeque();
        SUFIXOS[usize::from(xeque) + usize::from(xeque && !depois.tem_lance_legal())]
    }
}

#[cfg(test)]
mod testes {
    use crate::regras::lance::Lance;
    use crate::regras::posicao::Posicao;

    type Erro = Box<dyn std::error::Error>;

    fn san(fen: &str, lance: &str) -> Result<String, Erro> {
        Ok(Posicao::de_fen(fen)?.san(Lance::de_texto(lance)?))
    }

    #[test]
    fn peao_e_peca_simples() -> Result<(), Erro> {
        assert_eq!(san(crate::regras::posicao::FEN_INICIAL, "e2e4")?, "e4");
        assert_eq!(san(crate::regras::posicao::FEN_INICIAL, "g1f3")?, "Nf3");
        Ok(())
    }

    #[test]
    fn capturas_de_peca_de_peao_e_en_passant() -> Result<(), Erro> {
        let posicao = "4k3/8/8/3pP3/8/2n5/8/1B2K3 w - d6 0 1";

        assert_eq!(san(posicao, "b1d3")?, "Bd3");
        assert_eq!(san(posicao, "e5d6")?, "exd6");
        assert_eq!(san("4k3/8/8/3p4/4P3/8/8/4K3 w - - 0 1", "e4d5")?, "exd5");
        assert_eq!(san("4k3/8/8/8/8/2n5/8/1B2K3 w - - 0 1", "b1c2")?, "Bc2");
        assert_eq!(san("4k3/8/8/8/3n4/8/8/1Q2K3 w - - 0 1", "b1d3")?, "Qd3");
        assert_eq!(san("4k3/8/8/8/8/2n5/8/1Q2K3 w - - 0 1", "b1c2")?, "Qc2");
        assert_eq!(san("4k3/8/8/8/8/8/2n5/1Q2K3 w - - 0 1", "b1c2")?, "Qxc2");
        Ok(())
    }

    // Sem peça na origem não há lance a escrever: sai como o UCI escreve.
    #[test]
    fn sem_peca_na_origem_sai_como_no_uci() -> Result<(), Erro> {
        assert_eq!(san(crate::regras::posicao::FEN_INICIAL, "e4e5")?, "e4e5");
        Ok(())
    }

    #[test]
    fn roques() -> Result<(), Erro> {
        let posicao = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";

        assert_eq!(san(posicao, "e1g1")?, "O-O");
        assert_eq!(san(posicao, "e1c1")?, "O-O-O");
        Ok(())
    }

    #[test]
    fn promocao_xeque_e_mate() -> Result<(), Erro> {
        assert_eq!(san("8/4P3/8/8/8/8/8/k1K5 w - - 0 1", "e7e8q")?, "e8=Q");
        assert_eq!(san("k7/4P3/8/8/8/8/8/2K5 w - - 0 1", "e7e8q")?, "e8=Q+");
        assert_eq!(san("k7/8/1K6/8/8/8/8/7R w - - 0 1", "h1h8")?, "Rh8#");
        Ok(())
    }

    // Duas peças iguais podem ir para a mesma casa: a coluna, a fileira ou as duas desempatam.
    #[test]
    fn desempata_pela_coluna_pela_fileira_e_pelas_duas() -> Result<(), Erro> {
        assert_eq!(san("4k3/8/8/8/8/8/4K3/R6R w - - 0 1", "a1d1")?, "Rad1");
        assert_eq!(san("4k3/R7/8/8/8/8/8/R3K3 w - - 0 1", "a1a4")?, "R1a4");
        assert_eq!(san("k7/8/8/8/8/2Q1Q3/8/2Q1K3 w - - 0 1", "c3d2")?, "Qc3d2");
        Ok(())
    }
}
