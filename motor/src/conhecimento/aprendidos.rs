//! Os pesos aprendidos por autojogo, uma versão por ajuste aceito (v16 R6). Fichas da v17 em
//! diante em `docs/ENSINAMENTOS.md`.
//!
//! As características são as da v16 (`pesos.rs`); aqui ficam só os pesos de cada versão, copiados
//! de `dados/ajuste/`, com o sha256 do arquivo no manifesto da versão.

use crate::conhecimento::nota_numa_passada::{AJUSTES_DA_V24, caracteristicas_numa_passada};
use crate::conhecimento::pensar::Ajustes;
use crate::conhecimento::pesos::{AJUSTES_DA_V16, ESCALA, Pesos, nota_com};
use crate::regras::cor::Cor;
use crate::regras::posicao::Posicao;

/// Os pesos da v17, em dezesseis avos de centipeão: o ajuste das 48.724 posições de autojogo da
/// v16, copiado de `dados/ajuste/v17.txt` (v17 R1). Mais fraca que a v16: o ajuste encolheu o
/// material (ficha da v17).
pub const PESOS_DA_V17: Pesos = [
    1600,  // peão
    3815,  // cavalo
    2535,  // bispo
    5851,  // torre
    10206, // dama
    301,   // menor no centro de 16 casas
    319,   // menor nas 4 casas centrais
    -590,  // menor desenvolvida
    -559,  // cavalo atrás
    117,   // casa alcançada pelo bispo
    -50,   // peão próprio na cor do bispo
    810,   // bispo do par
    387,   // torre na coluna aberta
    1089,  // torre na coluna semiaberta
    69,    // torre na sétima
    -237,  // dama cedo
    -139,  // rei rocado
    582,   // peão na frente do rei rocado
    112,   // rei no centro
    480,   // rei no final
    -103,  // casa entre o rei e o centro no final
    -614,  // peão no centro
    -1173, // peão dobrado
    -113,  // peão isolado
    438,   // peão passado na 2ª
    752,   // peão passado na 3ª
    819,   // peão passado na 4ª
    1254,  // peão passado na 5ª
    2205,  // peão passado na 6ª
    2807,  // peão passado na 7ª
    81,    // peça sem defesa
    16,    // trocas
    -606,  // cavalo no ponto de apoio
    1647,  // ponto de apoio defendido
    -188,  // peão atrasado
    991,   // peça cravada
    10,    // dama cedo com uma menor em casa
    -30,   // ataque ao rei
    821,   // coluna aberta perto do rei
    113,   // casa alcançada pela torre
    566,   // bateria na coluna
    -50,   // bateria na diagonal
    359,   // duas torres na sétima
];

/// Os ajustes com que a v17 joga: a busca da v16, com os pesos aprendidos (v17 R2).
pub const AJUSTES_DA_V17: Ajustes = Ajustes {
    avaliacao: nota_da_v17,
    ..AJUSTES_DA_V16
};

/// A nota da v17: as características da v16 com os pesos da v17 (v17 R1).
#[must_use]
pub fn nota_da_v17(posicao: &Posicao, eu: Cor) -> i32 {
    nota_com(&PESOS_DA_V17, posicao, eu)
}

/// Os pesos da v18, em dezesseis avos de centipeão: o ajuste das mesmas posições com o material
/// fixo no valor do livro, copiado de `dados/ajuste/v18.txt` (v18 R1).
pub const PESOS_DA_V18: Pesos = [
    1600,  // peão
    4800,  // cavalo
    4800,  // bispo
    8000,  // torre
    14400, // dama
    87,    // menor no centro de 16 casas
    173,   // menor nas 4 casas centrais
    122,   // menor desenvolvida
    -232,  // cavalo atrás
    26,    // casa alcançada pelo bispo
    -80,   // peão próprio na cor do bispo
    284,   // bispo do par
    372,   // torre na coluna aberta
    218,   // torre na coluna semiaberta
    397,   // torre na sétima
    -156,  // dama cedo
    450,   // rei rocado
    145,   // peão na frente do rei rocado
    -227,  // rei no centro
    480,   // rei no final
    -61,   // casa entre o rei e o centro no final
    278,   // peão no centro
    -299,  // peão dobrado
    -215,  // peão isolado
    228,   // peão passado na 2ª
    316,   // peão passado na 3ª
    461,   // peão passado na 4ª
    716,   // peão passado na 5ª
    1069,  // peão passado na 6ª
    1568,  // peão passado na 7ª
    -129,  // peça sem defesa
    8,     // trocas
    240,   // cavalo no ponto de apoio
    313,   // ponto de apoio defendido
    -134,  // peão atrasado
    -147,  // peça cravada
    -193,  // dama cedo com uma menor em casa
    -18,   // ataque ao rei
    -209,  // coluna aberta perto do rei
    37,    // casa alcançada pela torre
    351,   // bateria na coluna
    62,    // bateria na diagonal
    -8,    // duas torres na sétima
];

/// Os ajustes com que a v18 joga: a busca da v16, com os pesos aprendidos (v18 R2).
pub const AJUSTES_DA_V18: Ajustes = Ajustes {
    avaliacao: nota_da_v18,
    ..AJUSTES_DA_V16
};

/// A nota da v18: as características da v16 com os pesos da v18 (v18 R1).
#[must_use]
pub fn nota_da_v18(posicao: &Posicao, eu: Cor) -> i32 {
    nota_com(&PESOS_DA_V18, posicao, eu)
}

/// Os pesos da v25, em dezesseis avos de centipeão: o ajuste das 2.055 partidas de autojogo da
/// v24 (com as da v16), material fixo no livro, copiado de `dados/ajuste/v25.txt` (v25 R1).
pub const PESOS_DA_V25: Pesos = [
    1600,  // peão
    4800,  // cavalo
    4800,  // bispo
    8000,  // torre
    14400, // dama
    199,   // menor no centro de 16 casas
    351,   // menor nas 4 casas centrais
    148,   // menor desenvolvida
    -38,   // cavalo atrás
    41,    // casa alcançada pelo bispo
    -38,   // peão próprio na cor do bispo
    396,   // bispo do par
    251,   // torre na coluna aberta
    333,   // torre na coluna semiaberta
    221,   // torre na sétima
    -327,  // dama cedo
    236,   // rei rocado
    77,    // peão na frente do rei rocado
    11,    // rei no centro
    480,   // rei no final
    -157,  // casa entre o rei e o centro no final
    166,   // peão no centro
    -452,  // peão dobrado
    -278,  // peão isolado
    42,    // peão passado na 2ª
    140,   // peão passado na 3ª
    620,   // peão passado na 4ª
    925,   // peão passado na 5ª
    1337,  // peão passado na 6ª
    1911,  // peão passado na 7ª
    -80,   // peça sem defesa
    9,     // trocas
    296,   // cavalo no ponto de apoio
    679,   // ponto de apoio defendido
    2,     // peão atrasado
    -88,   // peça cravada
    -372,  // dama cedo com uma menor em casa
    -23,   // ataque ao rei
    -297,  // coluna aberta perto do rei
    51,    // casa alcançada pela torre
    146,   // bateria na coluna
    -18,   // bateria na diagonal
    847,   // duas torres na sétima
];

/// Os ajustes com que a v25 joga: tudo da v24, com os pesos aprendidos (v25 R2).
pub const AJUSTES_DA_V25: Ajustes = Ajustes {
    avaliacao: nota_da_v25,
    ..AJUSTES_DA_V24
};

/// A nota da v25: as características da v24, contadas numa passada, com os pesos da v25 (v25 R1).
#[must_use]
pub fn nota_da_v25(posicao: &Posicao, eu: Cor) -> i32 {
    let soma: i32 = caracteristicas_numa_passada(posicao)
        .iter()
        .zip(&PESOS_DA_V25)
        .map(|(caracteristica, peso)| caracteristica * peso)
        .sum();
    [1, -1][eu.indice()] * soma / ESCALA
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::pensar::refletir;
    use crate::conhecimento::pesos::NOMES;

    type Erro = Box<dyn std::error::Error>;

    // v17 R1: os pesos são os de `dados/ajuste/v17.txt`; o peão continua valendo 100.
    #[test]
    fn os_pesos_da_v17_sao_os_do_ajuste() {
        let peso = |nome: &str| {
            NOMES
                .iter()
                .position(|outro| *outro == nome)
                .map(|indice| PESOS_DA_V17[indice])
        };

        assert_eq!(peso("peão"), Some(100 * ESCALA));
        assert_eq!(peso("cavalo"), Some(3815));
        assert_eq!(peso("dama"), Some(10206));
        assert_eq!(peso("duas torres na sétima"), Some(359));
    }

    // v17 R1: a mesma posição vista pelos dois lados dá notas opostas.
    #[test]
    fn a_nota_da_v17_e_simetrica() -> Result<(), Erro> {
        let posicao =
            Posicao::de_fen("r3r1k1/1pp2p2/1p2b2p/nNqp4/8/3P3P/2P2PP1/B1Q1RBK1 b - - 6 28")?;

        assert_eq!(
            nota_da_v17(&posicao, Cor::Brancas),
            -nota_da_v17(&posicao, Cor::Pretas)
        );
        Ok(())
    }

    // v17 R2: a busca da v17 usa os pesos novos, e a da v16 não.
    #[test]
    fn a_v17_pensa_com_os_pesos_novos() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("4k3/8/8/8/8/8/8/1N2K3 w - - 0 1")?;
        let rapido = |ajustes| Ajustes {
            rodadas: 1,
            nucleos: 1,
            ..ajustes
        };

        let da_v16 = refletir(&posicao, rapido(AJUSTES_DA_V16)).valor;
        let da_v17 = refletir(&posicao, rapido(AJUSTES_DA_V17)).valor;

        assert_ne!(da_v16, da_v17);
        Ok(())
    }

    // v18 R1: os pesos são os de `dados/ajuste/v18.txt`; o material é o do livro.
    #[test]
    fn os_pesos_da_v18_sao_os_do_ajuste() {
        let livro = &crate::conhecimento::pesos::PESOS_DOS_LIVROS;

        assert_eq!(PESOS_DA_V18[..5], livro[..5]);
        assert_eq!(PESOS_DA_V18[5], 87);
        assert_eq!(PESOS_DA_V18[11], 284);
    }

    // v18 R1: a mesma posição vista pelos dois lados dá notas opostas.
    #[test]
    fn a_nota_da_v18_e_simetrica() -> Result<(), Erro> {
        let posicao =
            Posicao::de_fen("r3r1k1/1pp2p2/1p2b2p/nNqp4/8/3P3P/2P2PP1/B1Q1RBK1 b - - 6 28")?;

        assert_eq!(
            nota_da_v18(&posicao, Cor::Brancas),
            -nota_da_v18(&posicao, Cor::Pretas)
        );
        Ok(())
    }

    // v18 R2: a busca da v18 usa os pesos novos, e a da v16 não.
    #[test]
    fn a_v18_pensa_com_os_pesos_novos() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("4k3/8/8/8/8/2N5/8/4K3 w - - 0 1")?;
        let rapido = |ajustes| Ajustes {
            rodadas: 1,
            nucleos: 1,
            ..ajustes
        };

        let da_v16 = refletir(&posicao, rapido(AJUSTES_DA_V16)).valor;
        let da_v18 = refletir(&posicao, rapido(AJUSTES_DA_V18)).valor;

        assert_ne!(da_v16, da_v18);
        Ok(())
    }

    // v25 R1: os pesos são os de `dados/ajuste/v25.txt`; o material é o do livro.
    #[test]
    fn os_pesos_da_v25_sao_os_do_ajuste() {
        let livro = &crate::conhecimento::pesos::PESOS_DOS_LIVROS;

        assert_eq!(PESOS_DA_V25[..5], livro[..5]);
        assert_eq!(PESOS_DA_V25[5], 199);
        assert_eq!(PESOS_DA_V25[33], 679);
        assert_eq!(PESOS_DA_V25[42], 847);
    }

    // v25 R1: a nota da v25 é a das características da v24 com os pesos novos, para os dois lados.
    #[test]
    fn a_nota_da_v25_e_a_das_caracteristicas_com_os_pesos_novos() -> Result<(), Erro> {
        let posicao =
            Posicao::de_fen("r3r1k1/1pp2p2/1p2b2p/nNqp4/8/3P3P/2P2PP1/B1Q1RBK1 b - - 6 28")?;

        let esperada = nota_com(&PESOS_DA_V25, &posicao, Cor::Brancas);

        assert_eq!(nota_da_v25(&posicao, Cor::Brancas), esperada);
        assert_eq!(nota_da_v25(&posicao, Cor::Pretas), -esperada);
        Ok(())
    }
}
