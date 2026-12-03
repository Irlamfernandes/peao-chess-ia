//! v21 · A nota em bloco: as mesmas características da v19, com as mais caras contadas de uma
//! vez para todas as peças, pelos mapas inteiros. Ficha da v21 em `docs/ENSINAMENTOS.md`.

use crate::conhecimento::busca_melhor::alcance;
use crate::conhecimento::nota_rapida::{
    CONTAGENS, Lado, caracteristicas_pela_tabela, nota_das_caracteristicas,
};
use crate::conhecimento::pensar::{AJUSTES_DA_V20, Ajustes};
use crate::conhecimento::pesos::{Caracteristicas, QUANTAS};
use crate::conhecimento::rei_seguro::{
    ATACANTES, FATOR_POR_ATACANTES, UNIDADES_DE_ATAQUE, zona_do_rei,
};
use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::mapas::{
    Mapa, ataques_em_linha, ataques_na_diagonal, casas, passos_do_rei, saltos_do_cavalo,
};
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// As casas da coluna a, as da coluna h e as da primeira fileira.
const COLUNA_A: Mapa = 0x0101_0101_0101_0101;
const COLUNA_H: Mapa = COLUNA_A << 7;
const FILEIRA_1: Mapa = 0xFF;

/// Onde ficam, na tabela da v16, as características que a v21 conta em bloco.
const DOBRADO: usize = 22;
const ISOLADO: usize = 23;
const PASSADO_NA_SEGUNDA_FILEIRA: usize = 24;
const SEM_DEFESA: usize = 30;
const ATRASADO: usize = 34;
const CRAVADAS: usize = 35;
const ATAQUE_AO_REI: usize = 37;

/// Os lances de cada cor andam para cima (brancas) ou para baixo (pretas) no mapa.
const AVANCAR: [fn(Mapa, u32) -> Mapa; 2] =
    [|mapa, casas| mapa << casas, |mapa, casas| mapa >> casas];

/// Quantas casas há no mapa.
const fn quantas(mapa: Mapa) -> i32 {
    mapa.count_ones().cast_signed()
}

/// Todas as casas à frente das do mapa, na mesma coluna, do ponto de vista da cor: a fileira
/// seguinte, depois as duas seguintes, depois as quatro (preenchimento em três passos).
fn a_frente_de(cor: Cor, mapa: Mapa) -> Mapa {
    let avancar = AVANCAR[cor.indice()];
    let uma = avancar(mapa, 8);
    let duas = uma | avancar(uma, 8);
    let quatro = duas | avancar(duas, 16);
    quatro | avancar(quatro, 32)
}

/// As colunas inteiras em que o mapa tem alguma casa.
fn colunas_de(mapa: Mapa) -> Mapa {
    a_frente_de(Cor::Brancas, mapa) | a_frente_de(Cor::Pretas, mapa) | mapa
}

/// As casas logo ao lado das do mapa, na mesma fileira.
const fn dos_lados(mapa: Mapa) -> Mapa {
    ((mapa << 1) & !COLUNA_A) | ((mapa >> 1) & !COLUNA_H)
}

/// A fileira inteira, contada do lado da cor: a primeira fileira dela é a 0.
fn fileira_da_cor(cor: Cor, fileira: u32) -> Mapa {
    [FILEIRA_1 << (8 * fileira), FILEIRA_1 << (8 * (7 - fileira))][cor.indice()]
}

/// As peças do tipo dado, do adversário do lado.
fn dele(lado: &Lado, tipo: TipoDePeca) -> Mapa {
    lado.tabuleiro.mapa(Peca::nova(tipo, lado.cor.oposta()))
}

/// Os peões com um peão próprio atrás, na mesma coluna.
fn dobrados(lado: &Lado) -> Mapa {
    lado.peoes & a_frente_de(lado.cor, lado.peoes)
}

/// Os peões sem peão próprio nas colunas vizinhas.
fn isolados(lado: &Lado) -> Mapa {
    lado.peoes & !dos_lados(colunas_de(lado.peoes))
}

/// Os peões sem peão inimigo à frente, na coluna deles e nas vizinhas.
fn passados(lado: &Lado) -> Mapa {
    let frente_dele = a_frente_de(lado.cor.oposta(), lado.peoes_dele);
    lado.peoes & !(frente_dele | dos_lados(frente_dele))
}

/// Os peões com vizinhos, todos já à frente, e sem peão inimigo à frente na coluna: as casas
/// apoiadas são as ao lado de cada peão próprio e as à frente delas.
fn atrasados(lado: &Lado) -> Mapa {
    let com_vizinhos = dos_lados(colunas_de(lado.peoes));
    let apoiados = dos_lados(lado.peoes | a_frente_de(lado.cor, lado.peoes));
    let fechados = a_frente_de(lado.cor.oposta(), lado.peoes_dele);
    lado.peoes & com_vizinhos & !apoiados & !fechados
}

/// As casas que as peças do lado atacam, todas juntas.
fn atacadas_pelo_lado(lado: &Lado) -> Mapa {
    let reis = lado.tabuleiro.mapa(Peca::nova(TipoDePeca::Rei, lado.cor));
    let juntar = |pecas: Mapa, ataques: &dyn Fn(Casa) -> Mapa| {
        casas(pecas).fold(0, |mapa, casa| mapa | ataques(casa))
    };
    dos_lados(AVANCAR[lado.cor.indice()](lado.peoes, 8))
        | juntar(lado.cavalos, &saltos_do_cavalo)
        | juntar(reis, &passos_do_rei)
        | juntar(lado.torres | lado.damas, &|casa| {
            ataques_em_linha(casa, lado.ocupadas)
        })
        | juntar(lado.bispos | lado.damas, &|casa| {
            ataques_na_diagonal(casa, lado.ocupadas)
        })
}

/// As peças (sem peões e sem o rei) que nenhuma peça própria defende.
fn sem_defesa(lado: &Lado) -> i32 {
    quantas((lado.cavalos | lado.bispos | lado.torres | lado.damas) & !atacadas_pelo_lado(lado))
}

/// Os cravadores de um jeito (em linha ou na diagonal): tirando as peças próprias que o rei
/// vê primeiro, as peças inimigas que aparecem atrás delas e andam desse jeito.
fn cravadores(lado: &Lado, rei: Casa, ataques: fn(Casa, Mapa) -> Mapa, tipo: TipoDePeca) -> i32 {
    let primeiras = ataques(rei, lado.ocupadas);
    let atras = ataques(rei, lado.ocupadas & !(primeiras & lado.minhas));
    quantas(atras & !primeiras & (dele(lado, tipo) | dele(lado, TipoDePeca::Dama)))
}

/// As peças cravadas contra o próprio rei: uma por cravador (v10 R3).
fn cravadas(lado: &Lado) -> i32 {
    lado.rei.map_or(0, |rei| {
        cravadores(lado, rei, ataques_em_linha, TipoDePeca::Torre)
            + cravadores(lado, rei, ataques_na_diagonal, TipoDePeca::Bispo)
    })
}

/// O ataque ao rei da v13, contado sem montar lista: as unidades das peças inimigas que
/// miram a zona, vezes o fator do número delas (v13 R1).
fn ataque_ao_rei(tabuleiro: &Tabuleiro, rei: Casa, cor: Cor) -> i32 {
    let zona = zona_do_rei(rei, cor);
    let ocupadas = tabuleiro.ocupadas();
    let dele = cor.oposta();
    let (unidades, atacantes) = ATACANTES
        .iter()
        .fold((0, 0), |(unidades, atacantes), &tipo| {
            let miram = casas(tabuleiro.mapa(Peca::nova(tipo, dele)))
                .filter(|&casa| alcance(tipo, casa, ocupadas, dele) & zona != 0)
                .count();
            (
                unidades
                    + UNIDADES_DE_ATAQUE[tipo.indice()] * i32::try_from(miram).unwrap_or_default(),
                atacantes + miram,
            )
        });
    unidades * FATOR_POR_ATACANTES[atacantes.min(FATOR_POR_ATACANTES.len() - 1)]
}

/// A tabela da v19 com as características caras trocadas pelas contas em bloco.
const CONTAGENS_EM_BLOCO: [fn(&Lado) -> i32; QUANTAS] = {
    let mut contagens = CONTAGENS;
    contagens[DOBRADO] = |lado| quantas(dobrados(lado));
    contagens[ISOLADO] = |lado| quantas(isolados(lado));
    contagens[PASSADO_NA_SEGUNDA_FILEIRA] =
        |lado| quantas(passados(lado) & fileira_da_cor(lado.cor, 1));
    contagens[PASSADO_NA_SEGUNDA_FILEIRA + 1] =
        |lado| quantas(passados(lado) & fileira_da_cor(lado.cor, 2));
    contagens[PASSADO_NA_SEGUNDA_FILEIRA + 2] =
        |lado| quantas(passados(lado) & fileira_da_cor(lado.cor, 3));
    contagens[PASSADO_NA_SEGUNDA_FILEIRA + 3] =
        |lado| quantas(passados(lado) & fileira_da_cor(lado.cor, 4));
    contagens[PASSADO_NA_SEGUNDA_FILEIRA + 4] =
        |lado| quantas(passados(lado) & fileira_da_cor(lado.cor, 5));
    contagens[PASSADO_NA_SEGUNDA_FILEIRA + 5] =
        |lado| quantas(passados(lado) & fileira_da_cor(lado.cor, 6));
    contagens[SEM_DEFESA] = sem_defesa;
    contagens[ATRASADO] = |lado| quantas(atrasados(lado));
    contagens[CRAVADAS] = cravadas;
    contagens[ATAQUE_AO_REI] = |lado| lado.com_a_dama_dele(ataque_ao_rei);
    contagens
};

/// As características da posição, iguais às da v19 (v21 R1).
#[must_use]
pub fn caracteristicas_em_bloco(posicao: &Posicao) -> Caracteristicas {
    caracteristicas_pela_tabela(posicao, &CONTAGENS_EM_BLOCO)
}

/// A nota da v21: a da v19, com as características em bloco (v21 R3).
#[must_use]
pub fn nota_da_v21(posicao: &Posicao, eu: Cor) -> i32 {
    nota_das_caracteristicas(&caracteristicas_em_bloco(posicao), eu)
}

/// Os ajustes com que a v21 joga: os da v20, com a nota em bloco (v21 R3).
pub const AJUSTES_DA_V21: Ajustes = Ajustes {
    avaliacao: nota_da_v21,
    ..AJUSTES_DA_V20
};

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::nota_rapida::{caracteristicas_rapidas, nota_da_v19};
    use crate::regras::cor::Cor;
    use crate::regras::posicao::{FEN_INICIAL, Posicao};

    type Erro = Box<dyn std::error::Error>;

    /// Posições com o que a nota em bloco precisa acertar: peões dobrados, isolados, passados e
    /// atrasados dos dois lados, cravadas em linha e na diagonal, o rei atacado e peças sem defesa.
    const POSICOES: [&str; 8] = [
        FEN_INICIAL,
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "4k3/1p3p2/1P1p4/P2P1P2/4P3/P7/7p/4K3 w - - 0 1",
        "4k3/pp6/2p5/2P5/1P6/8/P1P5/4K3 b - - 0 1",
        "1k1r4/8/8/3N4/8/1b6/2B5/3K4 w - - 0 1",
        "q3k3/1b6/8/3B4/8/5N2/6P1/1r4K1 w - - 0 1",
        "r1b1k2r/ppp2ppp/2n5/3q4/1b1P4/2N2N2/PP3PPP/R1BQKB1R w KQkq - 0 1",
        "6k1/5ppp/8/8/8/2n5/1q3PPP/R2R2K1 w - - 0 1",
    ];

    /// As posições escolhidas e as de partidas sorteadas a partir delas: 20 partidas de até 80
    /// meios-lances de cada uma, sempre com o mesmo sorteio.
    fn posicoes() -> Result<Vec<Posicao>, Erro> {
        let escolhidas: Vec<Posicao> = POSICOES
            .iter()
            .map(|fen| Posicao::de_fen(fen))
            .collect::<Result<_, _>>()?;
        let mut sorteio: u64 = 0xB10C;
        let mut sortear = move |quantos: usize| {
            sorteio = sorteio
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            usize::try_from(sorteio >> 33).unwrap_or_default() % quantos.max(1)
        };
        let partidas = escolhidas.iter().flat_map(|&inicio| {
            (0..20).flat_map(move |_| {
                std::iter::successors(Some(inicio), |posicao| {
                    let lances = posicao.lances_rapidos();
                    lances
                        .get(sortear(lances.len()))
                        .map(|&lance| posicao.com_lance(lance))
                })
                .take(80)
                .collect::<Vec<_>>()
            })
        });
        Ok(escolhidas.iter().copied().chain(partidas).collect())
    }

    // v21 R1: as mesmas características da v19, em cada posição.
    #[test]
    fn as_caracteristicas_sao_as_da_v19() -> Result<(), Erro> {
        let posicoes = posicoes()?;

        let diferente = posicoes
            .iter()
            .find(|posicao| caracteristicas_em_bloco(posicao) != caracteristicas_rapidas(posicao))
            .map(Posicao::para_fen);

        assert!(posicoes.len() > 10_000);
        assert_eq!(diferente, None);
        Ok(())
    }

    // v21 R3: a nota dá o mesmo valor que a da v19, para as duas cores.
    #[test]
    fn a_nota_e_a_da_v19() -> Result<(), Erro> {
        let posicoes = posicoes()?;

        let diferente = posicoes
            .iter()
            .flat_map(|posicao| [Cor::Brancas, Cor::Pretas].map(|cor| (posicao, cor)))
            .find(|&(posicao, cor)| nota_da_v21(posicao, cor) != nota_da_v19(posicao, cor))
            .map(|(posicao, cor)| (posicao.para_fen(), cor));

        assert_eq!(diferente, None);
        Ok(())
    }
}
