//! v19 · A nota rápida: as mesmas características da v16, calculadas com mapas de bits (um
//! número de 64 bits por tipo de peça), sem listas a cada posição. Ficha da v19 em
//! `docs/ENSINAMENTOS.md`.

use crate::conhecimento::aprendidos::{AJUSTES_DA_V18, PESOS_DA_V18};
use crate::conhecimento::baterias::{
    casas_das_torres, quantas_baterias_na_coluna, quantas_baterias_na_diagonal,
    torres_juntas_na_setima,
};
use crate::conhecimento::pensar::Ajustes;
use crate::conhecimento::pesos::{Caracteristicas, ESCALA, QUANTAS};
use crate::conhecimento::rei_seguro::{ataque_ao_rei, quantas_colunas_abertas};
use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::mapas::{Mapa, ataques_do_peao, ataques_na_diagonal, bit, casas, raio};
use crate::regras::movimento::casa_atacada;
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// As casas da coluna a e da primeira fileira; as outras são elas deslocadas.
const COLUNA_A: Mapa = 0x0101_0101_0101_0101;
const COLUNA_H: Mapa = COLUNA_A << 7;
const FILEIRA_1: Mapa = 0xFF;

/// As 4 casas centrais (d4, e4, d5, e5) e o centro de 16 casas (c3 a f6).
pub(crate) const CENTRO: Mapa = 0x0000_0018_1800_0000;
pub(crate) const CENTRO_MAIOR: Mapa = 0x0000_3C3C_3C3C_0000;

/// As casas em que a soma da coluna e da fileira é par (a1, c1...), e as outras.
pub(crate) const CASAS_PARES: Mapa = 0xAA55_AA55_AA55_AA55;

/// Onde cada cor começa, para saber o que saiu de casa: `[brancas, pretas]`.
const CAVALOS_EM_CASA: [Mapa; 2] = [0x42, 0x42 << 56];
const BISPOS_EM_CASA: [Mapa; 2] = [0x24, 0x24 << 56];
const DAMA_EM_CASA: [Mapa; 2] = [0x08, 0x08 << 56];

/// As duas primeiras fileiras de cada cor, a sétima e as casas de roque do rei (b, c, g e h).
pub(crate) const DUAS_PRIMEIRAS: [Mapa; 2] = [0xFFFF, 0xFFFF << 48];
pub(crate) const SETIMA: [Mapa; 2] = [FILEIRA_1 << 48, FILEIRA_1 << 8];
const CASAS_DE_ROQUE: [Mapa; 2] = [0xC6, 0xC6 << 56];

/// As colunas d e e, onde o rei antes do final está no centro.
pub(crate) const COLUNAS_DO_CENTRO: Mapa = COLUNA_A << 3 | COLUNA_A << 4;

/// O material das peças (sem peões) que ainda deixa a partida no final (v7 R9).
const PECAS_DO_FINAL: u32 = 8;

/// O material dos dois lados na posição inicial: 39 pontos cada (v6).
pub(crate) const MATERIAL_INICIAL_DOS_DOIS: i32 = 78;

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

/// Quantas casas há no mapa.
pub(crate) const fn quantas(mapa: Mapa) -> i32 {
    mapa.count_ones().cast_signed()
}

/// A coluna inteira.
const fn coluna(numero: u8) -> Mapa {
    COLUNA_A << numero
}

/// As colunas vizinhas.
const fn vizinhas(numero: u8) -> Mapa {
    ((coluna(numero) << 1) & !COLUNA_A) | ((coluna(numero) >> 1) & !COLUNA_H)
}

/// As fileiras acima da dada (em direção às pretas) e abaixo dela.
fn acima(fileira: u8) -> Mapa {
    u64::MAX
        .checked_shl(8 * (u32::from(fileira) + 1))
        .unwrap_or(0)
}

const fn abaixo(fileira: u8) -> Mapa {
    (1 << (8 * fileira as u32)) - 1
}

/// As fileiras à frente da casa, do ponto de vista da cor, e as de trás.
fn a_frente(cor: Cor, fileira: u8) -> Mapa {
    [acima(fileira), abaixo(fileira)][cor.indice()]
}

fn atras(cor: Cor, fileira: u8) -> Mapa {
    [abaixo(fileira), acima(fileira)][cor.indice()]
}

/// As duas fileiras logo à frente da dada, do ponto de vista da cor.
fn duas_a_frente(cor: Cor, fileira: u8) -> Mapa {
    [
        acima(fileira) & !acima(fileira + 2),
        abaixo(fileira) & !abaixo(fileira.saturating_sub(2)),
    ][cor.indice()]
}

/// O que vale para os dois lados: se é final.
pub(crate) fn no_final(tabuleiro: &Tabuleiro) -> bool {
    let mapa = |tipo, cor| tabuleiro.mapa(Peca::nova(tipo, cor)).count_ones();
    let sem_damas =
        (mapa(TipoDePeca::Dama, Cor::Brancas) | mapa(TipoDePeca::Dama, Cor::Pretas)) == 0;
    let pecas = |cor| {
        3 * (mapa(TipoDePeca::Cavalo, cor) + mapa(TipoDePeca::Bispo, cor))
            + 5 * mapa(TipoDePeca::Torre, cor)
            + 9 * mapa(TipoDePeca::Dama, cor)
    };
    let poucas = [pecas(Cor::Brancas), pecas(Cor::Pretas)]
        .iter()
        .all(|&pontos| pontos <= PECAS_DO_FINAL);
    sem_damas | poucas
}

/// A posição vista por uma cor, com os mapas de cada tipo.
pub(crate) struct Lado<'a> {
    pub(crate) tabuleiro: &'a Tabuleiro,
    pub(crate) cor: Cor,
    pub(crate) peoes: Mapa,
    pub(crate) peoes_dele: Mapa,
    pub(crate) cavalos: Mapa,
    pub(crate) bispos: Mapa,
    pub(crate) torres: Mapa,
    pub(crate) damas: Mapa,
    pub(crate) minhas: Mapa,
    pub(crate) ocupadas: Mapa,
    pub(crate) rei: Option<Casa>,
    pub(crate) no_final: bool,
}

impl<'a> Lado<'a> {
    pub(crate) fn de(tabuleiro: &'a Tabuleiro, cor: Cor, no_final: bool) -> Self {
        let meu = |tipo| tabuleiro.mapa(Peca::nova(tipo, cor));
        Self {
            tabuleiro,
            cor,
            peoes: meu(TipoDePeca::Peao),
            peoes_dele: tabuleiro.mapa(Peca::nova(TipoDePeca::Peao, cor.oposta())),
            cavalos: meu(TipoDePeca::Cavalo),
            bispos: meu(TipoDePeca::Bispo),
            torres: meu(TipoDePeca::Torre),
            damas: meu(TipoDePeca::Dama),
            minhas: tabuleiro.ocupadas_por(cor),
            ocupadas: tabuleiro.ocupadas(),
            rei: tabuleiro.casa_do_rei(cor),
            no_final,
        }
    }

    /// A fileira contada do lado desta cor: a primeira fileira dela é a 0.
    fn fileira(&self, casa: Casa) -> u8 {
        [casa.fileira(), 7 - casa.fileira()][self.cor.indice()]
    }

    fn menores(&self) -> Mapa {
        self.cavalos | self.bispos
    }

    fn menores_em_casa(&self) -> i32 {
        let cor = self.cor.indice();
        quantas(self.cavalos & CAVALOS_EM_CASA[cor]) + quantas(self.bispos & BISPOS_EM_CASA[cor])
    }

    pub(crate) fn menores_desenvolvidas(&self) -> i32 {
        quantas(self.menores()) - self.menores_em_casa()
    }

    fn casas_dos_bispos(&self) -> i32 {
        casas(self.bispos)
            .map(|bispo| quantas(ataques_na_diagonal(bispo, self.ocupadas) & !self.minhas))
            .sum()
    }

    fn peoes_na_cor_dos_bispos(&self) -> i32 {
        casas(self.bispos)
            .map(|bispo| {
                let pares = [!CASAS_PARES, CASAS_PARES][usize::from(bit(bispo) & CASAS_PARES != 0)];
                quantas(self.peoes & pares)
            })
            .sum()
    }

    pub(crate) fn bispos_do_par(&self) -> i32 {
        let bispos = quantas(self.bispos);
        bispos * i32::from(bispos >= 2)
    }

    /// As torres pela coluna: `[tem peão meu, tem peão dele]`.
    fn torres_na_coluna(&self, peoes_na_coluna: [bool; 2]) -> i32 {
        let contadas = casas(self.torres).filter(|torre| {
            let coluna = coluna(torre.coluna());
            [self.peoes & coluna != 0, self.peoes_dele & coluna != 0] == peoes_na_coluna
        });
        quantas_em(contadas)
    }

    pub(crate) fn damas_cedo(&self) -> i32 {
        i32::from(self.menores_em_casa() >= 2)
            * quantas(self.damas & !DAMA_EM_CASA[self.cor.indice()])
    }

    /// O termo do rei, só na fase pedida.
    pub(crate) fn do_rei(&self, termo: fn(&Self, Casa) -> i32, antes_do_final: bool) -> i32 {
        let na_fase = antes_do_final != self.no_final;
        i32::from(na_fase) * self.rei.map_or(0, |rei| termo(self, rei))
    }

    pub(crate) fn rocado(&self, rei: Casa) -> bool {
        bit(rei) & CASAS_DE_ROQUE[self.cor.indice()] != 0
    }

    pub(crate) fn escudo(&self, rei: Casa) -> i32 {
        let na_frente = self.peoes
            & (coluna(rei.coluna()) | vizinhas(rei.coluna()))
            & duas_a_frente(self.cor, rei.fileira());
        quantas(na_frente) * i32::from(self.rocado(rei))
    }

    pub(crate) fn distancia_ao_centro(rei: Casa) -> i32 {
        let distancia = |posicao: u8| 3_u8.saturating_sub(posicao).max(posicao.saturating_sub(4));
        i32::from(distancia(rei.coluna()).max(distancia(rei.fileira())))
    }

    /// Os meus peões que passam no critério.
    fn peoes_que(&self, criterio: impl Fn(&Self, Casa) -> bool) -> i32 {
        quantas_em(casas(self.peoes).filter(|&peao| criterio(self, peao)))
    }

    fn dobrado(&self, peao: Casa) -> bool {
        self.peoes & coluna(peao.coluna()) & atras(self.cor, peao.fileira()) != 0
    }

    fn isolado(&self, peao: Casa) -> bool {
        self.peoes & vizinhas(peao.coluna()) == 0
    }

    fn passado(&self, peao: Casa) -> bool {
        let tres = coluna(peao.coluna()) | vizinhas(peao.coluna());
        self.peoes_dele & tres & a_frente(self.cor, peao.fileira()) == 0
    }

    fn atrasado(&self, peao: Casa) -> bool {
        let vizinhos = self.peoes & vizinhas(peao.coluna());
        let frente = a_frente(self.cor, peao.fileira());
        let aberta = self.peoes_dele & coluna(peao.coluna()) & frente == 0;
        [vizinhos != 0, vizinhos & !frente == 0, aberta] == [true; 3]
    }

    fn pecas_sem_defesa(&self) -> i32 {
        let pecas = self.menores() | self.torres | self.damas;
        quantas_em(casas(pecas).filter(|&casa| !casa_atacada(self.tabuleiro, casa, self.cor)))
    }

    /// À frente em material, cada ponto a menos no tabuleiro vale 1; atrás, o contrário (v6).
    fn trocas(&self) -> i32 {
        let pontos = |cor| {
            let mapa = |tipo| quantas(self.tabuleiro.mapa(Peca::nova(tipo, cor)));
            mapa(TipoDePeca::Peao)
                + 3 * (mapa(TipoDePeca::Cavalo) + mapa(TipoDePeca::Bispo))
                + 5 * mapa(TipoDePeca::Torre)
                + 9 * mapa(TipoDePeca::Dama)
        };
        let (meus, dele) = (pontos(self.cor), pontos(self.cor.oposta()));
        (meus - dele).signum() * (MATERIAL_INICIAL_DOS_DOIS - (meus + dele)).max(0)
    }

    /// Os cavalos no ponto de apoio; com `defendido`, só os apoiados por um peão (v10 R1).
    fn cavalos_no_apoio(&self, defendido: bool) -> i32 {
        /// A partir de que fileira, contada do próprio lado, a casa está na metade dele.
        const METADE_DO_ADVERSARIO: u8 = 4;
        quantas_em(casas(self.cavalos).filter(|&cavalo| {
            let expulsavel =
                self.peoes_dele & vizinhas(cavalo.coluna()) & a_frente(self.cor, cavalo.fileira())
                    != 0;
            let apoiado = ataques_do_peao(self.cor.oposta(), cavalo) & self.peoes != 0;
            [
                self.fileira(cavalo) >= METADE_DO_ADVERSARIO,
                !expulsavel,
                apoiado || !defendido,
            ] == [true; 3]
        }))
    }

    /// As peças cravadas contra o próprio rei (v10 R3).
    fn cravadas(&self) -> i32 {
        self.rei.map_or(0, |rei| {
            quantas_em(LINHAS_DO_REI.iter().filter(|&&(direcao, cravadores)| {
                let primeira = raio(rei, direcao, self.ocupadas) & self.ocupadas;
                let segunda = casas(primeira)
                    .map(|casa| raio(casa, direcao, self.ocupadas) & self.ocupadas)
                    .next()
                    .unwrap_or(0);
                let dele = |tipo| self.tabuleiro.mapa(Peca::nova(tipo, self.cor.oposta()));
                let cravador = dele(cravadores[0]) | dele(cravadores[1]);
                [primeira & self.minhas != 0, segunda & cravador != 0] == [true; 2]
            }))
        })
    }

    pub(crate) fn dama_cedo_com_uma(&self) -> i32 {
        let fora_de_casa = [
            self.damas != 0,
            self.damas & DAMA_EM_CASA[self.cor.indice()] == 0,
            self.menores_em_casa() == 1,
        ];
        i32::from(fora_de_casa == [true; 3])
    }

    /// O termo do rei da v13, só com a dama dele no tabuleiro.
    pub(crate) fn com_a_dama_dele(&self, termo: fn(&Tabuleiro, Casa, Cor) -> i32) -> i32 {
        let dama_dele = self
            .tabuleiro
            .mapa(Peca::nova(TipoDePeca::Dama, self.cor.oposta()));
        i32::from(dama_dele != 0)
            * self
                .rei
                .map_or(0, |rei| termo(self.tabuleiro, rei, self.cor))
    }
}

/// Quantos itens o iterador tem, como característica.
fn quantas_em<T>(itens: impl Iterator<Item = T>) -> i32 {
    i32::try_from(itens.count()).unwrap_or_default()
}

/// Como contar cada característica, na ordem da tabela da v16 (padrão tabela de despacho).
pub(crate) const CONTAGENS: [fn(&Lado) -> i32; QUANTAS] = [
    |lado| quantas(lado.peoes),
    |lado| quantas(lado.cavalos),
    |lado| quantas(lado.bispos),
    |lado| quantas(lado.torres),
    |lado| quantas(lado.damas),
    |lado| quantas(lado.menores() & CENTRO_MAIOR & !CENTRO),
    |lado| quantas(lado.menores() & CENTRO),
    |lado| lado.menores_desenvolvidas(),
    |lado| quantas(lado.cavalos & DUAS_PRIMEIRAS[lado.cor.indice()]),
    |lado| lado.casas_dos_bispos(),
    |lado| lado.peoes_na_cor_dos_bispos(),
    |lado| lado.bispos_do_par(),
    |lado| lado.torres_na_coluna([false, false]),
    |lado| lado.torres_na_coluna([false, true]),
    |lado| quantas(lado.torres & SETIMA[lado.cor.indice()]),
    |lado| lado.damas_cedo(),
    |lado| lado.do_rei(|lado, rei| i32::from(lado.rocado(rei)), true),
    |lado| lado.do_rei(Lado::escudo, true),
    |lado| lado.do_rei(|_, rei| i32::from(bit(rei) & COLUNAS_DO_CENTRO != 0), true),
    |lado| lado.do_rei(|_, _| 1, false),
    |lado| lado.do_rei(|_, rei| Lado::distancia_ao_centro(rei), false),
    |lado| quantas(lado.peoes & CENTRO),
    |lado| lado.peoes_que(Lado::dobrado),
    |lado| lado.peoes_que(Lado::isolado),
    |lado| lado.peoes_que(|lado, peao| (lado.fileira(peao) == 1) & lado.passado(peao)),
    |lado| lado.peoes_que(|lado, peao| (lado.fileira(peao) == 2) & lado.passado(peao)),
    |lado| lado.peoes_que(|lado, peao| (lado.fileira(peao) == 3) & lado.passado(peao)),
    |lado| lado.peoes_que(|lado, peao| (lado.fileira(peao) == 4) & lado.passado(peao)),
    |lado| lado.peoes_que(|lado, peao| (lado.fileira(peao) == 5) & lado.passado(peao)),
    |lado| lado.peoes_que(|lado, peao| (lado.fileira(peao) == 6) & lado.passado(peao)),
    |lado| lado.pecas_sem_defesa(),
    |lado| lado.trocas(),
    |lado| lado.cavalos_no_apoio(false),
    |lado| lado.cavalos_no_apoio(true),
    |lado| lado.peoes_que(Lado::atrasado),
    |lado| lado.cravadas(),
    |lado| lado.dama_cedo_com_uma(),
    |lado| lado.com_a_dama_dele(ataque_ao_rei),
    |lado| lado.com_a_dama_dele(quantas_colunas_abertas),
    |lado| casas_das_torres(lado.tabuleiro, lado.cor),
    |lado| quantas_baterias_na_coluna(lado.tabuleiro, lado.cor),
    |lado| quantas_baterias_na_diagonal(lado.tabuleiro, lado.cor),
    |lado| torres_juntas_na_setima(lado.tabuleiro, lado.cor),
];

/// As características da posição, iguais às de [`crate::conhecimento::pesos::caracteristicas`]
/// (v19 R1).
#[must_use]
pub fn caracteristicas_rapidas(posicao: &Posicao) -> Caracteristicas {
    caracteristicas_pela_tabela(posicao, &CONTAGENS)
}

/// As características contadas por uma tabela: as das brancas menos as das pretas.
pub(crate) fn caracteristicas_pela_tabela(
    posicao: &Posicao,
    contagens: &[fn(&Lado) -> i32; QUANTAS],
) -> Caracteristicas {
    let tabuleiro = &posicao.tabuleiro;
    let final_ = no_final(tabuleiro);
    let brancas = Lado::de(tabuleiro, Cor::Brancas, final_);
    let pretas = Lado::de(tabuleiro, Cor::Pretas, final_);
    contagens.map(|contar| contar(&brancas) - contar(&pretas))
}

/// A nota da v19: as características rápidas com os pesos da v18 (v19 R3).
#[must_use]
pub fn nota_da_v19(posicao: &Posicao, eu: Cor) -> i32 {
    nota_das_caracteristicas(&caracteristicas_rapidas(posicao), eu)
}

/// A nota das características com os pesos da v18, para quem tem a vez.
pub(crate) fn nota_das_caracteristicas(caracteristicas: &Caracteristicas, eu: Cor) -> i32 {
    let soma: i32 = caracteristicas
        .iter()
        .zip(&PESOS_DA_V18)
        .map(|(caracteristica, peso)| caracteristica * peso)
        .sum();
    [1, -1][eu.indice()] * soma / ESCALA
}

/// Os ajustes com que a v19 joga: a busca e os pesos da v18, com a nota rápida (v19 R3).
pub const AJUSTES_DA_V19: Ajustes = Ajustes {
    avaliacao: nota_da_v19,
    ..AJUSTES_DA_V18
};

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::aprendidos::nota_da_v18;
    use crate::conhecimento::pesos::caracteristicas;
    use crate::jogador::{Aleatorio, Jogador};

    type Erro = Box<dyn std::error::Error>;

    /// As mesmas posições escolhidas do teste da v16.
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

    /// As posições de partidas sorteadas, como no teste da v16.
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

    // v19 R1: as características rápidas são as da v16, uma a uma.
    #[test]
    fn as_caracteristicas_sao_as_da_v16() -> Result<(), Erro> {
        let mut posicoes: Vec<Posicao> = POSICOES
            .iter()
            .map(|fen| Posicao::de_fen(fen))
            .collect::<Result<_, _>>()?;
        posicoes.extend(posicoes_sorteadas(60, 160));

        let primeira_diferente = posicoes
            .iter()
            .map(|posicao| {
                let rapidas = caracteristicas_rapidas(posicao);
                (posicao.para_fen(), rapidas, caracteristicas(posicao))
            })
            .find(|(_, rapidas, lentas)| rapidas != lentas);

        assert!(posicoes.len() > 5_000);
        assert_eq!(primeira_diferente, None);
        Ok(())
    }

    // v19 R3: a nota da v19 é a da v18, e a busca escolhe o mesmo lance.
    #[test]
    fn a_v19_pensa_como_a_v18() -> Result<(), Erro> {
        let posicao =
            Posicao::de_fen("r3r1k1/1pp2p2/1p2b2p/nNqp4/8/3P3P/2P2PP1/B1Q1RBK1 b - - 6 28")?;
        let rapido = |ajustes| Ajustes {
            rodadas: 3,
            nucleos: 1,
            ..ajustes
        };
        let lance = |ajustes| {
            crate::conhecimento::pensar::NaoJogaForaAVitoria::com_ajustes(5, rapido(ajustes))
                .escolher(&posicao)
        };

        assert_eq!(
            nota_da_v19(&posicao, Cor::Pretas),
            nota_da_v18(&posicao, Cor::Pretas)
        );
        assert_eq!(lance(AJUSTES_DA_V19), lance(AJUSTES_DA_V18));
        Ok(())
    }
}
