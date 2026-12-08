//! A rede pequena (v26): cada peça numa casa liga uma entrada; os escondidos somam as entradas
//! ligadas; a saída soma os escondidos. Os números vêm do treino com o autojogo (ficha da v26).

use std::fmt;
use std::iter;
use std::sync::LazyLock;

use crate::conhecimento::aprendidos::{AJUSTES_DA_V25, nota_da_v25};
use crate::conhecimento::pensar::Ajustes;
use crate::regras::cor::Cor;
use crate::regras::mapas::casas;
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// Uma entrada por peça (6 tipos de cada cor) em cada casa (v26 R1).
pub const ENTRADAS: usize = 12 * CASAS;

/// Quantos escondidos a rede tem (v26 R2).
pub const ESCONDIDOS: usize = 32;

/// A saída vale em peões; a nota é em centipeões.
pub const CENTIPEOES_POR_UNIDADE: f32 = 100.0;

const CASAS: usize = 64;

/// Quantos números a rede guarda (v26 R3): os das entradas, os vieses, os da saída e o viés dela.
pub const NUMEROS: usize = ENTRADAS * ESCONDIDOS + 2 * ESCONDIDOS + 1;

/// Cada número é um `f32` em quatro bytes, do menos para o mais significativo.
const BYTES_POR_NUMERO: usize = 4;

/// O tamanho do arquivo de uma rede (v26 R3).
pub const BYTES_DA_REDE: usize = NUMEROS * BYTES_POR_NUMERO;

/// O `xor` que vira a fileira da casa (a fileira 1 vira a 8): o espelho do tabuleiro.
const VIRA_A_FILEIRA: usize = 56;

/// As 12 peças na ordem das entradas: as seis brancas, depois as seis pretas.
const PECAS: [Peca; 12] = {
    let mut pecas = [Peca::nova(TipoDePeca::Rei, Cor::Brancas); 12];
    let mut indice = 0;
    while indice < 12 {
        let cor = [Cor::Brancas, Cor::Pretas][indice / 6];
        pecas[indice] = Peca::nova(TipoDePeca::TODOS[indice % 6], cor);
        indice += 1;
    }
    pecas
};

/// A rede: os pesos de cada entrada para cada escondido, os vieses, e os pesos da saída.
#[derive(Debug, Clone, PartialEq)]
pub struct Rede {
    /// Uma linha por entrada: o que ela soma em cada escondido.
    pub entradas: Vec<[f32; ESCONDIDOS]>,
    /// O viés de cada escondido.
    pub vies: [f32; ESCONDIDOS],
    /// O peso de cada escondido na saída.
    pub saida: [f32; ESCONDIDOS],
    /// O viés da saída.
    pub vies_da_saida: f32,
}

impl Default for Rede {
    /// A rede zerada: dá zero em qualquer posição.
    fn default() -> Self {
        Self {
            entradas: vec![[0.0; ESCONDIDOS]; ENTRADAS],
            vies: [0.0; ESCONDIDOS],
            saida: [0.0; ESCONDIDOS],
            vies_da_saida: 0.0,
        }
    }
}

/// O arquivo não tem o tamanho de uma rede (v26 R3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErroDaRede {
    /// Quantos bytes o arquivo tem.
    pub bytes: usize,
}

impl fmt::Display for ErroDaRede {
    fn fmt(&self, saida: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            saida,
            "o arquivo da rede tem {} bytes, e uma rede tem {BYTES_DA_REDE}",
            self.bytes
        )
    }
}

impl std::error::Error for ErroDaRede {}

/// As entradas que as peças do tabuleiro ligam: peça · 64 + casa (v26 R1).
pub fn entradas_ligadas(tabuleiro: &Tabuleiro) -> impl Iterator<Item = usize> + '_ {
    PECAS.iter().enumerate().flat_map(move |(indice, &peca)| {
        casas(tabuleiro.mapa(peca)).map(move |casa| indice * CASAS + casa.indice())
    })
}

/// A entrada da mesma peça da outra cor, na casa do outro lado do tabuleiro (v26 R1).
#[must_use]
pub const fn espelhada(entrada: usize) -> usize {
    let peca = entrada / CASAS;
    let casa = entrada % CASAS;
    (peca + 6) % 12 * CASAS + (casa ^ VIRA_A_FILEIRA)
}

impl Rede {
    /// Cada escondido antes de zerar os negativos: o viés mais as entradas ligadas (v26 R2).
    #[must_use]
    pub fn somas(&self, ligadas: impl IntoIterator<Item = usize>) -> [f32; ESCONDIDOS] {
        ligadas.into_iter().fold(self.vies, |mut somas, entrada| {
            somas
                .iter_mut()
                .zip(&self.entradas[entrada])
                .for_each(|(soma, peso)| *soma += peso);
            somas
        })
    }

    /// A saída, em centipeões para as brancas (v26 R2).
    #[must_use]
    pub fn avaliar(&self, ligadas: impl IntoIterator<Item = usize>) -> f32 {
        let somas = self.somas(ligadas);
        let saida: f32 = somas
            .iter()
            .zip(&self.saida)
            .map(|(soma, peso)| soma.max(0.0) * peso)
            .sum();
        (saida + self.vies_da_saida) * CENTIPEOES_POR_UNIDADE
    }

    /// Os números da rede, na ordem do arquivo: as linhas das entradas, os vieses, os pesos da
    /// saída e o viés dela.
    #[must_use]
    pub fn numeros(&self) -> Vec<f32> {
        self.entradas
            .iter()
            .flatten()
            .chain(&self.vies)
            .chain(&self.saida)
            .chain(iter::once(&self.vies_da_saida))
            .copied()
            .collect()
    }

    /// A rede em bytes, para o arquivo (v26 R3).
    #[must_use]
    pub fn em_bytes(&self) -> Vec<u8> {
        self.numeros()
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect()
    }

    /// A rede lida de um arquivo (v26 R3).
    ///
    /// # Errors
    /// [`ErroDaRede`] quando o arquivo não tem o tamanho de uma rede.
    pub fn de_bytes(bytes: &[u8]) -> Result<Self, ErroDaRede> {
        (bytes.len() == BYTES_DA_REDE)
            .then_some(())
            .ok_or(ErroDaRede { bytes: bytes.len() })?;
        let numeros: Vec<f32> = bytes
            .as_chunks::<BYTES_POR_NUMERO>()
            .0
            .iter()
            .map(|&pedaco| f32::from_le_bytes(pedaco))
            .collect();
        Self::de_numeros(&numeros)
    }

    /// A rede a partir dos números, na ordem de [`Rede::numeros`].
    ///
    /// # Errors
    /// [`ErroDaRede`] quando não são os números de uma rede.
    pub fn de_numeros(numeros: &[f32]) -> Result<Self, ErroDaRede> {
        (numeros.len() == NUMEROS).then_some(()).ok_or(ErroDaRede {
            bytes: numeros.len() * BYTES_POR_NUMERO,
        })?;
        let (das_entradas, resto) = numeros.split_at(ENTRADAS * ESCONDIDOS);
        let linha = |pedaco: &[f32]| std::array::from_fn(|indice| pedaco[indice]);
        Ok(Self {
            entradas: das_entradas.as_chunks::<ESCONDIDOS>().0.to_vec(),
            vies: linha(&resto[..ESCONDIDOS]),
            saida: linha(&resto[ESCONDIDOS..2 * ESCONDIDOS]),
            vies_da_saida: resto[2 * ESCONDIDOS],
        })
    }
}

/// A rede da v26, treinada com as posições de autojogo do notebook (v26 R6). Um arquivo
/// estragado vira a rede zerada, e a v26 joga como a v25; o teste da v26 confere o arquivo.
pub static REDE_DA_V26: LazyLock<Rede> =
    LazyLock::new(|| Rede::de_bytes(include_bytes!("redes/v26.rede")).unwrap_or_default());

/// A nota da v26: a da v25 mais a correção da rede, para quem tem a vez (v26 R6).
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a correção é de centenas de centipeões, longe dos limites de um i32"
)]
pub fn nota_da_v26(posicao: &Posicao, eu: Cor) -> i32 {
    let correcao = REDE_DA_V26
        .avaliar(entradas_ligadas(&posicao.tabuleiro))
        .round() as i32;
    nota_da_v25(posicao, eu) + [1, -1][eu.indice()] * correcao
}

/// Os ajustes com que a v26 joga: tudo da v25, com a nota corrigida pela rede (v26 R6).
pub const AJUSTES_DA_V26: Ajustes = Ajustes {
    avaliacao: nota_da_v26,
    ..AJUSTES_DA_V25
};

/// Até quanto a rede da v27 pode corrigir a nota da v25, em centipeões, para cada lado (v27 R1):
/// meio peão. Nos duelos, a rede errava quando discordava muito da v25 e acertava quando
/// discordava pouco.
pub const FREIO_DA_V27: i32 = 50;

/// O freio da v28, escolhido pelos duelos contra a v27 (v28 R1): 30 centipeões.
pub const FREIO_DA_V28: i32 = 30;

/// A rede da v27, treinada com 3,7 milhões de posições de autojogo do notebook e da nuvem
/// (v27 R2). Um arquivo estragado vira a rede zerada; o teste da v27 confere o arquivo.
pub static REDE_DA_V27: LazyLock<Rede> =
    LazyLock::new(|| Rede::de_bytes(include_bytes!("redes/v27.rede")).unwrap_or_default());

/// A nota da v25 mais a correção da rede, cortada em ±`freio` centipeões, para quem tem a vez
/// (v27 R1 e v28 R1).
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a correção é de centenas de centipeões, longe dos limites de um i32"
)]
pub fn nota_com_freio(rede: &Rede, freio: i32, posicao: &Posicao, eu: Cor) -> i32 {
    let correcao = rede.avaliar(entradas_ligadas(&posicao.tabuleiro)).round() as i32;
    nota_da_v25(posicao, eu) + [1, -1][eu.indice()] * correcao.clamp(-freio, freio)
}

/// A nota da v27: a da v25 mais a correção da rede da v27, com freio (v27 R1).
#[must_use]
pub fn nota_da_v27(posicao: &Posicao, eu: Cor) -> i32 {
    nota_com_freio(&REDE_DA_V27, FREIO_DA_V27, posicao, eu)
}

/// A nota da v28: a da v25 mais a correção da rede da v27, com o freio mais curto (v28 R1).
#[must_use]
pub fn nota_da_v28(posicao: &Posicao, eu: Cor) -> i32 {
    nota_com_freio(&REDE_DA_V27, FREIO_DA_V28, posicao, eu)
}

/// Os ajustes com que a v28 joga: tudo da v27, com o freio mais curto (v28 R2).
pub const AJUSTES_DA_V28: Ajustes = Ajustes {
    avaliacao: nota_da_v28,
    ..AJUSTES_DA_V27
};

/// Os ajustes com que a v29 joga: tudo da v28, guardando a sequência esperada enquanto pensa
/// (v29 R4).
pub const AJUSTES_DA_V29: Ajustes = Ajustes {
    sequencia_guardada: true,
    ..AJUSTES_DA_V28
};

/// Os ajustes com que a v27 joga: tudo da v25, com a nota da rede com freio (v27 R3).
pub const AJUSTES_DA_V27: Ajustes = Ajustes {
    avaliacao: nota_da_v27,
    ..AJUSTES_DA_V25
};

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::aprendidos::nota_da_v25;

    type Erro = Box<dyn std::error::Error>;

    fn ligadas_de(fen: &str) -> Result<Vec<usize>, Erro> {
        Ok(entradas_ligadas(&Posicao::de_fen(fen)?.tabuleiro).collect())
    }

    // v26 R1: na posição inicial, 32 peças ligam 32 entradas diferentes; o rei branco em e1 liga
    // a entrada 4 (peça 0, casa 4) e o peão preto em h7, a entrada 11 · 64 + 55.
    #[test]
    fn cada_peca_liga_uma_entrada() -> Result<(), Erro> {
        let mut ligadas = ligadas_de("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")?;
        ligadas.sort_unstable();
        ligadas.dedup();

        assert_eq!(ligadas.len(), 32);
        assert!(ligadas.contains(&4));
        assert!(ligadas.contains(&(11 * 64 + 55)));
        assert!(ligadas.iter().all(|&entrada| entrada < ENTRADAS));
        Ok(())
    }

    // v26 R1: a posição com as cores trocadas e o tabuleiro virado liga as entradas espelhadas.
    #[test]
    fn o_espelho_liga_as_entradas_espelhadas() -> Result<(), Erro> {
        let mut espelhadas: Vec<usize> = ligadas_de("4k3/8/8/8/8/2N5/1P6/4K3 w - - 0 1")?
            .into_iter()
            .map(espelhada)
            .collect();
        let mut do_espelho = ligadas_de("4k3/1p6/2n5/8/8/8/8/4K3 b - - 0 1")?;
        espelhadas.sort_unstable();
        do_espelho.sort_unstable();

        assert_eq!(espelhadas, do_espelho);
        Ok(())
    }

    /// Uma rede pequena de teste: a entrada 4 soma 1 no escondido 0 e −2 no escondido 1.
    fn rede_de_teste() -> Rede {
        let mut rede = Rede::default();
        rede.entradas[4][0] = 1.0;
        rede.entradas[4][1] = -2.0;
        rede.entradas[7][0] = 0.5;
        rede.vies[0] = 0.25;
        rede.saida[0] = 2.0;
        rede.saida[1] = 3.0;
        rede.vies_da_saida = 0.5;
        rede
    }

    // v26 R2: escondido 0 = 0,25 + 1 + 0,5 = 1,75; escondido 1 = −2, zerado; saída = 0,5 +
    // 2 · 1,75 = 4 (vezes 100, em centipeões).
    #[test]
    fn a_rede_soma_as_entradas_ligadas() {
        let rede = rede_de_teste();

        assert_eq!(rede.somas([4, 7]), {
            let mut somas = [0.0; ESCONDIDOS];
            somas[0] = 1.75;
            somas[1] = -2.0;
            somas
        });
        assert!((rede.avaliar([4, 7]) - 400.0).abs() < 1e-3);
    }

    // v26 R2: com a saída zerada, a rede dá zero, quaisquer que sejam as entradas.
    #[test]
    fn a_rede_zerada_da_zero() {
        let mut rede = rede_de_teste();
        rede.saida = [0.0; ESCONDIDOS];
        rede.vies_da_saida = 0.0;

        assert!(rede.avaliar([4, 7, 100]).abs() < f32::EPSILON);
    }

    // v26 R3: a rede vai para bytes e volta igual.
    #[test]
    fn a_rede_vai_e_volta_do_arquivo() -> Result<(), ErroDaRede> {
        let rede = rede_de_teste();

        let bytes = rede.em_bytes();

        assert_eq!(bytes.len(), BYTES_DA_REDE);
        assert_eq!(Rede::de_bytes(&bytes)?, rede);
        Ok(())
    }

    // v26 R3: um arquivo do tamanho errado não vira rede.
    #[test]
    fn o_arquivo_do_tamanho_errado_da_erro() {
        let erro = Rede::de_bytes(&[0; 10]).err().map(|erro| erro.to_string());

        assert_eq!(
            erro,
            Some(format!(
                "o arquivo da rede tem 10 bytes, e uma rede tem {BYTES_DA_REDE}"
            ))
        );
    }

    // v26 R6: a rede da v26 é a do arquivo `redes/v26.rede`, e aprendeu alguma coisa.
    #[test]
    fn a_rede_da_v26_e_a_do_arquivo() -> Result<(), ErroDaRede> {
        let do_arquivo = Rede::de_bytes(include_bytes!("redes/v26.rede"))?;

        assert_eq!(*REDE_DA_V26, do_arquivo);
        assert!(do_arquivo.saida.iter().any(|&peso| peso != 0.0));
        Ok(())
    }

    // v26 R6: a nota da v26 é a da v25 mais a correção da rede, para quem tem a vez.
    #[test]
    fn a_nota_da_v26_e_a_da_v25_mais_a_rede() -> Result<(), Erro> {
        let posicao =
            Posicao::de_fen("r3r1k1/1pp2p2/1p2b2p/nNqp4/8/3P3P/2P2PP1/B1Q1RBK1 b - - 6 28")?;
        let correcao = REDE_DA_V26
            .avaliar(entradas_ligadas(&posicao.tabuleiro))
            .round();
        let da_v25 = nota_da_v25(&posicao, Cor::Brancas);

        let das_brancas = nota_da_v26(&posicao, Cor::Brancas);

        assert!((f64::from(das_brancas) - f64::from(da_v25) - f64::from(correcao)).abs() < 1.0);
        assert_eq!(nota_da_v26(&posicao, Cor::Pretas), -das_brancas);
        Ok(())
    }

    // v27 R1 e v28 R1: uma rede que pede 3 peões (viés da saída 3,0) para as brancas corrige só o
    // freio (50 na v27, 30 na v28); uma que pede 20 centipeões corrige os 20.
    #[test]
    fn a_correcao_fica_no_limite() -> Result<(), Erro> {
        let posicao =
            Posicao::de_fen("r3r1k1/1pp2p2/1p2b2p/nNqp4/8/3P3P/2P2PP1/B1Q1RBK1 b - - 6 28")?;
        let pede = |vies_da_saida| Rede {
            vies_da_saida,
            ..Rede::default()
        };
        let da_v25 = nota_da_v25(&posicao, Cor::Brancas);
        let com = |rede: &Rede, freio, eu| nota_com_freio(rede, freio, &posicao, eu);

        assert_eq!(com(&pede(3.0), FREIO_DA_V27, Cor::Brancas), da_v25 + 50);
        assert_eq!(com(&pede(-3.0), FREIO_DA_V27, Cor::Brancas), da_v25 - 50);
        assert_eq!(com(&pede(3.0), FREIO_DA_V28, Cor::Brancas), da_v25 + 30);
        assert_eq!(com(&pede(0.2), FREIO_DA_V28, Cor::Brancas), da_v25 + 20);
        assert_eq!(com(&pede(3.0), FREIO_DA_V28, Cor::Pretas), -da_v25 - 30);
        Ok(())
    }

    // v27 R2: a rede da v27 é a do arquivo, treinada (não zerada), e diferente da v26.
    #[test]
    fn a_rede_da_v27_e_a_do_arquivo() -> Result<(), ErroDaRede> {
        let do_arquivo = Rede::de_bytes(include_bytes!("redes/v27.rede"))?;

        assert_eq!(*REDE_DA_V27, do_arquivo);
        assert!(do_arquivo.saida.iter().any(|&peso| peso != 0.0));
        assert_ne!(*REDE_DA_V27, *REDE_DA_V26);
        Ok(())
    }

    // v27 R1: a nota da v27 é a da v25 mais a correção da rede da v27, cortada em ±50.
    #[test]
    fn a_nota_da_v27_e_a_da_v25_mais_a_rede_com_freio() -> Result<(), Erro> {
        let posicao =
            Posicao::de_fen("r3r1k1/1pp2p2/1p2b2p/nNqp4/8/3P3P/2P2PP1/B1Q1RBK1 b - - 6 28")?;

        let das_brancas = nota_da_v27(&posicao, Cor::Brancas);

        assert_eq!(
            das_brancas,
            nota_com_freio(&REDE_DA_V27, FREIO_DA_V27, &posicao, Cor::Brancas)
        );
        assert!((das_brancas - nota_da_v25(&posicao, Cor::Brancas)).abs() <= 50);
        assert_eq!(nota_da_v27(&posicao, Cor::Pretas), -das_brancas);
        Ok(())
    }

    // v28 R1: a nota da v28 é a da v25 mais a correção da mesma rede da v27, cortada em ±30.
    #[test]
    fn a_nota_da_v28_e_a_rede_da_v27_com_freio_de_30() -> Result<(), Erro> {
        let posicao =
            Posicao::de_fen("r3r1k1/1pp2p2/1p2b2p/nNqp4/8/3P3P/2P2PP1/B1Q1RBK1 b - - 6 28")?;

        let das_brancas = nota_da_v28(&posicao, Cor::Brancas);

        assert_eq!(
            das_brancas,
            nota_com_freio(&REDE_DA_V27, FREIO_DA_V28, &posicao, Cor::Brancas)
        );
        assert!((das_brancas - nota_da_v25(&posicao, Cor::Brancas)).abs() <= 30);
        assert_eq!(nota_da_v28(&posicao, Cor::Pretas), -das_brancas);
        assert_eq!([FREIO_DA_V27, FREIO_DA_V28], [50, 30]);
        Ok(())
    }
}
