//! A chave da posição: um número que identifica peças, vez, roques e en passant (v8 R1).
//!
//! Cada peça em cada casa tem um número pseudoaleatório fixo, e a chave é o "ou exclusivo" de
//! todos eles. Duas posições iguais dão a mesma chave, seja qual for o caminho até elas.

use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::mapas::Mapa;
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::roque::LadoDoRoque;
use std::iter;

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

/// Quantas peças diferentes há (seis tipos de cada cor) e quantas casas, como índices.
const PECAS: usize = 12;
const CASAS_DO_TABULEIRO: usize = 64;

/// O número de cada peça em cada casa, calculado uma vez só, na compilação (v22 R1). A peça de
/// índice `cor × 6 + tipo` na casa `c` tem o número de índice `peça × 64 + c`, o mesmo de
/// [`numero_da_peca`].
const NUMEROS_DAS_PECAS: [[u64; CASAS_DO_TABULEIRO]; PECAS] = {
    let mut numeros = [[0; CASAS_DO_TABULEIRO]; PECAS];
    let mut indice = 0;
    while indice < PECAS * CASAS_DO_TABULEIRO {
        numeros[indice / CASAS_DO_TABULEIRO][indice % CASAS_DO_TABULEIRO] = numero(indice as u64);
        indice += 1;
    }
    numeros
};

/// As doze peças na ordem de [`NUMEROS_DAS_PECAS`]: as brancas, depois as pretas.
const PECAS_EM_ORDEM: [Peca; PECAS] = {
    let mut pecas = [Peca::nova(TipoDePeca::Rei, Cor::Brancas); PECAS];
    let mut indice = 0;
    while indice < PECAS {
        let cor = [Cor::Brancas, Cor::Pretas][indice / 6];
        pecas[indice] = Peca::nova(TipoDePeca::TODOS[indice % 6], cor);
        indice += 1;
    }
    pecas
};

/// Os números da vez, dos quatro roques e do en passant em cada casa, prontos (v22 R1).
const NUMERO_DA_VEZ: u64 = numero(INDICE_DA_VEZ);
const NUMEROS_DOS_ROQUES: [u64; 4] = [
    numero(INDICE_DOS_ROQUES),
    numero(INDICE_DOS_ROQUES + 1),
    numero(INDICE_DOS_ROQUES + 2),
    numero(INDICE_DOS_ROQUES + 3),
];
const NUMEROS_DO_EN_PASSANT: [u64; CASAS_DO_TABULEIRO] = {
    let mut numeros = [0; CASAS_DO_TABULEIRO];
    let mut casa = 0;
    while casa < CASAS_DO_TABULEIRO {
        numeros[casa] = numero(INDICE_DO_EN_PASSANT + casa as u64);
        casa += 1;
    }
    numeros
};

/// Os índices (de 0 a 63) das casas do mapa, do menor ao maior.
fn indices(mapa: Mapa) -> impl Iterator<Item = usize> {
    iter::successors(Some(mapa).filter(|&mapa| mapa != 0), |&restante| {
        Some(restante & (restante - 1)).filter(|&mapa| mapa != 0)
    })
    .map(|restante| restante.trailing_zeros() as usize)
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

    /// A mesma chave de [`Posicao::chave`], lendo as peças pelos mapas de cada tipo e os números
    /// das tabelas prontas, sem recalcular nenhum (v22 R1).
    #[must_use]
    pub fn chave_rapida(&self) -> u64 {
        let vez = NUMERO_DA_VEZ * self.vez.indice() as u64;
        let en_passant = self
            .en_passant
            .map_or(0, |casa| NUMEROS_DO_EN_PASSANT[casa.indice()]);
        let roques = ROQUES
            .iter()
            .zip(NUMEROS_DOS_ROQUES)
            .filter(|((cor, lado), _)| self.roques.tem(*cor, *lado))
            .fold(vez ^ en_passant, |chave, (_, numero)| chave ^ numero);
        PECAS_EM_ORDEM
            .iter()
            .zip(&NUMEROS_DAS_PECAS)
            .fold(roques, |chave, (&peca, numeros)| {
                indices(self.tabuleiro.mapa(peca)).fold(chave, |chave, casa| chave ^ numeros[casa])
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

    // v22 R1: a chave rápida é a mesma chave, em milhares de posições de partidas sorteadas
    // (com roques, en passant e promoções pelo caminho).
    #[test]
    fn a_chave_rapida_e_a_mesma() -> Result<(), Erro> {
        let inicios = [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        ]
        .iter()
        .map(|fen| Posicao::de_fen(fen))
        .collect::<Result<Vec<_>, _>>()?;
        let mut sorteio: u64 = 0xC4A7E;
        let mut sortear = move |quantos: usize| {
            sorteio = sorteio
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            usize::try_from(sorteio >> 33).unwrap_or_default() % quantos.max(1)
        };
        let posicoes: Vec<Posicao> = inicios
            .iter()
            .flat_map(|&inicio| {
                (0..30).flat_map(move |_| {
                    std::iter::successors(Some(inicio), |posicao| {
                        let lances = posicao.lances_rapidos();
                        lances
                            .get(sortear(lances.len()))
                            .map(|&lance| posicao.com_lance(lance))
                    })
                    .take(80)
                    .collect::<Vec<_>>()
                })
            })
            .collect();

        let diferente = posicoes
            .iter()
            .find(|posicao| posicao.chave_rapida() != posicao.chave())
            .map(Posicao::para_fen);

        assert!(posicoes.len() > 5_000);
        assert_eq!(diferente, None);
        Ok(())
    }
}
