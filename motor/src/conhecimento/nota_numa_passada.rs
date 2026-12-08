//! v24 · A nota numa passada: as mesmas características da v21, contadas numa passada só por
//! lado, com o ataque de cada peça calculado uma vez. Ficha da v24 em `docs/ENSINAMENTOS.md`.

use crate::conhecimento::baterias::{quantas_baterias_na_coluna, torres_juntas_na_setima};
use crate::conhecimento::nota_em_bloco::{cravadas, fileira_da_cor};
use crate::conhecimento::nota_rapida::{
    CASAS_PARES, CENTRO, CENTRO_MAIOR, COLUNAS_DO_CENTRO, DUAS_PRIMEIRAS, Lado,
    MATERIAL_INICIAL_DOS_DOIS, SETIMA, no_final, nota_das_caracteristicas, quantas,
};
use crate::conhecimento::pensar::{AJUSTES_DA_V23, Ajustes};
use crate::conhecimento::pesos::{Caracteristicas, QUANTAS};
use crate::conhecimento::rei_seguro::{
    FATOR_POR_ATACANTES, UNIDADES_DE_ATAQUE, quantas_colunas_abertas, zona_do_rei,
};
use crate::regras::cor::Cor;
use crate::regras::mapas::{
    Mapa, ataques_em_linha, ataques_na_diagonal, bit, casas, passos_do_rei, saltos_do_cavalo,
};
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// As casas da coluna a e as da coluna h.
const COLUNA_A: Mapa = 0x0101_0101_0101_0101;
const COLUNA_H: Mapa = COLUNA_A << 7;

/// O que as peças de um lado atacam, somado numa passada: cada ataque é calculado uma vez.
#[derive(Debug, Clone, Copy, Default)]
struct Ataques {
    /// Todas as casas atacadas, para as peças sem defesa.
    todas: Mapa,
    /// As casas que os bispos alcançam, vazias ou com peça inimiga.
    casas_dos_bispos: i32,
    /// As casas que as torres alcançam, vazias ou com peça inimiga.
    casas_das_torres: i32,
    /// Os bispos que a dama vê pela diagonal.
    baterias_na_diagonal: i32,
    /// As unidades de ataque das peças que miram a zona do rei dele (v13 R1).
    unidades: i32,
    /// Quantas peças miram a zona do rei dele.
    atacantes: usize,
}

impl Ataques {
    /// Soma o ataque de uma peça: as casas e, se mirar a zona do rei dele, as unidades.
    fn com(self, ataque: Mapa, tipo: TipoDePeca, zona: Mapa) -> Self {
        let mira = ataque & zona != 0;
        Self {
            todas: self.todas | ataque,
            unidades: self.unidades + UNIDADES_DE_ATAQUE[tipo.indice()] * i32::from(mira),
            atacantes: self.atacantes + usize::from(mira),
            ..self
        }
    }

    /// O ataque ao rei dele pelas unidades e pelo número de atacantes (v13 R1).
    fn ao_rei(&self) -> i32 {
        self.unidades * FATOR_POR_ATACANTES[self.atacantes.min(FATOR_POR_ATACANTES.len() - 1)]
    }
}

/// A metade do tabuleiro do adversário, vista por cada cor: da quinta fileira em diante.
const METADE_DELE: [Mapa; 2] = [0xFFFF_FFFF_0000_0000, 0x0000_0000_FFFF_FFFF];

/// O mapa andando `casas` bits para a frente da cor: para cima (brancas) ou para baixo
/// (pretas). Os dois deslocamentos são calculados e a cor escolhe um, sem desvio.
fn avancar(cor: Cor, mapa: Mapa, casas: u32) -> Mapa {
    [mapa << casas, mapa >> casas][cor.indice()]
}

/// Todas as casas à frente das do mapa, na mesma coluna, do ponto de vista da cor
/// (preenchimento em três passos, como na v21).
pub(crate) fn a_frente_de(cor: Cor, mapa: Mapa) -> Mapa {
    let uma = avancar(cor, mapa, 8);
    let duas = uma | avancar(cor, uma, 8);
    let quatro = duas | avancar(cor, duas, 16);
    quatro | avancar(cor, quatro, 32)
}

/// As colunas inteiras em que o mapa tem alguma casa.
fn colunas_de(mapa: Mapa) -> Mapa {
    a_frente_de(Cor::Brancas, mapa) | a_frente_de(Cor::Pretas, mapa) | mapa
}

/// As casas logo ao lado das do mapa, na mesma fileira.
const fn dos_lados(mapa: Mapa) -> Mapa {
    ((mapa << 1) & !COLUNA_A) | ((mapa >> 1) & !COLUNA_H)
}

/// As casas que os peões do lado atacam: as diagonais da frente.
fn dos_peoes(lado: &Lado) -> Mapa {
    dos_lados(avancar(lado.cor, lado.peoes, 8))
}

/// O que os peões dos dois lados deixam ver, calculado uma vez.
pub(crate) struct Peoes {
    /// As colunas com peão meu e as com peão dele.
    minhas: Mapa,
    dele: Mapa,
    /// As casas à frente dos peões dele, do ponto de vista dele.
    frente_dele: Mapa,
}

impl Peoes {
    pub(crate) fn de(lado: &Lado) -> Self {
        Self {
            minhas: colunas_de(lado.peoes),
            dele: colunas_de(lado.peoes_dele),
            frente_dele: a_frente_de(lado.cor.oposta(), lado.peoes_dele),
        }
    }
}

/// Os peões com um peão próprio atrás, na mesma coluna.
fn dobrados(lado: &Lado) -> Mapa {
    lado.peoes & a_frente_de(lado.cor, lado.peoes)
}

/// Os peões sem peão próprio nas colunas vizinhas.
fn isolados(lado: &Lado, peoes: &Peoes) -> Mapa {
    lado.peoes & !dos_lados(peoes.minhas)
}

/// Os peões sem peão inimigo à frente, na coluna deles e nas vizinhas.
pub(crate) fn passados(lado: &Lado, peoes: &Peoes) -> Mapa {
    lado.peoes & !(peoes.frente_dele | dos_lados(peoes.frente_dele))
}

/// Os peões com vizinhos, todos já à frente, e sem peão inimigo à frente na coluna.
fn atrasados(lado: &Lado, peoes: &Peoes) -> Mapa {
    let apoiados = dos_lados(lado.peoes | a_frente_de(lado.cor, lado.peoes));
    lado.peoes & dos_lados(peoes.minhas) & !apoiados & !peoes.frente_dele
}

/// Os cavalos na metade dele que nenhum peão dele pode expulsar: o ponto de apoio (v10 R1).
fn cavalos_no_apoio(lado: &Lado, peoes: &Peoes) -> Mapa {
    lado.cavalos & METADE_DELE[lado.cor.indice()] & !dos_lados(peoes.frente_dele)
}

/// Os peões próprios na cor de cada bispo, somados bispo a bispo.
fn peoes_na_cor_dos_bispos(lado: &Lado) -> i32 {
    let nas_pares = quantas(lado.peoes & CASAS_PARES);
    let nas_impares = quantas(lado.peoes & !CASAS_PARES);
    quantas(lado.bispos & CASAS_PARES) * nas_pares
        + quantas(lado.bispos & !CASAS_PARES) * nas_impares
}

/// Os ataques de todas as peças do lado, numa passada, mirando a zona do rei dele.
fn ataques(lado: &Lado, zona_dele: Mapa) -> Ataques {
    let ocupadas = lado.ocupadas;
    let livres = !lado.minhas;
    let inicio = Ataques {
        todas: dos_peoes(lado) | lado.rei.map_or(0, passos_do_rei),
        ..Ataques::default()
    };
    let cavalos = casas(lado.cavalos).fold(inicio, |soma, cavalo| {
        soma.com(saltos_do_cavalo(cavalo), TipoDePeca::Cavalo, zona_dele)
    });
    let bispos = casas(lado.bispos).fold(cavalos, |soma, bispo| {
        let diagonais = ataques_na_diagonal(bispo, ocupadas);
        Ataques {
            casas_dos_bispos: soma.casas_dos_bispos + quantas(diagonais & livres),
            ..soma.com(diagonais, TipoDePeca::Bispo, zona_dele)
        }
    });
    let torres = casas(lado.torres).fold(bispos, |soma, torre| {
        let linhas = ataques_em_linha(torre, ocupadas);
        Ataques {
            casas_das_torres: soma.casas_das_torres + quantas(linhas & livres),
            ..soma.com(linhas, TipoDePeca::Torre, zona_dele)
        }
    });
    casas(lado.damas).fold(torres, |soma, dama| {
        let diagonais = ataques_na_diagonal(dama, ocupadas);
        let tudo = diagonais | ataques_em_linha(dama, ocupadas);
        Ataques {
            baterias_na_diagonal: soma.baterias_na_diagonal + quantas(diagonais & lado.bispos),
            ..soma.com(tudo, TipoDePeca::Dama, zona_dele)
        }
    })
}

/// Os pontos de material da cor, como na v6: peão 1, menores 3, torre 5 e dama 9.
fn pontos(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    let de = |tipo| quantas(tabuleiro.mapa(Peca::nova(tipo, cor)));
    de(TipoDePeca::Peao)
        + 3 * (de(TipoDePeca::Cavalo) + de(TipoDePeca::Bispo))
        + 5 * de(TipoDePeca::Torre)
        + 9 * de(TipoDePeca::Dama)
}

/// As 43 características de um lado, com os ataques dele e os do adversário já somados.
fn do_lado(lado: &Lado, meus: &Ataques, dele: &Ataques, (eu, ele): (i32, i32)) -> Caracteristicas {
    let cor = lado.cor.indice();
    let menores = lado.cavalos | lado.bispos;
    let pecas = menores | lado.torres | lado.damas;
    let peoes = Peoes::de(lado);
    let passados = passados(lado, &peoes);
    let no_apoio = cavalos_no_apoio(lado, &peoes);
    let dama_dele = lado
        .tabuleiro
        .mapa(Peca::nova(TipoDePeca::Dama, lado.cor.oposta()));
    let com_a_dama_dele = i32::from(dama_dele != 0);
    [
        quantas(lado.peoes),
        quantas(lado.cavalos),
        quantas(lado.bispos),
        quantas(lado.torres),
        quantas(lado.damas),
        quantas(menores & CENTRO_MAIOR & !CENTRO),
        quantas(menores & CENTRO),
        lado.menores_desenvolvidas(),
        quantas(lado.cavalos & DUAS_PRIMEIRAS[cor]),
        meus.casas_dos_bispos,
        peoes_na_cor_dos_bispos(lado),
        lado.bispos_do_par(),
        quantas(lado.torres & !peoes.minhas & !peoes.dele),
        quantas(lado.torres & !peoes.minhas & peoes.dele),
        quantas(lado.torres & SETIMA[cor]),
        lado.damas_cedo(),
        lado.do_rei(|lado, rei| i32::from(lado.rocado(rei)), true),
        lado.do_rei(Lado::escudo, true),
        lado.do_rei(|_, rei| i32::from(bit(rei) & COLUNAS_DO_CENTRO != 0), true),
        lado.do_rei(|_, _| 1, false),
        lado.do_rei(|_, rei| Lado::distancia_ao_centro(rei), false),
        quantas(lado.peoes & CENTRO),
        quantas(dobrados(lado)),
        quantas(isolados(lado, &peoes)),
        quantas(passados & fileira_da_cor(lado.cor, 1)),
        quantas(passados & fileira_da_cor(lado.cor, 2)),
        quantas(passados & fileira_da_cor(lado.cor, 3)),
        quantas(passados & fileira_da_cor(lado.cor, 4)),
        quantas(passados & fileira_da_cor(lado.cor, 5)),
        quantas(passados & fileira_da_cor(lado.cor, 6)),
        quantas(pecas & !meus.todas),
        (eu - ele).signum() * (MATERIAL_INICIAL_DOS_DOIS - (eu + ele)).max(0),
        quantas(no_apoio),
        quantas(no_apoio & dos_peoes(lado)),
        quantas(atrasados(lado, &peoes)),
        cravadas(lado),
        lado.dama_cedo_com_uma(),
        com_a_dama_dele * dele.ao_rei(),
        lado.com_a_dama_dele(quantas_colunas_abertas),
        meus.casas_das_torres,
        quantas_baterias_na_coluna(lado.tabuleiro, lado.cor),
        meus.baterias_na_diagonal,
        torres_juntas_na_setima(lado.tabuleiro, lado.cor),
    ]
}

/// A zona do rei do lado, ou nenhuma casa sem rei.
fn zona(lado: &Lado) -> Mapa {
    lado.rei.map_or(0, |rei| zona_do_rei(rei, lado.cor))
}

/// A nota da v24: a da v21, com as características numa passada (v24 R3).
#[must_use]
pub fn nota_da_v24(posicao: &Posicao, eu: Cor) -> i32 {
    nota_das_caracteristicas(&caracteristicas_numa_passada(posicao), eu)
}

/// Os ajustes com que a v24 joga: os da v23, com a nota numa passada (v24 R3).
pub const AJUSTES_DA_V24: Ajustes = Ajustes {
    avaliacao: nota_da_v24,
    ..AJUSTES_DA_V23
};

/// As características da posição, iguais às da v21 (v24 R1).
#[must_use]
pub fn caracteristicas_numa_passada(posicao: &Posicao) -> Caracteristicas {
    let tabuleiro = &posicao.tabuleiro;
    let final_ = no_final(tabuleiro);
    let brancas = Lado::de(tabuleiro, Cor::Brancas, final_);
    let pretas = Lado::de(tabuleiro, Cor::Pretas, final_);
    let das_brancas = ataques(&brancas, zona(&pretas));
    let das_pretas = ataques(&pretas, zona(&brancas));
    let pontos = [
        pontos(tabuleiro, Cor::Brancas),
        pontos(tabuleiro, Cor::Pretas),
    ];
    let b = do_lado(&brancas, &das_brancas, &das_pretas, (pontos[0], pontos[1]));
    let p = do_lado(&pretas, &das_pretas, &das_brancas, (pontos[1], pontos[0]));
    std::array::from_fn::<i32, QUANTAS, _>(|indice| b[indice] - p[indice])
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::nota_em_bloco::{caracteristicas_em_bloco, nota_da_v21};
    use crate::regras::posicao::FEN_INICIAL;

    type Erro = Box<dyn std::error::Error>;

    /// Posições com o que a nota precisa acertar: peões dobrados, isolados, passados em cada
    /// fileira e atrasados, cravadas em linha e na diagonal, o rei atacado, peças sem defesa,
    /// torres na coluna aberta e na sétima, baterias, finais sem damas e com poucas peças.
    const POSICOES: [&str; 12] = [
        FEN_INICIAL,
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "4k3/1p3p2/1P1p4/P2P1P2/4P3/P7/7p/4K3 w - - 0 1",
        "4k3/pp6/2p5/2P5/1P6/8/P1P5/4K3 b - - 0 1",
        "1k1r4/8/8/3N4/8/1b6/2B5/3K4 w - - 0 1",
        "q3k3/1b6/8/3B4/8/5N2/6P1/1r4K1 w - - 0 1",
        "r1b1k2r/ppp2ppp/2n5/3q4/1b1P4/2N2N2/PP3PPP/R1BQKB1R w KQkq - 0 1",
        "6k1/5ppp/8/8/8/2n5/1q3PPP/R2R2K1 w - - 0 1",
        "6k1/RR3ppp/8/8/3Q4/8/1B3PPP/6K1 b - - 0 1",
        "2r1r1k1/2q2ppp/8/8/8/6Q1/1B3PPP/2RR2K1 w - - 0 1",
        "8/1P4k1/8/3N4/8/8/5p2/K7 w - - 0 1",
        "r2qk2r/1P3ppp/2n5/1B1Np3/8/5N2/5PPP/R2QK2R w KQkq - 0 1",
    ];

    /// As posições escolhidas e as de partidas sorteadas a partir delas: 20 partidas de até 80
    /// meios-lances de cada uma, sempre com o mesmo sorteio.
    fn posicoes() -> Result<Vec<Posicao>, Erro> {
        let escolhidas: Vec<Posicao> = POSICOES
            .iter()
            .map(|fen| Posicao::de_fen(fen))
            .collect::<Result<_, _>>()?;
        let mut sorteio: u64 = 0x05A5_5ADA;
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

    // v24 R1: as mesmas características da v21, em cada posição.
    #[test]
    fn as_caracteristicas_sao_as_da_v21() -> Result<(), Erro> {
        let posicoes = posicoes()?;

        let diferente = posicoes
            .iter()
            .find(|posicao| {
                caracteristicas_numa_passada(posicao) != caracteristicas_em_bloco(posicao)
            })
            .map(Posicao::para_fen);

        assert!(posicoes.len() > 15_000);
        assert_eq!(diferente, None);
        Ok(())
    }

    // v24 R3: a nota dá o mesmo valor que a da v21, para as duas cores.
    #[test]
    fn a_nota_e_a_da_v21() -> Result<(), Erro> {
        let posicoes = posicoes()?;

        let diferente = posicoes
            .iter()
            .flat_map(|posicao| [Cor::Brancas, Cor::Pretas].map(|cor| (posicao, cor)))
            .find(|&(posicao, cor)| nota_da_v24(posicao, cor) != nota_da_v21(posicao, cor));

        assert_eq!(diferente, None);
        Ok(())
    }
}
