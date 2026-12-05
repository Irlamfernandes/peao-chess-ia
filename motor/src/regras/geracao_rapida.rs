//! A geração rápida (v20): os mesmos lances legais das regras, tirados direto dos mapas de bits
//! das peças, sem montar uma lista de casas para cada peça.

use crate::regras::casa::Casa;
use crate::regras::geracao::lances_ate;
use crate::regras::lance::Lance;
use crate::regras::mapas::{
    Mapa, ataques_do_peao, ataques_em_linha, ataques_na_diagonal, bit, casas, passos_do_rei,
    saltos_do_cavalo,
};
use crate::regras::movimento::FILEIRA_DE_PROMOCAO;
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;

/// As casas que uma peça (que não é peão) alcança da casa, com essas casas ocupadas.
type Alcance = fn(Casa, Mapa) -> Mapa;

/// Tabela de despacho: as peças que não são peão e o alcance de cada uma.
const ALCANCES: [(TipoDePeca, Alcance); 5] = [
    (TipoDePeca::Cavalo, |casa, _| saltos_do_cavalo(casa)),
    (TipoDePeca::Bispo, ataques_na_diagonal),
    (TipoDePeca::Torre, ataques_em_linha),
    (TipoDePeca::Dama, |casa, ocupadas| {
        ataques_em_linha(casa, ocupadas) | ataques_na_diagonal(casa, ocupadas)
    }),
    (TipoDePeca::Rei, |casa, _| passos_do_rei(casa)),
];

/// Um passo do peão para a frente, no mapa inteiro: as brancas sobem e as pretas descem.
const AVANCO: [fn(Mapa) -> Mapa; 2] = [|mapa| mapa << 8, |mapa| mapa >> 8];

/// A fileira aonde o peão chega com o primeiro passo saindo da casa inicial: só dali ele pode
/// dar o segundo.
const FILEIRA_DO_SEGUNDO_PASSO: [Mapa; 2] = [0x0000_0000_00FF_0000, 0x0000_FF00_0000_0000];

/// A última fileira de cada cor, onde o peão promove.
const ULTIMA_FILEIRA: [Mapa; 2] = [0xFF00_0000_0000_0000, 0x0000_0000_0000_00FF];

/// Espaço reservado de uma vez para os lances de uma posição: quase nenhuma passa disso, e a
/// lista não precisa crescer aos poucos.
const LANCES_DE_UMA_POSICAO: usize = 64;

/// O que a conferência sem jogar sabe da posição (v23 R1).
struct Guarda {
    /// A casa do próprio rei, se houver.
    rei: Option<Casa>,
    /// As casas ocupadas sem o rei: fugindo pela linha de um ataque, ele não se esconde atrás
    /// de si mesmo.
    sem_o_rei: Mapa,
    /// As peças cravadas no rei: só andam na linha dele.
    cravadas: Mapa,
    /// Aonde as outras peças podem ir: qualquer casa fora do xeque; num xeque, a casa de quem
    /// o dá e o caminho até o rei; no xeque duplo, nenhuma (só o rei anda).
    bloqueio: Mapa,
}

/// As duas maneiras de duas casas ficarem alinhadas: na linha reta e na diagonal.
const ALINHAMENTOS: [fn(Casa, Mapa) -> Mapa; 2] = [ataques_em_linha, ataques_na_diagonal];

/// As casas entre duas casas alinhadas, sem elas; nenhuma, se não estiverem alinhadas.
fn entre(uma: Casa, outra: Casa) -> Mapa {
    ALINHAMENTOS.iter().fold(0, |mapa, &alcance| {
        let alinhadas = alcance(uma, 0) & bit(outra) != 0;
        mapa | [0, alcance(uma, bit(outra)) & alcance(outra, bit(uma))][usize::from(alinhadas)]
    })
}

/// A linha inteira que passa pelas duas casas, com elas.
fn linha(uma: Casa, outra: Casa) -> Mapa {
    ALINHAMENTOS
        .iter()
        .fold(bit(uma) | bit(outra), |mapa, &alcance| {
            let alinhadas = alcance(uma, 0) & bit(outra) != 0;
            mapa | [0, alcance(uma, 0) & alcance(outra, 0)][usize::from(alinhadas)]
        })
}

/// A outra peça vai para onde o xeque deixa e, se cravada, não sai da linha do rei.
fn a_salvo_pelos_mapas(guarda: &Guarda, lance: Lance) -> bool {
    let cravada = guarda.cravadas & bit(lance.origem) != 0;
    let caminho = guarda.rei.map_or(Mapa::MAX, |rei| {
        [Mapa::MAX, linha(rei, lance.origem)][usize::from(cravada)]
    });
    bit(lance.destino) & guarda.bloqueio & caminho != 0
}

/// Para onde os lances gerados podem ir.
#[derive(Clone, Copy)]
struct Alvos {
    /// As peças que não são peão: as casas sem peça própria, ou só as das peças adversárias.
    das_pecas: Mapa,
    /// Os avanços do peão: qualquer casa, ou só a última fileira (promover conta como captura).
    dos_avancos: Mapa,
    /// Os roques possíveis, ou nenhum.
    roques: fn(&Posicao) -> Vec<Lance>,
}

impl Posicao {
    /// Os lances legais de quem tem a vez, tirados dos mapas de bits (v20 R1).
    #[must_use]
    pub fn lances_rapidos(&self) -> Vec<Lance> {
        self.legais(self.todos_os_alvos())
    }

    /// Os lances legais que capturam (inclusive en passant) ou promovem (v20 R2).
    #[must_use]
    pub fn capturas_rapidas(&self) -> Vec<Lance> {
        self.legais(self.alvos_das_capturas())
    }

    /// Os mesmos lances de [`Posicao::lances_rapidos`], na mesma ordem, conferidos sem fazer o
    /// lance (v23 R1).
    #[must_use]
    pub fn lances_conferidos(&self) -> Vec<Lance> {
        self.conferidos(self.todos_os_alvos())
    }

    /// As mesmas capturas de [`Posicao::capturas_rapidas`], na mesma ordem, conferidas sem fazer
    /// o lance (v23 R1).
    #[must_use]
    pub fn capturas_conferidas(&self) -> Vec<Lance> {
        self.conferidos(self.alvos_das_capturas())
    }

    /// Existe algum lance legal? Para no primeiro (mate e afogamento, v20 R2).
    #[must_use]
    pub fn tem_lance_rapido(&self) -> bool {
        let perigosas = self.origens_perigosas();
        self.pseudolegais(self.todos_os_alvos())
            .any(|lance| self.deixa_o_rei_a_salvo(perigosas, lance))
    }

    /// Todos os destinos: as casas sem peça própria, todos os avanços e os roques.
    fn todos_os_alvos(&self) -> Alvos {
        Alvos {
            das_pecas: !self.tabuleiro.ocupadas_por(self.vez),
            dos_avancos: Mapa::MAX,
            roques: Self::lances_de_roque,
        }
    }

    /// Só as peças adversárias e as promoções: promover conta como captura.
    fn alvos_das_capturas(&self) -> Alvos {
        Alvos {
            das_pecas: self.tabuleiro.ocupadas_por(self.vez.oposta()),
            dos_avancos: ULTIMA_FILEIRA[self.vez.indice()],
            roques: |_| Vec::new(),
        }
    }

    /// Os lances gerados que não deixam o próprio rei em xeque, conferidos pelos mapas (v23 R1).
    fn conferidos(&self, alvos: Alvos) -> Vec<Lance> {
        let guarda = self.guarda();
        let mut lances = Vec::with_capacity(LANCES_DE_UMA_POSICAO);
        lances.extend(
            self.pseudolegais(alvos)
                .filter(|&lance| self.fica_a_salvo(&guarda, lance)),
        );
        lances
    }

    /// O que a conferência sem jogar precisa saber da posição, calculado uma vez só.
    fn guarda(&self) -> Guarda {
        let ocupadas = self.tabuleiro.ocupadas();
        let rei = self.tabuleiro.casa_do_rei(self.vez);
        let xeque = rei.map_or(0, |rei| self.atacantes(rei, ocupadas));
        let caminho = rei.map_or(0, |rei| {
            casas(xeque).fold(xeque, |mapa, atacante| mapa | entre(rei, atacante))
        });
        let duplo = xeque & xeque.wrapping_sub(1) != 0;
        Guarda {
            rei,
            sem_o_rei: ocupadas ^ rei.map_or(0, bit),
            cravadas: rei.map_or(0, |rei| self.cravadas(rei, ocupadas)),
            bloqueio: [Mapa::MAX, caminho, 0][usize::from(xeque != 0) + usize::from(duplo)],
        }
    }

    /// As peças adversárias que atacam a casa, com essas casas ocupadas.
    fn atacantes(&self, casa: Casa, ocupadas: Mapa) -> Mapa {
        let dele = |tipo| self.tabuleiro.mapa(Peca::nova(tipo, self.vez.oposta()));
        let dama = dele(TipoDePeca::Dama);
        (ataques_do_peao(self.vez, casa) & dele(TipoDePeca::Peao))
            | (saltos_do_cavalo(casa) & dele(TipoDePeca::Cavalo))
            | (passos_do_rei(casa) & dele(TipoDePeca::Rei))
            | (ataques_na_diagonal(casa, ocupadas) & (dele(TipoDePeca::Bispo) | dama))
            | (ataques_em_linha(casa, ocupadas) & (dele(TipoDePeca::Torre) | dama))
    }

    /// As próprias peças que, se saírem, deixam uma torre, um bispo ou uma dama adversária
    /// atacar o rei por uma linha nova. Em xeque, a linha do xeque já aberta não conta.
    fn cravadas(&self, rei: Casa, ocupadas: Mapa) -> Mapa {
        let dele = |tipo| self.tabuleiro.mapa(Peca::nova(tipo, self.vez.oposta()));
        let dama = dele(TipoDePeca::Dama);
        let [em_linha, na_diagonal] =
            [dele(TipoDePeca::Torre), dele(TipoDePeca::Bispo)].map(|pecas| pecas | dama);
        let deslizam_ate_o_rei = |ocupadas| {
            (ataques_em_linha(rei, ocupadas) & em_linha)
                | (ataques_na_diagonal(rei, ocupadas) & na_diagonal)
        };
        let ja_atacam = deslizam_ate_o_rei(ocupadas);
        let vizinhas = (ataques_em_linha(rei, ocupadas) | ataques_na_diagonal(rei, ocupadas))
            & self.tabuleiro.ocupadas_por(self.vez);
        casas(vizinhas)
            .filter(|&casa| deslizam_ate_o_rei(ocupadas ^ bit(casa)) & !ja_atacam != 0)
            .fold(0, |mapa, casa| mapa | bit(casa))
    }

    /// O lance deixa o próprio rei a salvo? O rei confere a casa de destino; as outras peças,
    /// o bloqueio do xeque e a linha da cravada; o en passant e o roque ainda fazem o lance.
    fn fica_a_salvo(&self, guarda: &Guarda, lance: Lance) -> bool {
        const JEITOS: [fn(&Posicao, &Guarda, Lance) -> bool; 3] = [
            |_, guarda, lance| a_salvo_pelos_mapas(guarda, lance),
            Posicao::a_salvo_o_rei,
            |posicao, _, lance| !posicao.com_lance(lance).rei_atacado(posicao.vez),
        ];
        let do_rei = guarda.rei == Some(lance.origem);
        let roque = do_rei & (lance.origem.coluna().abs_diff(lance.destino.coluna()) == 2);
        let en_passant = self.en_passant == Some(lance.destino);
        JEITOS[usize::from(do_rei).max(2 * usize::from(roque | en_passant))](self, guarda, lance)
    }

    /// O rei não pisa em casa atacada, nem na linha de quem o ataca por trás dele.
    fn a_salvo_o_rei(&self, guarda: &Guarda, lance: Lance) -> bool {
        self.atacantes(lance.destino, guarda.sem_o_rei) == 0
    }

    /// Os lances gerados que não deixam o próprio rei em xeque.
    fn legais(&self, alvos: Alvos) -> Vec<Lance> {
        let perigosas = self.origens_perigosas();
        let mut lances = Vec::with_capacity(LANCES_DE_UMA_POSICAO);
        lances.extend(
            self.pseudolegais(alvos)
                .filter(|&lance| self.deixa_o_rei_a_salvo(perigosas, lance)),
        );
        lances
    }

    /// O lance deixa o próprio rei a salvo? Só confere fazendo o lance quando ele sai de uma
    /// casa perigosa ou é en passant (que tira um peão de fora do destino e pode abrir linha).
    fn deixa_o_rei_a_salvo(&self, perigosas: Mapa, lance: Lance) -> bool {
        let en_passant = self.en_passant.map_or(0, bit) & bit(lance.destino);
        (perigosas & bit(lance.origem)) | en_passant == 0
            || !self.com_lance(lance).rei_atacado(self.vez)
    }

    /// As casas de onde um lance pode expor o rei: em xeque, todas; fora dele, a do rei e as das
    /// peças cravadas.
    fn origens_perigosas(&self) -> Mapa {
        const CASOS: [fn(&Posicao) -> Mapa; 2] = [Posicao::rei_e_cravadas, |_| Mapa::MAX];
        CASOS[usize::from(self.em_xeque())](self)
    }

    /// A casa do rei e as das peças cravadas nele: as próprias peças que, se saírem, deixam uma
    /// torre, um bispo ou uma dama adversária atacar o rei.
    fn rei_e_cravadas(&self) -> Mapa {
        let tabuleiro = &self.tabuleiro;
        let ocupadas = tabuleiro.ocupadas();
        let dele = |tipo| tabuleiro.mapa(Peca::nova(tipo, self.vez.oposta()));
        let dama = dele(TipoDePeca::Dama);
        let [em_linha, na_diagonal] =
            [dele(TipoDePeca::Torre), dele(TipoDePeca::Bispo)].map(|pecas| pecas | dama);
        tabuleiro.casa_do_rei(self.vez).map_or(0, |rei| {
            let vizinhas = (ataques_em_linha(rei, ocupadas) | ataques_na_diagonal(rei, ocupadas))
                & tabuleiro.ocupadas_por(self.vez);
            casas(vizinhas)
                .filter(|&casa| {
                    let sem_ela = ocupadas ^ bit(casa);
                    (ataques_em_linha(rei, sem_ela) & em_linha)
                        | (ataques_na_diagonal(rei, sem_ela) & na_diagonal)
                        != 0
                })
                .fold(bit(rei), |mapa, casa| mapa | bit(casa))
        })
    }

    /// Os lances que seguem o movimento das peças, sem olhar o próprio rei.
    fn pseudolegais(&self, alvos: Alvos) -> impl Iterator<Item = Lance> + '_ {
        let ocupadas = self.tabuleiro.ocupadas();
        let das_pecas = ALCANCES.iter().flat_map(move |&(tipo, alcance)| {
            casas(self.tabuleiro.mapa(Peca::nova(tipo, self.vez))).flat_map(move |origem| {
                casas(alcance(origem, ocupadas) & alvos.das_pecas)
                    .map(move |destino| Lance::novo(origem, destino))
            })
        });
        das_pecas
            .chain(self.lances_dos_peoes(alvos))
            .chain((alvos.roques)(self))
    }

    /// O peão avança uma casa livre (ou duas, saindo da casa inicial) e captura na diagonal uma
    /// peça adversária ou en passant; na última fileira, promove.
    fn lances_dos_peoes(&self, alvos: Alvos) -> impl Iterator<Item = Lance> + '_ {
        let cor = self.vez.indice();
        let avancar = AVANCO[cor];
        let livres = !self.tabuleiro.ocupadas();
        let capturaveis =
            self.tabuleiro.ocupadas_por(self.vez.oposta()) | self.en_passant.map_or(0, bit);
        let peoes = self.tabuleiro.mapa(Peca::nova(TipoDePeca::Peao, self.vez));
        casas(peoes).flat_map(move |origem| {
            let um_passo = avancar(bit(origem)) & livres;
            let dois_passos = avancar(um_passo & FILEIRA_DO_SEGUNDO_PASSO[cor]) & livres;
            let capturas = ataques_do_peao(self.vez, origem) & capturaveis;
            let destinos = ((um_passo | dois_passos) & alvos.dos_avancos) | capturas;
            casas(destinos).flat_map(move |destino| {
                lances_ate(
                    origem,
                    destino,
                    destino.fileira() == FILEIRA_DE_PROMOCAO[cor],
                )
            })
        })
    }
}

#[cfg(test)]
mod testes {
    use crate::regras::lance::Lance;
    use crate::regras::posicao::{FEN_INICIAL, Posicao};

    type Erro = Box<dyn std::error::Error>;

    /// Posições com tudo o que a geração precisa acertar: roques, en passant (inclusive o que
    /// expõe o rei na fileira), promoções com e sem captura, cravadas e xeque duplo.
    const POSICOES: [&str; 10] = [
        FEN_INICIAL,
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
        "8/8/8/K2pP2r/8/8/8/7k w - d6 0 1",
        "4k3/8/8/8/1b6/8/3n4/4K3 w - - 0 1",
        "1r2k3/P7/8/8/8/8/8/4K3 w - - 0 1",
        "4k3/8/8/8/8/8/p7/1R2K3 b - - 0 1",
        "r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1",
    ];

    /// Os lances numa ordem fixa, para comparar conjuntos.
    fn em_ordem(mut lances: Vec<Lance>) -> Vec<Lance> {
        lances.sort_by_key(|lance| {
            let promocao = lance.promocao.map(|tipo| tipo.indice() + 1);
            (lance.origem.indice(), lance.destino.indice(), promocao)
        });
        lances
    }

    /// As posições escolhidas e as de partidas sorteadas a partir delas: 20 partidas de até 60
    /// meios-lances de cada uma, sempre com o mesmo sorteio.
    fn posicoes() -> Result<Vec<Posicao>, Erro> {
        let escolhidas: Vec<Posicao> = POSICOES
            .iter()
            .map(|fen| Posicao::de_fen(fen))
            .collect::<Result<_, _>>()?;
        let mut sorteio: u64 = 0x5EED;
        let mut sortear = move |quantos: usize| {
            sorteio = sorteio
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            usize::try_from(sorteio >> 33).unwrap_or_default() % quantos.max(1)
        };
        let partidas = escolhidas.iter().flat_map(|&inicio| {
            (0..20).flat_map(move |_| {
                std::iter::successors(Some(inicio), |posicao| {
                    let lances = posicao.lances_legais();
                    lances
                        .get(sortear(lances.len()))
                        .map(|&lance| posicao.com_lance(lance))
                })
                .take(60)
                .collect::<Vec<_>>()
            })
        });
        Ok(escolhidas.iter().copied().chain(partidas).collect())
    }

    // v20 R1: os mesmos lances legais das regras, em cada posição.
    #[test]
    fn da_os_mesmos_lances_que_as_regras() -> Result<(), Erro> {
        let posicoes = posicoes()?;

        let primeira_diferente = posicoes
            .iter()
            .map(|posicao| {
                let rapidos = em_ordem(posicao.lances_rapidos());
                (
                    posicao.para_fen(),
                    rapidos,
                    em_ordem(posicao.lances_legais()),
                )
            })
            .find(|(_, rapidos, das_regras)| rapidos != das_regras);

        assert!(posicoes.len() > 5_000, "{}", posicoes.len());
        assert_eq!(primeira_diferente, None);
        Ok(())
    }

    fn perft_rapido(posicao: &Posicao, profundidade: u32) -> u64 {
        profundidade.checked_sub(1).map_or(1, |restante| {
            posicao
                .lances_rapidos()
                .into_iter()
                .map(|lance| perft_rapido(&posicao.com_lance(lance), restante))
                .sum()
        })
    }

    // v20 R1: o perft bate com os valores conhecidos.
    #[test]
    fn o_perft_rapido_bate_com_os_valores_conhecidos() -> Result<(), Erro> {
        let inicial = Posicao::inicial();
        let kiwipete = Posicao::de_fen(POSICOES[1])?;

        let contagens = [
            perft_rapido(&inicial, 3),
            perft_rapido(&kiwipete, 2),
            perft_rapido(&Posicao::de_fen(POSICOES[2])?, 3),
        ];

        assert_eq!(contagens, [8_902, 2_039, 2_812]);
        Ok(())
    }

    // v20 R2: as capturas rápidas são os lances legais que capturam ou promovem.
    #[test]
    fn as_capturas_sao_as_das_regras() -> Result<(), Erro> {
        let posicoes = posicoes()?;

        let primeira_diferente = posicoes
            .iter()
            .map(|posicao| {
                let rapidas = em_ordem(posicao.capturas_rapidas());
                let das_regras = posicao.lances_legais_que(|lance| captura(posicao, lance));
                (posicao.para_fen(), rapidas, em_ordem(das_regras))
            })
            .find(|(_, rapidas, das_regras)| rapidas != das_regras);

        assert_eq!(primeira_diferente, None);
        Ok(())
    }

    /// Posições a mais para a conferência sem jogar (v23 R1): xeque com peças em volta do rei,
    /// xeque duplo, cravada em xeque, en passant que tira quem dá o xeque, rei que foge pela
    /// linha do xeque e uma posição sem rei.
    const EM_XEQUE: [&str; 6] = [
        "4k3/8/8/8/8/2b5/8/R3K2R w KQ - 0 1",
        "4k3/8/8/8/1b6/8/4r3/R3K3 w Q - 0 1",
        "4k3/4r3/8/8/8/8/3B4/r3K3 w - - 0 1",
        "8/8/8/3k4/4pP2/8/8/4K3 b - f3 0 1",
        "4r1k1/8/8/8/8/8/8/4K3 w - - 0 1",
        "8/8/8/8/8/8/8/R6r w - - 0 1",
    ];

    /// As posições de [`posicoes`] e as de [`EM_XEQUE`].
    fn posicoes_com_xeques() -> Result<Vec<Posicao>, Erro> {
        let mut todas = posicoes()?;
        for fen in EM_XEQUE {
            todas.push(Posicao::de_fen(fen)?);
        }
        Ok(todas)
    }

    // v23 R1: conferidos sem jogar, os mesmos lances e as mesmas capturas, na mesma ordem.
    #[test]
    fn conferir_sem_jogar_da_os_mesmos_lances() -> Result<(), Erro> {
        let posicoes = posicoes_com_xeques()?;

        let primeira_diferente = posicoes
            .iter()
            .map(|posicao| {
                (
                    posicao.para_fen(),
                    [posicao.lances_conferidos(), posicao.capturas_conferidas()],
                    [posicao.lances_rapidos(), posicao.capturas_rapidas()],
                )
            })
            .find(|(_, conferidos, rapidos)| conferidos != rapidos);
        let em_xeque = posicoes.iter().filter(|posicao| posicao.em_xeque()).count();

        assert!(em_xeque > 300, "{em_xeque}");
        assert_eq!(primeira_diferente, None);
        Ok(())
    }

    fn perft_conferido(posicao: &Posicao, profundidade: u32) -> u64 {
        profundidade.checked_sub(1).map_or(1, |restante| {
            posicao
                .lances_conferidos()
                .into_iter()
                .map(|lance| perft_conferido(&posicao.com_lance(lance), restante))
                .sum()
        })
    }

    // v23 R1: o perft conferido sem jogar bate com os valores conhecidos.
    #[test]
    fn o_perft_conferido_bate_com_os_valores_conhecidos() -> Result<(), Erro> {
        let contagens = [
            perft_conferido(&Posicao::inicial(), 4),
            perft_conferido(&Posicao::de_fen(POSICOES[1])?, 3),
            perft_conferido(&Posicao::de_fen(POSICOES[2])?, 4),
            perft_conferido(&Posicao::de_fen(POSICOES[3])?, 3),
            perft_conferido(&Posicao::de_fen(POSICOES[4])?, 3),
        ];

        assert_eq!(contagens, [197_281, 97_862, 43_238, 9_467, 62_379]);
        Ok(())
    }

    /// A captura como a busca entende: peça no destino, peão na diagonal ou promoção.
    fn captura(posicao: &Posicao, lance: Lance) -> bool {
        crate::conhecimento::capturas::e_captura(posicao, lance)
    }

    // v20 R2: "tem lance legal" rápido responde igual ao das regras (mate e afogamento).
    #[test]
    fn sabe_se_tem_lance_como_as_regras() -> Result<(), Erro> {
        let mates = [
            "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3",
            "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1",
        ];
        let mut posicoes = posicoes()?;
        posicoes.extend(
            mates
                .iter()
                .map(|fen| Posicao::de_fen(fen))
                .collect::<Result<Vec<_>, _>>()?,
        );

        let respostas: Vec<(bool, bool)> = posicoes
            .iter()
            .map(|posicao| (posicao.tem_lance_rapido(), posicao.tem_lance_legal()))
            .collect();

        assert!(
            respostas
                .iter()
                .all(|(rapido, das_regras)| rapido == das_regras)
        );
        assert!(respostas.iter().any(|&(rapido, _)| !rapido));
        Ok(())
    }
}
