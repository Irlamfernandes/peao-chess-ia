//! v16 · Os pesos que a experiência ajusta: a nota da v15, reescrita como características ×
//! pesos. Ficha da v16 em `docs/ENSINAMENTOS.md`.
//!
//! Cada característica vem de um ensinamento já registrado (v1 a v15), e o peso inicial dela é o
//! do livro (ou o nosso, quando o livro não dá número). As versões antigas ficam como estão: a
//! história não se reescreve; da v16 em diante, a nota é esta soma, e o autojogo ajusta os pesos.

use std::iter;

use crate::conhecimento::baterias::{
    AJUSTES_DA_V15, casas_das_torres, quantas_baterias_na_coluna, quantas_baterias_na_diagonal,
    torres_juntas_na_setima,
};
use crate::conhecimento::material::{pontos, valor};
use crate::conhecimento::pensar::Ajustes;
use crate::conhecimento::rei_seguro::{ataque_ao_rei, quantas_colunas_abertas};
use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::movimento::{casa_atacada, destinos};
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// Os pesos estão em dezesseis avos de centipeão: assim uma característica pode valer "1" ou "½"
/// e a soma continua exata.
pub const ESCALA: i32 = 16;

/// Quantas características a nota tem.
pub const QUANTAS: usize = 43;

/// As características de uma posição: as das brancas menos as das pretas.
pub type Caracteristicas = [i32; QUANTAS];

/// Um peso para cada característica, em [`ESCALA`] avos de centipeão.
pub type Pesos = [i32; QUANTAS];

/// Como contar uma característica para uma cor.
type Contagem = fn(&Vista) -> i32;

/// Cada característica: o nome, o peso do livro em centipeões (vezes [`ESCALA`]) e como contar.
/// A ordem é a das fichas, da v1 à v15 (padrão tabela de despacho).
const TABELA: [(&str, i32, Contagem); QUANTAS] = [
    // v1 e v7 R1: o material.
    ("peão", 100 * ESCALA, |vista| {
        vista.quantos(TipoDePeca::Peao)
    }),
    ("cavalo", 300 * ESCALA, |vista| {
        vista.quantos(TipoDePeca::Cavalo)
    }),
    ("bispo", 300 * ESCALA, |vista| {
        vista.quantos(TipoDePeca::Bispo)
    }),
    ("torre", 500 * ESCALA, |vista| {
        vista.quantos(TipoDePeca::Torre)
    }),
    ("dama", 900 * ESCALA, |vista| {
        vista.quantos(TipoDePeca::Dama)
    }),
    // v7 R2 e R3: as peças menores.
    ("menor no centro de 16 casas", 8 * ESCALA, |vista| {
        vista.menores_na_centralidade(1)
    }),
    ("menor nas 4 casas centrais", 15 * ESCALA, |vista| {
        vista.menores_na_centralidade(2)
    }),
    ("menor desenvolvida", 10 * ESCALA, |vista| {
        vista.menores_desenvolvidas()
    }),
    ("cavalo atrás", -10 * ESCALA, |vista| vista.cavalos_atras()),
    // v7 R6: o bispo.
    ("casa alcançada pelo bispo", 2 * ESCALA, |vista| {
        vista.casas_dos_bispos()
    }),
    ("peão próprio na cor do bispo", -4 * ESCALA, |vista| {
        vista.peoes_na_cor_dos_bispos()
    }),
    ("bispo do par", 15 * ESCALA, |vista| vista.bispos_do_par()),
    // v7 R5: a torre.
    ("torre na coluna aberta", 20 * ESCALA, |vista| {
        vista.torres_na_coluna([false, false])
    }),
    ("torre na coluna semiaberta", 10 * ESCALA, |vista| {
        vista.torres_na_coluna([false, true])
    }),
    ("torre na sétima", 20 * ESCALA, |vista| {
        vista.torres_na_setima()
    }),
    // v7 R3: a dama.
    ("dama cedo", -20 * ESCALA, |vista| vista.damas_cedo()),
    // v7 R4 e R9: o rei.
    ("rei rocado", 30 * ESCALA, |vista| vista.rei_rocado()),
    ("peão na frente do rei rocado", 10 * ESCALA, |vista| {
        vista.escudo_do_rei()
    }),
    ("rei no centro", -20 * ESCALA, |vista| vista.rei_no_centro()),
    ("rei no final", 30 * ESCALA, |vista| vista.rei_no_final()),
    (
        "casa entre o rei e o centro no final",
        -6 * ESCALA,
        |vista| vista.distancia_do_rei_no_final(),
    ),
    // v7 R2 e R7: os peões.
    ("peão no centro", 20 * ESCALA, |vista| {
        vista.peoes_no_centro()
    }),
    ("peão dobrado", -15 * ESCALA, |vista| {
        vista.peoes_dobrados()
    }),
    ("peão isolado", -15 * ESCALA, |vista| {
        vista.peoes_isolados()
    }),
    ("peão passado na 2ª", 10 * ESCALA, |vista| {
        vista.passados_na_fileira(1)
    }),
    ("peão passado na 3ª", 15 * ESCALA, |vista| {
        vista.passados_na_fileira(2)
    }),
    ("peão passado na 4ª", 25 * ESCALA, |vista| {
        vista.passados_na_fileira(3)
    }),
    ("peão passado na 5ª", 40 * ESCALA, |vista| {
        vista.passados_na_fileira(4)
    }),
    ("peão passado na 6ª", 60 * ESCALA, |vista| {
        vista.passados_na_fileira(5)
    }),
    ("peão passado na 7ª", 90 * ESCALA, |vista| {
        vista.passados_na_fileira(6)
    }),
    // v7 R8: as peças sem defesa.
    ("peça sem defesa", -10 * ESCALA, |vista| {
        vista.pecas_sem_defesa()
    }),
    // v6 e v7 R10: as trocas; conta para os dois lados, por isso vale ½.
    ("trocas", ESCALA / 2, |vista| vista.trocas()),
    // v10: o resto dos livros.
    ("cavalo no ponto de apoio", 20 * ESCALA, |vista| {
        vista.cavalos_no_apoio(false)
    }),
    ("ponto de apoio defendido", 10 * ESCALA, |vista| {
        vista.cavalos_no_apoio(true)
    }),
    ("peão atrasado", -12 * ESCALA, |vista| {
        vista.peoes_atrasados()
    }),
    ("peça cravada", -15 * ESCALA, |vista| vista.cravadas()),
    ("dama cedo com uma menor em casa", -20 * ESCALA, |vista| {
        vista.dama_cedo_com_uma()
    }),
    // v13: o rei sem proteção (o ataque não é linear: entra inteiro, com peso 1).
    ("ataque ao rei", -ESCALA, |vista| vista.ataque_ao_rei()),
    ("coluna aberta perto do rei", -15 * ESCALA, |vista| {
        vista.colunas_abertas_do_rei()
    }),
    // v15: as torres ativas e as baterias.
    ("casa alcançada pela torre", 2 * ESCALA, |vista| {
        casas_das_torres(vista.tabuleiro, vista.cor)
    }),
    ("bateria na coluna", 15 * ESCALA, |vista| {
        quantas_baterias_na_coluna(vista.tabuleiro, vista.cor)
    }),
    ("bateria na diagonal", 10 * ESCALA, |vista| {
        quantas_baterias_na_diagonal(vista.tabuleiro, vista.cor)
    }),
    ("duas torres na sétima", 20 * ESCALA, |vista| {
        torres_juntas_na_setima(vista.tabuleiro, vista.cor)
    }),
];

/// O nome de cada característica, na ordem.
pub const NOMES: [&str; QUANTAS] = {
    let mut nomes = [""; QUANTAS];
    let mut indice = 0;
    while indice < QUANTAS {
        nomes[indice] = TABELA[indice].0;
        indice += 1;
    }
    nomes
};

/// Os pesos dos livros: com eles, a nota é a da v15 (v16 R2).
pub const PESOS_DOS_LIVROS: Pesos = {
    let mut pesos = [0; QUANTAS];
    let mut indice = 0;
    while indice < QUANTAS {
        pesos[indice] = TABELA[indice].1;
        indice += 1;
    }
    pesos
};

/// Os ajustes com que a v16 joga: a busca da v15, com a nota das características (v16 R3).
pub const AJUSTES_DA_V16: Ajustes = Ajustes {
    avaliacao: nota_da_v16,
    ..AJUSTES_DA_V15
};

/// As características da posição: as das brancas menos as das pretas (v16 R1).
#[must_use]
pub fn caracteristicas(posicao: &Posicao) -> Caracteristicas {
    let comum = Comum::de(posicao);
    let brancas = Vista::de(&comum, Cor::Brancas);
    let pretas = Vista::de(&comum, Cor::Pretas);
    TABELA.map(|(_, _, contar)| contar(&brancas) - contar(&pretas))
}

/// A nota para `eu`: a soma de cada característica vezes o seu peso (v16 R1).
#[must_use]
pub fn nota_com(pesos: &Pesos, posicao: &Posicao, eu: Cor) -> i32 {
    let soma: i32 = caracteristicas(posicao)
        .iter()
        .zip(pesos)
        .map(|(caracteristica, peso)| caracteristica * peso)
        .sum();
    [1, -1][eu.indice()] * soma / ESCALA
}

/// A nota da v16: a das características com os pesos dos livros (v16 R2).
#[must_use]
pub fn nota_da_v16(posicao: &Posicao, eu: Cor) -> i32 {
    nota_com(&PESOS_DOS_LIVROS, posicao, eu)
}

/// O que vale para os dois lados: as peças, os peões de cada cor e se é final.
struct Comum<'a> {
    posicao: &'a Posicao,
    pecas: Vec<(Casa, Peca)>,
    peoes: [Vec<Casa>; 2],
    no_final: bool,
    inicial: Tabuleiro,
}

impl<'a> Comum<'a> {
    fn de(posicao: &'a Posicao) -> Self {
        let pecas: Vec<_> = posicao.tabuleiro.pecas().collect();
        let peoes_da = |cor| {
            pecas
                .iter()
                .filter(|&&(_, peca)| peca == Peca::nova(TipoDePeca::Peao, cor))
                .map(|&(casa, _)| casa)
                .collect()
        };
        Self {
            posicao,
            peoes: [peoes_da(Cor::Brancas), peoes_da(Cor::Pretas)],
            no_final: no_final(&pecas),
            inicial: Tabuleiro::inicial(),
            pecas,
        }
    }
}

/// Sem damas, ou no máximo uma torre e uma peça menor de cada lado além dos peões (v7 R9).
fn no_final(pecas: &[(Casa, Peca)]) -> bool {
    /// O material das peças (sem peões) que ainda deixa a partida no final.
    const PECAS_DO_FINAL: u32 = 8;
    let sem_damas = !pecas.iter().any(|(_, peca)| peca.tipo == TipoDePeca::Dama);
    let pecas_sem_peoes = |cor| -> u32 {
        pecas
            .iter()
            .filter(|(_, peca)| [peca.cor == cor, peca.tipo != TipoDePeca::Peao] == [true; 2])
            .map(|(_, peca)| valor(peca.tipo))
            .sum()
    };
    let poucas = [Cor::Brancas, Cor::Pretas]
        .iter()
        .all(|&cor| pecas_sem_peoes(cor) <= PECAS_DO_FINAL);
    sem_damas | poucas
}

/// A posição vista por uma cor.
struct Vista<'a> {
    comum: &'a Comum<'a>,
    tabuleiro: &'a Tabuleiro,
    cor: Cor,
    minhas: Vec<(Casa, Peca)>,
}

/// Quantos, como característica.
fn contados(quantos: usize) -> i32 {
    i32::try_from(quantos).unwrap_or_default()
}

/// Cavalo ou bispo.
fn e_menor(peca: Peca) -> bool {
    matches!(peca.tipo, TipoDePeca::Cavalo | TipoDePeca::Bispo)
}

/// Nas 4 casas centrais (d4, e4, d5, e5)?
fn no_centro(casa: Casa) -> bool {
    (3..=4).contains(&casa.coluna()) & (3..=4).contains(&casa.fileira())
}

/// Quão perto do centro: 0 fora, 1 no centro de 16 casas (c3 a f6), 2 nas 4 centrais.
fn centralidade(casa: Casa) -> usize {
    let no_maior = (2..=5).contains(&casa.coluna()) & (2..=5).contains(&casa.fileira());
    usize::from(no_maior) + usize::from(no_centro(casa))
}

/// As casas de roque do rei, pelas colunas: b, c, g e h.
const COLUNAS_DO_ROQUE: [bool; 8] = [false, true, true, false, false, false, true, true];

/// As oito direções a partir do rei, e quem crava em cada uma (v10 R3).
const LINHAS_DO_REI: [((i8, i8), [TipoDePeca; 2]); 8] = [
    ((0, 1), [TipoDePeca::Torre, TipoDePeca::Dama]),
    ((0, -1), [TipoDePeca::Torre, TipoDePeca::Dama]),
    ((1, 0), [TipoDePeca::Torre, TipoDePeca::Dama]),
    ((-1, 0), [TipoDePeca::Torre, TipoDePeca::Dama]),
    ((1, 1), [TipoDePeca::Bispo, TipoDePeca::Dama]),
    ((1, -1), [TipoDePeca::Bispo, TipoDePeca::Dama]),
    ((-1, 1), [TipoDePeca::Bispo, TipoDePeca::Dama]),
    ((-1, -1), [TipoDePeca::Bispo, TipoDePeca::Dama]),
];

impl<'a> Vista<'a> {
    fn de(comum: &'a Comum<'a>, cor: Cor) -> Self {
        Self {
            comum,
            tabuleiro: &comum.posicao.tabuleiro,
            cor,
            minhas: comum
                .pecas
                .iter()
                .copied()
                .filter(|(_, peca)| peca.cor == cor)
                .collect(),
        }
    }

    /// A fileira contada do lado desta cor: a primeira fileira dela é a 0.
    fn fileira(&self, casa: Casa) -> u8 {
        [casa.fileira(), 7 - casa.fileira()][self.cor.indice()]
    }

    /// As casas das minhas peças de um tipo.
    fn casas_de(&self, tipo: TipoDePeca) -> impl Iterator<Item = Casa> + '_ {
        self.minhas
            .iter()
            .filter(move |(_, peca)| peca.tipo == tipo)
            .map(|&(casa, _)| casa)
    }

    /// Os peões de uma cor.
    fn peoes(&self, cor: Cor) -> &[Casa] {
        &self.comum.peoes[cor.indice()]
    }

    /// A peça está fora da casa onde começou?
    fn desenvolvida(&self, casa: Casa, peca: Peca) -> bool {
        self.comum.inicial.peca_em(casa) != Some(peca)
    }

    fn quantos(&self, tipo: TipoDePeca) -> i32 {
        contados(self.casas_de(tipo).count())
    }

    fn menores(&self) -> impl Iterator<Item = (Casa, Peca)> + '_ {
        self.minhas
            .iter()
            .copied()
            .filter(|&(_, peca)| e_menor(peca))
    }

    fn menores_na_centralidade(&self, nivel: usize) -> i32 {
        contados(
            self.menores()
                .filter(|&(casa, _)| centralidade(casa) == nivel)
                .count(),
        )
    }

    fn menores_desenvolvidas(&self) -> i32 {
        contados(
            self.menores()
                .filter(|&(casa, peca)| self.desenvolvida(casa, peca))
                .count(),
        )
    }

    fn menores_em_casa(&self) -> usize {
        self.menores()
            .filter(|&(casa, peca)| !self.desenvolvida(casa, peca))
            .count()
    }

    fn cavalos_atras(&self) -> i32 {
        contados(
            self.casas_de(TipoDePeca::Cavalo)
                .filter(|&casa| self.fileira(casa) <= 1)
                .count(),
        )
    }

    fn casas_dos_bispos(&self) -> i32 {
        let bispo = Peca::nova(TipoDePeca::Bispo, self.cor);
        self.casas_de(TipoDePeca::Bispo)
            .map(|casa| contados(destinos(self.comum.posicao, casa, bispo).len()))
            .sum()
    }

    fn peoes_na_cor_dos_bispos(&self) -> i32 {
        let cor_da_casa = |casa: Casa| (casa.coluna() + casa.fileira()) % 2;
        self.casas_de(TipoDePeca::Bispo)
            .map(|bispo| {
                contados(
                    self.peoes(self.cor)
                        .iter()
                        .filter(|&&peao| cor_da_casa(peao) == cor_da_casa(bispo))
                        .count(),
                )
            })
            .sum()
    }

    fn bispos_do_par(&self) -> i32 {
        let bispos = self.quantos(TipoDePeca::Bispo);
        bispos * i32::from(bispos >= 2)
    }

    /// As torres pela coluna: `[tem peão meu, tem peão dele]`.
    fn torres_na_coluna(&self, peoes_na_coluna: [bool; 2]) -> i32 {
        let na_coluna = |cor, casa: Casa| {
            self.peoes(cor)
                .iter()
                .any(|peao| peao.coluna() == casa.coluna())
        };
        contados(
            self.casas_de(TipoDePeca::Torre)
                .filter(|&torre| {
                    [
                        na_coluna(self.cor, torre),
                        na_coluna(self.cor.oposta(), torre),
                    ] == peoes_na_coluna
                })
                .count(),
        )
    }

    fn torres_na_setima(&self) -> i32 {
        contados(
            self.casas_de(TipoDePeca::Torre)
                .filter(|&torre| self.fileira(torre) == 6)
                .count(),
        )
    }

    fn damas_cedo(&self) -> i32 {
        let dama = Peca::nova(TipoDePeca::Dama, self.cor);
        let esperando = i32::from(self.menores_em_casa() >= 2);
        esperando
            * contados(
                self.casas_de(TipoDePeca::Dama)
                    .filter(|&casa| self.desenvolvida(casa, dama))
                    .count(),
            )
    }

    /// Antes do final, o rei: rocado? (v7 R4)
    fn rocado(&self, rei: Casa) -> bool {
        (self.fileira(rei) == 0) & COLUNAS_DO_ROQUE[usize::from(rei.coluna())]
    }

    /// Quanto vale o termo do rei, pelo rei e se é antes do final.
    fn do_rei(&self, termo: fn(&Self, Casa) -> i32, antes_do_final: bool) -> i32 {
        let na_fase = antes_do_final != self.comum.no_final;
        i32::from(na_fase)
            * self
                .casas_de(TipoDePeca::Rei)
                .map(|rei| termo(self, rei))
                .sum::<i32>()
    }

    fn rei_rocado(&self) -> i32 {
        self.do_rei(|vista, rei| i32::from(vista.rocado(rei)), true)
    }

    fn escudo_do_rei(&self) -> i32 {
        self.do_rei(
            |vista, rei| {
                let na_frente = vista
                    .peoes(vista.cor)
                    .iter()
                    .filter(|peao| peao.coluna().abs_diff(rei.coluna()) <= 1)
                    .filter(|&&peao| {
                        (1..=2).contains(&vista.fileira(peao).wrapping_sub(vista.fileira(rei)))
                    })
                    .count();
                contados(na_frente) * i32::from(vista.rocado(rei))
            },
            true,
        )
    }

    fn rei_no_centro(&self) -> i32 {
        self.do_rei(|_, rei| i32::from((3..=4).contains(&rei.coluna())), true)
    }

    fn rei_no_final(&self) -> i32 {
        self.do_rei(|_, _| 1, false)
    }

    fn distancia_do_rei_no_final(&self) -> i32 {
        self.do_rei(
            |_, rei| {
                let distancia =
                    |posicao: u8| 3_u8.saturating_sub(posicao).max(posicao.saturating_sub(4));
                i32::from(distancia(rei.coluna()).max(distancia(rei.fileira())))
            },
            false,
        )
    }

    fn meus_peoes_que(&self, criterio: impl Fn(&Self, Casa) -> bool) -> i32 {
        contados(
            self.peoes(self.cor)
                .iter()
                .filter(|&&peao| criterio(self, peao))
                .count(),
        )
    }

    fn peoes_no_centro(&self) -> i32 {
        self.meus_peoes_que(|_, peao| no_centro(peao))
    }

    fn peoes_dobrados(&self) -> i32 {
        self.meus_peoes_que(|vista, peao| {
            vista.peoes(vista.cor).iter().any(|&outro| {
                (outro.coluna() == peao.coluna()) & (vista.fileira(outro) < vista.fileira(peao))
            })
        })
    }

    fn peoes_isolados(&self) -> i32 {
        self.meus_peoes_que(|vista, peao| {
            !vista
                .peoes(vista.cor)
                .iter()
                .any(|outro| outro.coluna().abs_diff(peao.coluna()) == 1)
        })
    }

    fn passado(&self, peao: Casa) -> bool {
        !self.peoes(self.cor.oposta()).iter().any(|&dele| {
            (dele.coluna().abs_diff(peao.coluna()) <= 1) & (self.fileira(dele) > self.fileira(peao))
        })
    }

    fn passados_na_fileira(&self, fileira: u8) -> i32 {
        self.meus_peoes_que(|vista, peao| (vista.fileira(peao) == fileira) & vista.passado(peao))
    }

    fn pecas_sem_defesa(&self) -> i32 {
        contados(
            self.minhas
                .iter()
                .filter(|(_, peca)| !matches!(peca.tipo, TipoDePeca::Rei | TipoDePeca::Peao))
                .filter(|&&(casa, _)| !casa_atacada(self.tabuleiro, casa, self.cor))
                .count(),
        )
    }

    /// À frente em material, cada ponto a menos no tabuleiro vale 1; atrás, o contrário (v6).
    fn trocas(&self) -> i32 {
        /// O material dos dois lados na posição inicial: 39 pontos cada.
        const MATERIAL_INICIAL_DOS_DOIS: i32 = 78;
        let pontos_de = |cor| i32::try_from(pontos(self.tabuleiro, cor)).unwrap_or_default();
        let (meus, dele) = (pontos_de(self.cor), pontos_de(self.cor.oposta()));
        (meus - dele).signum() * (MATERIAL_INICIAL_DOS_DOIS - (meus + dele)).max(0)
    }

    /// Os peões meus nas colunas vizinhas à da casa.
    fn vizinhos(peoes: &[Casa], casa: Casa) -> impl Iterator<Item = Casa> + '_ {
        peoes
            .iter()
            .copied()
            .filter(move |peao| peao.coluna().abs_diff(casa.coluna()) == 1)
    }

    /// Os cavalos no ponto de apoio; com `defendido`, só os apoiados por um peão (v10 R1).
    fn cavalos_no_apoio(&self, defendido: bool) -> i32 {
        /// A partir de que fileira, contada do próprio lado, a casa está na metade dele.
        const METADE_DO_ADVERSARIO: u8 = 4;
        contados(
            self.casas_de(TipoDePeca::Cavalo)
                .filter(|&casa| {
                    let fileira = self.fileira(casa);
                    let expulsavel = Self::vizinhos(self.peoes(self.cor.oposta()), casa)
                        .any(|peao| self.fileira(peao) > fileira);
                    let apoiado = Self::vizinhos(self.peoes(self.cor), casa)
                        .any(|peao| self.fileira(peao) + 1 == fileira);
                    [
                        fileira >= METADE_DO_ADVERSARIO,
                        !expulsavel,
                        apoiado || !defendido,
                    ] == [true; 3]
                })
                .count(),
        )
    }

    /// Os peões cujos vizinhos estão todos à frente, sem peão dele à frente na coluna (v10 R2).
    fn peoes_atrasados(&self) -> i32 {
        self.meus_peoes_que(|vista, peao| {
            let fileira = vista.fileira(peao);
            let vizinhos: Vec<_> = Self::vizinhos(vista.peoes(vista.cor), peao).collect();
            let todos_a_frente = vizinhos.iter().all(|&outro| vista.fileira(outro) > fileira);
            let aberta = !vista
                .peoes(vista.cor.oposta())
                .iter()
                .any(|&dele| (dele.coluna() == peao.coluna()) & (vista.fileira(dele) > fileira));
            !vizinhos.is_empty() & todos_a_frente & aberta
        })
    }

    /// As peças cravadas contra o próprio rei (v10 R3).
    fn cravadas(&self) -> i32 {
        self.tabuleiro.casa_do_rei(self.cor).map_or(0, |rei| {
            contados(
                LINHAS_DO_REI
                    .iter()
                    .filter(|&&((colunas, fileiras), cravadores)| {
                        let mut pecas =
                            iter::successors(rei.deslocada(colunas, fileiras), |casa| {
                                casa.deslocada(colunas, fileiras)
                            })
                            .filter_map(|casa| self.tabuleiro.peca_em(casa));
                        let primeira_minha = pecas.next().is_some_and(|peca| peca.cor == self.cor);
                        let segunda_cravadora = pecas.next().is_some_and(|peca| {
                            (peca.cor != self.cor) & cravadores.contains(&peca.tipo)
                        });
                        primeira_minha & segunda_cravadora
                    })
                    .count(),
            )
        })
    }

    /// A dama fora de casa com exatamente uma peça menor ainda em casa (v10 R4).
    fn dama_cedo_com_uma(&self) -> i32 {
        let dama = Peca::nova(TipoDePeca::Dama, self.cor);
        let damas: Vec<Casa> = self.casas_de(TipoDePeca::Dama).collect();
        let fora_de_casa =
            !damas.is_empty() & damas.iter().all(|&casa| self.desenvolvida(casa, dama));
        i32::from(fora_de_casa & (self.menores_em_casa() == 1))
    }

    /// O ataque ao meu rei, só com a dama dele no tabuleiro (v13 R1 e R3).
    fn ataque_ao_rei(&self) -> i32 {
        self.com_a_dama_dele(ataque_ao_rei)
    }

    /// As colunas abertas perto do meu rei, só com a dama dele no tabuleiro (v13 R2 e R3).
    fn colunas_abertas_do_rei(&self) -> i32 {
        self.com_a_dama_dele(quantas_colunas_abertas)
    }

    fn com_a_dama_dele(&self, termo: fn(&Tabuleiro, Casa, Cor) -> i32) -> i32 {
        let dama_dele = Peca::nova(TipoDePeca::Dama, self.cor.oposta());
        let com_a_dama = i32::from(self.tabuleiro.mapa(dama_dele) != 0);
        com_a_dama
            * self
                .tabuleiro
                .casa_do_rei(self.cor)
                .map_or(0, |rei| termo(self.tabuleiro, rei, self.cor))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::baterias::{AJUSTES_DA_V15, nota_da_v15};
    use crate::conhecimento::pensar::NaoJogaForaAVitoria;
    use crate::jogador::{Aleatorio, Jogador};
    use std::collections::HashSet;

    type Erro = Box<dyn std::error::Error>;

    /// Posições escolhidas a dedo: o começo, o meio-jogo, finais, reis sem roque, torres na
    /// sétima, baterias, cravadas e peões passados.
    const POSICOES: [&str; 12] = [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4",
        "r3r1k1/1pp2p2/1p2b2p/nNqp4/8/3P3P/2P2PP1/B1Q1RBK1 b - - 6 28",
        "r1bq1rk1/pp3ppp/n3pb2/2Pp4/8/2NQ1N2/PPP1PPPP/2KR1B1R w - - 3 9",
        "r2qkb1r/1Qp2ppp/5n2/3p4/1nPPp3/N3P2P/PP3P1P/R1B1KB1R b KQk - 6 12",
        "2r3k1/1pr2pp1/p3pq1p/8/3P4/2PBQ2P/PP3PP1/3RR1K1 w - - 0 25",
        "6k1/5p1p/8/8/8/3Q4/1B6/4K1R1 b - - 0 1",
        "4k3/3RR3/8/8/8/8/8/4K3 w - - 0 1",
        "4k3/8/P7/8/8/8/8/4K3 b - - 0 1",
        "3rk3/8/8/8/8/8/P7/3RK3 w - - 0 1",
        "4k3/4r3/8/8/8/8/4N3/4K3 w - - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
    ];

    /// As posições de partidas sorteadas: muitas trocas, promoções e finais estranhos.
    fn posicoes_sorteadas(partidas: u64, meios_lances: usize) -> Vec<Posicao> {
        (0..partidas)
            .flat_map(|semente| {
                let mut sorteio = Aleatorio::com_semente(semente);
                std::iter::successors(Some(Posicao::inicial()), move |posicao| {
                    sorteio
                        .escolher(posicao)
                        .map(|lance| posicao.com_lance(lance))
                })
                .take(meios_lances)
            })
            .collect()
    }

    fn escolhidas() -> Result<Vec<Posicao>, Erro> {
        Ok(POSICOES
            .iter()
            .map(|fen| Posicao::de_fen(fen))
            .collect::<Result<_, _>>()?)
    }

    // v16 R1: só com o peso do peão, a nota é a diferença de peões em centipeões.
    #[test]
    fn a_nota_e_a_soma_das_caracteristicas_vezes_os_pesos() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("4k3/pppp4/8/8/8/8/PP6/4K3 w - - 0 1")?;
        let mut so_o_peao = [0; QUANTAS];
        so_o_peao[0] = 100 * ESCALA;

        let das_brancas = nota_com(&so_o_peao, &posicao, Cor::Brancas);
        let das_pretas = nota_com(&so_o_peao, &posicao, Cor::Pretas);

        assert_eq!((das_brancas, das_pretas), (-200, 200));
        assert_eq!(caracteristicas(&posicao)[0], -2);
        Ok(())
    }

    // v16 R1: cada característica tem um nome só dela.
    #[test]
    fn cada_caracteristica_tem_um_nome() {
        let diferentes: HashSet<&str> = NOMES.iter().copied().collect();

        assert_eq!(diferentes.len(), QUANTAS);
        assert!(NOMES.iter().all(|nome| !nome.is_empty()));
    }

    // v16 R1: a mesma posição vista pelos dois lados dá notas opostas.
    #[test]
    fn a_nota_da_v16_e_simetrica() -> Result<(), Erro> {
        let posicoes = escolhidas()?;

        let somas: Vec<i32> = posicoes
            .iter()
            .map(|posicao| nota_da_v16(posicao, Cor::Brancas) + nota_da_v16(posicao, Cor::Pretas))
            .collect();

        assert!(somas.iter().all(|&soma| soma == 0));
        Ok(())
    }

    // v16 R2: com os pesos dos livros, a nota é igual à da v15 nas posições escolhidas e em
    // milhares de posições de partidas sorteadas.
    #[test]
    fn com_os_pesos_dos_livros_e_a_nota_da_v15() -> Result<(), Erro> {
        let mut posicoes = escolhidas()?;
        posicoes.extend(posicoes_sorteadas(60, 160));
        let nota_de =
            |nota: fn(&Posicao, Cor) -> i32, posicao: &Posicao| nota(posicao, Cor::Brancas);

        let primeira_diferente = posicoes
            .iter()
            .map(|posicao| {
                let notas = [nota_de(nota_da_v16, posicao), nota_de(nota_da_v15, posicao)];
                (posicao.para_fen(), notas)
            })
            .find(|(_, [v16, v15])| v16 != v15);

        assert!(posicoes.len() > 5_000);
        assert_eq!(primeira_diferente, None);
        Ok(())
    }

    // v16 R3: com a mesma semente, a v16 escolhe o mesmo lance que a v15.
    #[test]
    fn a_v16_joga_como_a_v15() -> Result<(), Erro> {
        let posicoes = escolhidas()?;
        let rapido = |ajustes| Ajustes {
            rodadas: 3,
            nucleos: 1,
            ..ajustes
        };
        let lances = |ajustes: Ajustes| -> Vec<_> {
            posicoes
                .iter()
                .map(|posicao| {
                    NaoJogaForaAVitoria::com_ajustes(5, rapido(ajustes)).escolher(posicao)
                })
                .collect()
        };

        assert_eq!(lances(AJUSTES_DA_V16), lances(AJUSTES_DA_V15));
        Ok(())
    }
}
