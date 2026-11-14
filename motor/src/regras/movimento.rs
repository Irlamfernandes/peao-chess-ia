//! Como cada peça se move e que casas ela ataca (sem olhar se o próprio rei fica em xeque).

use std::iter;

use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::mapas::{
    self, ataques_do_peao, ataques_em_linha, ataques_na_diagonal, casas_pela_distancia,
    passos_do_rei, saltos_do_cavalo,
};
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// Um passo de (colunas, fileiras) que a peça repete.
type Direcao = mapas::Direcao;

/// Peças que deslizam podem atravessar o tabuleiro inteiro: no máximo 7 casas.
const LONGE: usize = 7;
/// Rei e cavalo dão um único passo.
const PERTO: usize = 1;

const ORTOGONAIS: [Direcao; 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];
const DIAGONAIS: [Direcao; 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
const TODAS_AS_DIRECOES: [Direcao; 8] = [
    (0, 1),
    (0, -1),
    (1, 0),
    (-1, 0),
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
];
const SALTOS_DO_CAVALO: [Direcao; 8] = [
    (1, 2),
    (2, 1),
    (2, -1),
    (1, -2),
    (-1, -2),
    (-2, -1),
    (-2, 1),
    (-1, 2),
];

/// Para que lado o peão avança, por índice da cor: as brancas sobem, as pretas descem.
pub(crate) const AVANCO_DO_PEAO: [i8; 2] = [1, -1];
/// Onde o peão se promove, por índice da cor: fileira 8 para as brancas, fileira 1 para as pretas.
pub(crate) const FILEIRA_DE_PROMOCAO: [u8; 2] = [7, 0];
/// De que fileira o peão pode avançar duas casas, por índice da cor.
const FILEIRA_INICIAL_DO_PEAO: [u8; 2] = [1, 6];

/// As direções em que a peça anda e quantas vezes pode repetir cada uma.
struct Movimento {
    direcoes: &'static [Direcao],
    alcance: usize,
}

/// Tabela de despacho: tipo de peça → movimento, na ordem de [`TipoDePeca::TODOS`].
/// O peão não está aqui de verdade: ele tem regras próprias em [`destinos_do_peao`].
const MOVIMENTOS: [Movimento; 6] = [
    Movimento {
        direcoes: &TODAS_AS_DIRECOES,
        alcance: PERTO,
    },
    Movimento {
        direcoes: &TODAS_AS_DIRECOES,
        alcance: LONGE,
    },
    Movimento {
        direcoes: &ORTOGONAIS,
        alcance: LONGE,
    },
    Movimento {
        direcoes: &DIAGONAIS,
        alcance: LONGE,
    },
    Movimento {
        direcoes: &SALTOS_DO_CAVALO,
        alcance: PERTO,
    },
    Movimento {
        direcoes: &[],
        alcance: 0,
    },
];

/// Gera os destinos de uma peça a partir da sua casa.
type Gerador = fn(&Posicao, Casa, Peca) -> Vec<Casa>;

/// Tabela de despacho: tipo de peça → gerador de destinos, na ordem de [`TipoDePeca::TODOS`].
const GERADORES: [Gerador; 6] = [
    destinos_comuns,
    destinos_comuns,
    destinos_comuns,
    destinos_comuns,
    destinos_comuns,
    destinos_do_peao,
];

/// As casas para onde a peça pode ir, sem olhar se o próprio rei fica em xeque (lances pseudolegais).
pub(crate) fn destinos(posicao: &Posicao, origem: Casa, peca: Peca) -> Vec<Casa> {
    GERADORES[peca.tipo.indice()](posicao, origem, peca)
}

/// A casa é atacada por alguma peça da cor `atacante`?
#[must_use]
pub fn casa_atacada(tabuleiro: &Tabuleiro, casa: Casa, atacante: Cor) -> bool {
    // Olha a partir da casa, ao contrário: se uma torre na linha reta seria
    // alcançada a partir daqui, ela também alcança esta casa.
    let dele = |tipo| tabuleiro.mapa(Peca::nova(tipo, atacante));
    let ocupadas = tabuleiro.ocupadas();
    let ataques = (saltos_do_cavalo(casa) & dele(TipoDePeca::Cavalo))
        | (passos_do_rei(casa) & dele(TipoDePeca::Rei))
        | (ataques_do_peao(atacante.oposta(), casa) & dele(TipoDePeca::Peao))
        | (ataques_em_linha(casa, ocupadas) & (dele(TipoDePeca::Torre) | dele(TipoDePeca::Dama)))
        | (ataques_na_diagonal(casa, ocupadas)
            & (dele(TipoDePeca::Bispo) | dele(TipoDePeca::Dama)));
    ataques != 0
}

/// Rei, dama, torre, bispo e cavalo: as casas alcançadas, menos as das próprias peças.
fn destinos_comuns(posicao: &Posicao, origem: Casa, peca: Peca) -> Vec<Casa> {
    let movimento = &MOVIMENTOS[peca.tipo.indice()];
    alcancadas(
        &posicao.tabuleiro,
        origem,
        movimento.direcoes,
        movimento.alcance,
    )
    .filter(|casa| {
        posicao
            .tabuleiro
            .peca_em(*casa)
            .is_none_or(|outra| outra.cor != peca.cor)
    })
    .collect()
}

/// O peão avança uma casa (ou duas, da fileira inicial) se estiver livre, e captura na diagonal.
fn destinos_do_peao(posicao: &Posicao, origem: Casa, peca: Peca) -> Vec<Casa> {
    let cor = peca.cor.indice();
    let frente = AVANCO_DO_PEAO[cor];
    let vazia = |casa: &Casa| posicao.tabuleiro.peca_em(*casa).is_none();
    let um_passo = origem.deslocada(0, frente).filter(vazia);
    let dois_passos = um_passo
        .filter(|_| origem.fileira() == FILEIRA_INICIAL_DO_PEAO[cor])
        .and_then(|_| origem.deslocada(0, 2 * frente))
        .filter(vazia);
    let capturas = [-1, 1]
        .into_iter()
        .filter_map(|colunas| origem.deslocada(colunas, frente))
        .filter(|casa| pode_capturar_com_peao(posicao, *casa, peca.cor));
    um_passo
        .into_iter()
        .chain(dois_passos)
        .chain(capturas)
        .collect()
}

/// Na diagonal o peão captura uma peça adversária, ou captura en passant na casa marcada.
fn pode_capturar_com_peao(posicao: &Posicao, casa: Casa, cor: Cor) -> bool {
    let adversaria = posicao
        .tabuleiro
        .peca_em(casa)
        .is_some_and(|outra| outra.cor != cor);
    adversaria || posicao.en_passant == Some(casa)
}

/// Todas as casas alcançadas a partir da origem, em cada direção.
fn alcancadas<'a>(
    tabuleiro: &'a Tabuleiro,
    origem: Casa,
    direcoes: &'a [Direcao],
    alcance: usize,
) -> impl Iterator<Item = Casa> + 'a {
    direcoes
        .iter()
        .flat_map(move |&direcao| raio(tabuleiro, origem, direcao, alcance))
}

/// As casas numa direção até a primeira ocupada (inclusive) ou a borda, da mais perto à mais
/// longe. As peças longas usam os mapas de bits; o cavalo e o rei dão um passo só.
fn raio(
    tabuleiro: &Tabuleiro,
    origem: Casa,
    direcao: Direcao,
    alcance: usize,
) -> Box<dyn Iterator<Item = Casa> + '_> {
    const RAIOS: [Raio; 2] = [raio_casa_a_casa, raio_pelos_mapas];
    RAIOS[usize::from(alcance == LONGE)](tabuleiro, origem, direcao, alcance)
}

/// Como andar o raio de uma direção.
type Raio = for<'a> fn(&'a Tabuleiro, Casa, Direcao, usize) -> Box<dyn Iterator<Item = Casa> + 'a>;

/// O raio das peças longas, pelos mapas de bits.
fn raio_pelos_mapas(
    tabuleiro: &Tabuleiro,
    origem: Casa,
    direcao: Direcao,
    _alcance: usize,
) -> Box<dyn Iterator<Item = Casa> + '_> {
    let mapa = mapas::raio(origem, direcao, tabuleiro.ocupadas());
    Box::new(casas_pela_distancia(mapa, direcao))
}

/// O raio andando casa a casa.
fn raio_casa_a_casa(
    tabuleiro: &Tabuleiro,
    origem: Casa,
    (colunas, fileiras): Direcao,
    alcance: usize,
) -> Box<dyn Iterator<Item = Casa> + '_> {
    let mut bateu = false;
    let casas = iter::successors(origem.deslocada(colunas, fileiras), move |casa| {
        casa.deslocada(colunas, fileiras)
    })
    .take(alcance)
    .take_while(move |casa| {
        let continua = !bateu;
        bateu = tabuleiro.peca_em(*casa).is_some();
        continua
    });
    Box::new(casas)
}

#[cfg(test)]
mod testes {
    // Os raios pelos mapas de bits dão as mesmas casas, na mesma ordem, que andar casa a casa:
    // assim os lances saem na mesma ordem e as versões antigas jogam igual.
    #[test]
    fn os_raios_pelos_mapas_sao_os_mesmos_de_casa_a_casa() -> Resultado {
        let posicoes = [
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
        ];
        for fen in posicoes {
            let tabuleiro = Posicao::de_fen(fen)?.tabuleiro;
            for origem in Casa::todas() {
                for direcao in TODAS_AS_DIRECOES {
                    let pelos_mapas: Vec<_> =
                        raio_pelos_mapas(&tabuleiro, origem, direcao, LONGE).collect();
                    let casa_a_casa: Vec<_> =
                        raio_casa_a_casa(&tabuleiro, origem, direcao, LONGE).collect();
                    assert_eq!(pelos_mapas, casa_a_casa, "{fen} {origem} {direcao:?}");
                }
            }
        }
        Ok(())
    }

    use super::*;

    type Resultado = Result<(), Box<dyn std::error::Error>>;

    /// Os destinos da peça na casa, em ordem alfabética (o FEN só traz as peças; o resto é neutro).
    fn destinos_em(
        pecas: &str,
        en_passant: &str,
        nome: &str,
    ) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let posicao = Posicao::de_fen(&format!("{pecas} w - {en_passant} 0 1"))?;
        let origem = Casa::de_texto(nome)?;
        let peca = posicao.tabuleiro.peca_em(origem).ok_or("casa vazia")?;
        let mut nomes: Vec<String> = destinos(&posicao, origem, peca)
            .iter()
            .map(ToString::to_string)
            .collect();
        nomes.sort();
        Ok(nomes)
    }

    const INICIAL: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";

    #[test]
    fn o_cavalo_salta_em_l_por_cima_das_pecas() -> Resultado {
        assert_eq!(destinos_em(INICIAL, "-", "b1")?, ["a3", "c3"]);
        assert_eq!(destinos_em("8/8/8/8/3N4/8/8/8", "-", "d4")?.len(), 8);
        Ok(())
    }

    #[test]
    fn o_rei_anda_uma_casa_e_nao_vai_para_cima_das_proprias_pecas() -> Resultado {
        assert_eq!(destinos_em(INICIAL, "-", "e1")?, Vec::<String>::new());
        assert_eq!(
            destinos_em("8/8/8/8/8/8/8/K7", "-", "a1")?,
            ["a2", "b1", "b2"]
        );
        Ok(())
    }

    #[test]
    fn a_torre_desliza_ate_bloquear_e_pode_capturar_a_peca_adversaria() -> Resultado {
        assert_eq!(destinos_em("8/8/8/8/8/8/8/R7", "-", "a1")?.len(), 14);
        assert_eq!(
            destinos_em("8/8/8/p7/8/8/8/R6P", "-", "a1")?,
            ["a2", "a3", "a4", "a5", "b1", "c1", "d1", "e1", "f1", "g1"]
        );
        Ok(())
    }

    #[test]
    fn o_bispo_e_a_dama_deslizam_nas_suas_direcoes() -> Resultado {
        assert_eq!(destinos_em(INICIAL, "-", "c1")?, Vec::<String>::new());
        assert_eq!(destinos_em("8/8/8/8/3B4/8/8/8", "-", "d4")?.len(), 13);
        assert_eq!(destinos_em("8/8/8/8/3Q4/8/8/8", "-", "d4")?.len(), 27);
        Ok(())
    }

    #[test]
    fn o_peao_avanca_uma_ou_duas_casas_a_partir_da_fileira_inicial() -> Resultado {
        assert_eq!(destinos_em(INICIAL, "-", "e2")?, ["e3", "e4"]);
        assert_eq!(destinos_em("8/8/8/8/8/4P3/8/8", "-", "e3")?, ["e4"]);
        Ok(())
    }

    #[test]
    fn o_peao_nao_avanca_sobre_pecas() -> Resultado {
        assert_eq!(
            destinos_em("8/8/8/8/8/4n3/4P3/8", "-", "e2")?,
            Vec::<String>::new()
        );
        assert_eq!(destinos_em("8/8/8/8/4n3/8/4P3/8", "-", "e2")?, ["e3"]);
        Ok(())
    }

    #[test]
    fn o_peao_captura_na_diagonal_so_pecas_adversarias() -> Resultado {
        assert_eq!(
            destinos_em("8/8/8/3p1P2/4P3/8/8/8", "-", "e4")?,
            ["d5", "e5"]
        );
        Ok(())
    }

    #[test]
    fn o_peao_preto_anda_para_baixo() -> Resultado {
        assert_eq!(
            destinos_em("rnbqkbnr/pppppppp/8/8/8/8/8/8", "-", "e7")?,
            ["e5", "e6"]
        );
        Ok(())
    }

    #[test]
    fn o_peao_captura_en_passant() -> Resultado {
        assert_eq!(destinos_em("8/8/8/3pP3/8/8/8/8", "d6", "e5")?, ["d6", "e6"]);
        Ok(())
    }

    fn atacada(pecas: &str, nome: &str, atacante: Cor) -> Result<bool, Box<dyn std::error::Error>> {
        let tabuleiro = Tabuleiro::de_fen(pecas)?;
        Ok(casa_atacada(&tabuleiro, Casa::de_texto(nome)?, atacante))
    }

    #[test]
    fn na_posicao_inicial_as_brancas_atacam_a_terceira_fileira() -> Resultado {
        assert!(atacada(INICIAL, "e3", Cor::Brancas)?);
        assert!(atacada(INICIAL, "f3", Cor::Brancas)?);
        assert!(!atacada(INICIAL, "e4", Cor::Brancas)?);
        assert!(atacada(INICIAL, "e6", Cor::Pretas)?);
        Ok(())
    }

    #[test]
    fn pecas_que_deslizam_nao_atacam_atraves_de_outra_peca() -> Resultado {
        assert!(atacada("8/8/8/8/8/8/8/R1p5", "b1", Cor::Brancas)?);
        assert!(atacada("8/8/8/8/8/8/8/R1p5", "c1", Cor::Brancas)?);
        assert!(!atacada("8/8/8/8/8/8/8/R1p5", "d1", Cor::Brancas)?);
        assert!(atacada("8/8/8/8/8/8/8/b7", "h8", Cor::Pretas)?);
        Ok(())
    }

    #[test]
    fn o_peao_ataca_so_na_diagonal_para_a_frente() -> Resultado {
        assert!(atacada("8/8/8/3p4/8/8/8/8", "c4", Cor::Pretas)?);
        assert!(atacada("8/8/8/3p4/8/8/8/8", "e4", Cor::Pretas)?);
        assert!(!atacada("8/8/8/3p4/8/8/8/8", "d4", Cor::Pretas)?);
        assert!(!atacada("8/8/8/3p4/8/8/8/8", "c6", Cor::Pretas)?);
        Ok(())
    }

    #[test]
    fn o_rei_e_o_cavalo_atacam_as_casas_do_seu_movimento() -> Resultado {
        assert!(atacada("8/8/8/8/8/8/8/K7", "b2", Cor::Brancas)?);
        assert!(!atacada("8/8/8/8/8/8/8/K7", "c3", Cor::Brancas)?);
        assert!(atacada("8/8/8/8/8/8/8/N7", "b3", Cor::Brancas)?);
        assert!(!atacada("8/8/8/8/8/8/8/N7", "b3", Cor::Pretas)?);
        Ok(())
    }
}
