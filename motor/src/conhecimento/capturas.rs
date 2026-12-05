//! v7 · As capturas até o fim (o pacote dos três livros, decisão 0015).
//!
//! Fonte: *Xadrez Vitorioso: Estratégias*, cap. 2 p. 20: "esse peão, atacado de três formas,
//! defende-se apenas de duas, o que significa que as brancas ganham". Contar uma troca é
//! seguir as capturas até elas acabarem. Ficha: `docs/ENSINAMENTOS.md`, v7 R11 e R12.
//!
//! Quando os 4 meios-lances acabam, a busca não avalia uma posição no meio de uma troca: segue
//! só as capturas (e promoções). Quem joga pode também parar de capturar, se for melhor para ele.
//! Em xeque, não dá para parar: olha todas as respostas ao xeque.

use crate::conhecimento::ataque_duplo::{Busca, CORTES, Janela, SINAIS, resultado, sem_lance};
use crate::conhecimento::material::valor;
use crate::regras::lance::Lance;
use crate::regras::peca::TipoDePeca;
use crate::regras::posicao::Posicao;
use std::cmp::Reverse;

/// Quem tem a vez escolhe no fim da busca: `[ele, eu]`. Recebe a nota de parar, se puder parar.
type EscolhaNoFim = fn(&Posicao, &[Lance], Busca, Janela, Option<i32>) -> i32;

/// As capturas a olhar, por parar já cortar a poda: `[gerar, nenhuma]`.
const GERAR_CAPTURAS: [fn(&Posicao) -> Vec<Lance>; 2] = [capturas_em_ordem, nenhuma_captura];

/// Quando parar já corta a poda, não há captura a olhar.
fn nenhuma_captura(_posicao: &Posicao) -> Vec<Lance> {
    Vec::new()
}

/// O fim da busca num caso: `[fora do xeque, em xeque]`.
type Caso = fn(&Posicao, Busca, Janela) -> i32;

/// O fim da busca da v7: segue as capturas até elas acabarem (v7 R11).
#[must_use]
pub fn capturas_ate_o_fim(posicao: &Posicao, busca: Busca, janela: Janela) -> i32 {
    const CASOS: [Caso; 2] = [fora_do_xeque, em_xeque];
    CASOS[usize::from(posicao.em_xeque())](posicao, busca, janela)
}

/// Em xeque, não dá para parar: todas as respostas ao xeque; sem nenhuma, é mate.
fn em_xeque(posicao: &Posicao, busca: Busca, janela: Janela) -> i32 {
    Some(posicao.lances_legais())
        .filter(|lances| !lances.is_empty())
        .map_or_else(
            || sem_lance_no_fim(posicao, busca),
            |lances| escolher(posicao, &em_ordem(posicao, lances), busca, janela, None),
        )
}

/// Fora do xeque: parar ou capturar; sem nenhum lance legal, é afogamento. Só as capturas
/// pagam a conferência do xeque (as regras filtram antes).
fn fora_do_xeque(posicao: &Posicao, busca: Busca, janela: Janela) -> i32 {
    Some(posicao)
        .filter(|posicao| posicao.tem_lance_legal())
        .map_or_else(
            || sem_lance_no_fim(posicao, busca),
            |posicao| {
                let parado = (busca.criterio.avaliacao)(posicao, busca.eu);
                // Se parar já corta a poda, as capturas nem precisam ser geradas.
                let corta = [parado <= janela.alfa, parado >= janela.beta]
                    [usize::from(posicao.vez == busca.eu)];
                let capturas = GERAR_CAPTURAS[usize::from(corta)](posicao);
                escolher(posicao, &capturas, busca, janela, Some(parado))
            },
        )
}

/// Quem tem a vez escolhe: ela o maior valor, ele o menor.
fn escolher(
    posicao: &Posicao,
    candidatos: &[Lance],
    busca: Busca,
    janela: Janela,
    parado: Option<i32>,
) -> i32 {
    const ESCOLHAS: [EscolhaNoFim; 2] = [escolha_dele, escolha_minha];
    ESCOLHAS[usize::from(posicao.vez == busca.eu)](posicao, candidatos, busca, janela, parado)
}

/// Sem lance no fim da busca: mate (em xeque) ou afogamento, para quem pensa.
fn sem_lance_no_fim(posicao: &Posicao, busca: Busca) -> i32 {
    SINAIS[usize::from(posicao.vez == busca.eu)]
        * sem_lance(posicao, 0, busca.criterio.valor_do_mate)
}

/// A vez é dela: parar ou a melhor captura, cortando quando passa de `beta`.
fn escolha_minha(
    posicao: &Posicao,
    candidatos: &[Lance],
    busca: Busca,
    janela: Janela,
    parado: Option<i32>,
) -> i32 {
    let inicio = parado.map_or(janela.alfa, |nota| janela.alfa.max(nota));
    let a_olhar = &candidatos[..candidatos.len() * usize::from(inicio < janela.beta)];
    resultado(a_olhar.iter().try_fold(inicio, |alfa, &lance| {
        let filho = capturas_ate_o_fim(&posicao.com_lance(lance), busca, Janela { alfa, ..janela });
        let melhor = alfa.max(filho);
        CORTES[usize::from(melhor >= janela.beta)](melhor)
    }))
}

/// A vez é dele: parar ou a captura pior para ela, cortando quando fica abaixo de `alfa`.
fn escolha_dele(
    posicao: &Posicao,
    candidatos: &[Lance],
    busca: Busca,
    janela: Janela,
    parado: Option<i32>,
) -> i32 {
    let inicio = parado.map_or(janela.beta, |nota| janela.beta.min(nota));
    let a_olhar = &candidatos[..candidatos.len() * usize::from(inicio > janela.alfa)];
    resultado(a_olhar.iter().try_fold(inicio, |beta, &lance| {
        let filho = capturas_ate_o_fim(&posicao.com_lance(lance), busca, Janela { beta, ..janela });
        let pior = beta.min(filho);
        CORTES[usize::from(pior <= janela.alfa)](pior)
    }))
}

/// As capturas da posição, na ordem em que vale a pena olhar: a peça mais valiosa capturada
/// primeiro e, entre elas, a menos valiosa capturando (v7 R12). Só muda a velocidade da poda.
#[must_use]
pub fn capturas_em_ordem(posicao: &Posicao) -> Vec<Lance> {
    em_ordem(
        posicao,
        posicao.lances_legais_que(|lance| e_captura(posicao, lance)),
    )
}

/// A ordem de uma captura: o que ganha (mais primeiro) e com que peça (menos valiosa primeiro).
#[must_use]
pub fn ordem_da_captura(posicao: &Posicao, lance: Lance) -> (Reverse<u32>, u32) {
    let capturada = posicao
        .tabuleiro
        .peca_em(lance.destino)
        .map_or(0, |peca| valor(peca.tipo));
    let promovida = lance.promocao.map_or(0, valor);
    let atacante = posicao
        .tabuleiro
        .peca_em(lance.origem)
        .map_or(0, |peca| valor(peca.tipo));
    (Reverse(capturada + promovida), atacante)
}

/// Os lances na ordem em que vale a pena olhar dentro da busca: as capturas primeiro, a mais
/// valiosa antes. Só muda a velocidade da poda, nunca os valores (v5 R6 e v7 R12).
#[must_use]
pub fn em_ordem(posicao: &Posicao, mut lances: Vec<Lance>) -> Vec<Lance> {
    lances.sort_by_key(|&lance| ordem_da_captura(posicao, lance));
    lances
}

/// A mesma ordem de [`em_ordem`], calculando a ordem de cada lance uma vez só, e não a cada
/// comparação (v23 R2).
#[must_use]
pub fn em_ordem_de_uma_vez(posicao: &Posicao, mut lances: Vec<Lance>) -> Vec<Lance> {
    lances.sort_by_cached_key(|&lance| ordem_da_captura(posicao, lance));
    lances
}

/// O lance captura (inclusive en passant) ou promove?
#[must_use]
pub fn e_captura(posicao: &Posicao, lance: Lance) -> bool {
    let tem_peca_no_destino = posicao.tabuleiro.peca_em(lance.destino).is_some();
    let peao_na_diagonal = posicao
        .tabuleiro
        .peca_em(lance.origem)
        .is_some_and(|peca| peca.tipo == TipoDePeca::Peao)
        & (lance.origem.coluna() != lance.destino.coluna());
    tem_peca_no_destino | peao_na_diagonal | lance.promocao.is_some()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::ataque_duplo::{
        Busca, Criterio, JANELA_TODA, SINAIS, sem_lance, valor_do_lance_com,
    };
    use crate::conhecimento::posicional::nota;
    use crate::regras::cor::Cor;

    type Erro = Box<dyn std::error::Error>;

    const VALOR_DO_MATE: i32 = 100_000;

    const CRITERIO: Criterio = Criterio {
        avaliacao: nota,
        valor_do_mate: VALOR_DO_MATE,
        fim: capturas_ate_o_fim,
    };

    fn no_fim(posicao: &Posicao, eu: Cor) -> i32 {
        let busca = Busca {
            eu,
            criterio: CRITERIO,
        };
        capturas_ate_o_fim(posicao, busca, JANELA_TODA)
    }

    /// As brancas podem capturar o peão de d5 com a dama, mas o peão de e6 recaptura.
    const PEAO_DEFENDIDO: &str = "4k3/8/4p3/3p4/8/8/3Q4/4K3 w - - 0 1";

    // v7 R11: parada, a captura da dama em d5 parece boa; com as capturas até o fim, a recaptura
    // entra na conta, e o melhor é não capturar (a nota fica a de agora).
    #[test]
    fn a_recaptura_depois_do_horizonte_entra_na_conta() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(PEAO_DEFENDIDO)?;
        let depois_da_captura = posicao.com_lance(Lance::de_texto("d2d5")?);

        assert!(nota(&depois_da_captura, Cor::Brancas) > nota(&posicao, Cor::Brancas));
        assert_eq!(no_fim(&posicao, Cor::Brancas), nota(&posicao, Cor::Brancas));
        Ok(())
    }

    // v7 R11: a captura de graça entra na conta; quem joga escolhe entre parar e capturar.
    #[test]
    fn quem_joga_pode_parar_de_capturar() -> Result<(), Erro> {
        let de_graca = Posicao::de_fen("4k3/8/8/3r4/8/8/3Q4/4K3 w - - 0 1")?;
        let depois = de_graca.com_lance(Lance::de_texto("d2d5")?);

        assert_eq!(no_fim(&de_graca, Cor::Brancas), nota(&depois, Cor::Brancas));
        assert!(no_fim(&de_graca, Cor::Brancas) > nota(&de_graca, Cor::Brancas));
        Ok(())
    }

    // v7 R11: sem lance, o mate e o afogamento continuam sendo vistos; em xeque, não dá para
    // parar: as pretas em xeque da dama têm de responder, e a nota vem da resposta.
    #[test]
    fn o_mate_continua_sendo_visto() -> Result<(), Erro> {
        let mate = Posicao::de_fen("7k/6Q1/6K1/8/8/8/8/8 b - - 0 1")?;
        let afogado = Posicao::de_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1")?;
        // O rei preto está em xeque da dama de g7, sem defesa, e só pode capturá-la.
        let em_xeque = Posicao::de_fen("7k/6Q1/8/8/8/8/8/K7 b - - 0 1")?;
        let capturou = em_xeque.com_lance(Lance::de_texto("h8g7")?);

        assert_eq!(no_fim(&mate, Cor::Pretas), -VALOR_DO_MATE);
        assert_eq!(no_fim(&afogado, Cor::Pretas), 0);
        assert_eq!(no_fim(&em_xeque, Cor::Pretas), nota(&capturou, Cor::Pretas));
        Ok(())
    }

    /// As capturas até o fim, sem poda: a referência (v7 R12).
    fn fim_completo(posicao: &Posicao, eu: Cor) -> i32 {
        let sinal = SINAIS[usize::from(posicao.vez == eu)];
        let lances = posicao.lances_legais();
        if lances.is_empty() {
            return sinal * sem_lance(posicao, 0, VALOR_DO_MATE);
        }
        let em_xeque = posicao.em_xeque();
        let parado = (!em_xeque).then(|| sinal * nota(posicao, eu));
        lances
            .into_iter()
            .filter(|&lance| em_xeque || e_captura(posicao, lance))
            .map(|lance| sinal * fim_completo(&posicao.com_lance(lance), eu))
            .chain(parado)
            .max()
            .map_or(0, |melhor| sinal * melhor)
    }

    /// Os 4 meios-lances sem poda, com as capturas até o fim: a referência (v7 R12).
    fn valor_completo(posicao: &Posicao, eu: Cor, restantes: u8) -> i32 {
        if restantes == 0 {
            return fim_completo(posicao, eu);
        }
        let sinal = SINAIS[usize::from(posicao.vez == eu)];
        posicao
            .lances_legais()
            .into_iter()
            .map(|lance| sinal * valor_completo(&posicao.com_lance(lance), eu, restantes - 1))
            .max()
            .map_or_else(
                || sinal * sem_lance(posicao, restantes, VALOR_DO_MATE),
                |melhor| sinal * melhor,
            )
    }

    // v7 R12: com as capturas até o fim, a poda e a ordem das capturas não mudam os valores.
    #[test]
    fn a_poda_nao_muda_a_escolha() -> Result<(), Erro> {
        let posicoes = [
            "4k3/8/4p3/3p4/8/8/3R4/4K3 w - - 0 1",
            "7k/8/6K1/8/8/8/8/Q7 w - - 0 1",
            "4k3/8/8/3r4/2n5/8/3N4/4K3 w - - 0 1",
        ];

        let lidas: Vec<Posicao> = posicoes
            .iter()
            .map(|fen| Posicao::de_fen(fen))
            .collect::<Result<_, _>>()?;
        let iguais = lidas.iter().all(|posicao| {
            posicao.lances_legais().into_iter().all(|lance| {
                valor_do_lance_com(posicao, lance, CRITERIO)
                    == valor_completo(&posicao.com_lance(lance), posicao.vez, 3)
            })
        });

        assert!(iguais);
        Ok(())
    }

    // v7 R12: as capturas são olhadas primeiro pela peça mais valiosa capturada, e, entre
    // elas, pela peça menos valiosa que captura.
    #[test]
    fn as_capturas_mais_valiosas_vem_primeiro() -> Result<(), Erro> {
        // A dama de d2 pode capturar a torre de d5 ou o cavalo de c3; o peão de b2 também
        // pode capturar o cavalo.
        let posicao = Posicao::de_fen("4k3/8/8/3r4/8/2n5/1P1Q4/4K3 w - - 0 1")?;

        let ordem: Vec<String> = capturas_em_ordem(&posicao)
            .iter()
            .map(ToString::to_string)
            .collect();

        assert_eq!(ordem, ["d2d5", "b2c3", "d2c3"]);
        Ok(())
    }
}
