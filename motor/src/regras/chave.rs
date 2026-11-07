//! A chave da posição: um número que identifica peças, vez, roques e en passant (v8 R1).
//!
//! Cada peça em cada casa tem um número pseudoaleatório fixo, e a chave é o "ou exclusivo" de
//! todos eles. Duas posições iguais dão a mesma chave, seja qual for o caminho até elas.

use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::peca::Peca;
use crate::regras::posicao::Posicao;
use crate::regras::roque::LadoDoRoque;

/// Constantes do `SplitMix64`: espalham um índice por todos os bits do número.
const PASSO: u64 = 0x9E37_79B9_7F4A_7C15;
const MISTURA_1: u64 = 0xBF58_476D_1CE4_E5B9;
const MISTURA_2: u64 = 0x94D0_49BB_1331_11EB;

/// Quantas casas tem o tabuleiro e quantos tipos de peça há.
const CASAS: u64 = 64;
const TIPOS: u64 = 6;

/// Onde começam os índices de cada parte da chave, depois dos 2 × 6 × 64 das peças.
const INDICE_DA_VEZ: u64 = 2 * TIPOS * CASAS;
const INDICE_DOS_ROQUES: u64 = INDICE_DA_VEZ + 1;
const INDICE_DO_EN_PASSANT: u64 = INDICE_DOS_ROQUES + 4;

/// Os quatro roques, na ordem dos índices.
const ROQUES: [(Cor, LadoDoRoque); 4] = [
    (Cor::Brancas, LadoDoRoque::Pequeno),
    (Cor::Brancas, LadoDoRoque::Grande),
    (Cor::Pretas, LadoDoRoque::Pequeno),
    (Cor::Pretas, LadoDoRoque::Grande),
];

/// O número fixo de um índice: sempre o mesmo, e sem tabela para guardar.
const fn numero(indice: u64) -> u64 {
    let semente = (indice + 1).wrapping_mul(PASSO);
    let primeira = (semente ^ (semente >> 30)).wrapping_mul(MISTURA_1);
    let segunda = (primeira ^ (primeira >> 27)).wrapping_mul(MISTURA_2);
    segunda ^ (segunda >> 31)
}

/// O número de uma peça numa casa.
fn numero_da_peca(casa: Casa, peca: Peca) -> u64 {
    let tipo = peca.cor.indice() * 6 + peca.tipo.indice();
    numero(tipo as u64 * CASAS + casa.indice() as u64)
}

impl Posicao {
    /// A chave da posição: igual para posições iguais, seja qual for o caminho (v8 R1).
    #[must_use]
    pub fn chave(&self) -> u64 {
        self.tabuleiro
            .pecas()
            .fold(self.chave_sem_as_pecas(), |chave, (casa, peca)| {
                chave ^ numero_da_peca(casa, peca)
            })
    }

    /// A parte da chave que não depende das peças: vez, roques e en passant.
    fn chave_sem_as_pecas(&self) -> u64 {
        let vez = numero(INDICE_DA_VEZ) * self.vez.indice() as u64;
        let en_passant = self.en_passant.map_or(0, |casa| {
            numero(INDICE_DO_EN_PASSANT + casa.indice() as u64)
        });
        ROQUES
            .iter()
            .zip(INDICE_DOS_ROQUES..)
            .filter(|((cor, lado), _)| self.roques.tem(*cor, *lado))
            .fold(vez ^ en_passant, |chave, (_, indice)| {
                chave ^ numero(indice)
            })
    }
}

#[cfg(test)]
mod testes {
    use crate::regras::lance::Lance;
    use crate::regras::posicao::Posicao;

    type Erro = Box<dyn std::error::Error>;

    fn chave(fen: &str) -> Result<u64, Erro> {
        Ok(Posicao::de_fen(fen)?.chave())
    }

    // v8 R1: voltar à mesma posição por outro caminho dá a mesma chave.
    #[test]
    fn a_mesma_posicao_tem_a_mesma_chave() -> Result<(), Erro> {
        let inicial = Posicao::inicial();

        let lances = ["g1f3", "g8f6", "f3g1", "f6g8"]
            .iter()
            .map(|texto| Lance::de_texto(texto))
            .collect::<Result<Vec<_>, _>>()?;

        let ida_e_volta = lances
            .iter()
            .fold(inicial, |posicao, &lance| posicao.com_lance(lance));

        assert_eq!(ida_e_volta.chave(), inicial.chave());
        Ok(())
    }

    // v8 R1: as peças, a vez, os roques e o en passant fazem parte da posição.
    #[test]
    fn a_vez_o_roque_e_o_en_passant_mudam_a_chave() -> Result<(), Erro> {
        let base = "r3k2r/8/8/8/4Pp2/8/8/R3K2R b KQkq - 0 1";
        let variacoes = [
            "r3k2r/8/8/8/4Pp2/8/8/R3K2R w KQkq - 0 1",
            "r3k2r/8/8/8/4Pp2/8/8/R3K2R b Qkq - 0 1",
            "r3k2r/8/8/8/4Pp2/8/8/R3K2R b Kkq - 0 1",
            "r3k2r/8/8/8/4Pp2/8/8/R3K2R b KQq - 0 1",
            "r3k2r/8/8/8/4Pp2/8/8/R3K2R b KQk - 0 1",
            "r3k2r/8/8/8/4Pp2/8/8/R3K2R b KQkq e3 0 1",
            "r3k2r/8/8/8/3P1p2/8/8/R3K2R b KQkq - 0 1",
        ];

        let chaves = variacoes
            .iter()
            .map(|fen| chave(fen))
            .collect::<Result<Vec<_>, _>>()?;

        assert!(!chaves.contains(&chave(base)?));
        Ok(())
    }
}
