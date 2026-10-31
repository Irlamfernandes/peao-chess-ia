//! v4 · Desenvolver as peças.
//!
//! Fonte: *Xadrez Vitorioso: Estratégias*, Seirawan e Silman, cap. 2 p. 16: desenvolvimento é o
//! "processo de mover as peças de suas posições iniciais para posições novas e mais eficazes";
//! "Seja paciente e desenvolva suas forças!" Ficha: `docs/ENSINAMENTOS.md`, v4.

use crate::conhecimento::mate::material_ou_mate;
use crate::conhecimento::resposta::{comentario_da_resposta, melhores_lances};
use crate::jogador::{Aleatorio, Jogador};
use crate::regras::cor::Cor;
use crate::regras::lance::Lance;
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// A v4: pensa como a v3 e, entre os lances igualmente bons, desenvolve as peças.
#[derive(Debug, Clone)]
pub struct DesenvolveAsPecas {
    sorteio: Aleatorio,
}

impl DesenvolveAsPecas {
    /// O jogador, com a semente do sorteio entre lances igualmente bons.
    #[must_use]
    pub const fn com_semente(semente: u64) -> Self {
        Self {
            sorteio: Aleatorio::com_semente(semente),
        }
    }
}

impl Jogador for DesenvolveAsPecas {
    /// O material e o mate primeiro (como a v3); entre os melhores, os que deixam mais peças
    /// desenvolvidas; o que ainda empatar é sorteado (v4 R2 e R3).
    fn escolher(&mut self, posicao: &Posicao) -> Option<Lance> {
        let melhores = melhores_lances(posicao, material_ou_mate);
        self.sorteio
            .sortear_entre(&que_mais_desenvolvem(posicao, melhores))
    }

    /// O comentário da v3 e `· Desenvolvidas: eu 1 × 0 adversário` depois do lance (v4 R4).
    fn comentar(&self, depois: &Posicao) -> Option<String> {
        Some(format!(
            "{} · {}",
            comentario_da_resposta(depois, material_ou_mate),
            descrever_desenvolvimento(depois)
        ))
    }
}

/// Dos lances dados, os que deixam mais peças de quem tem a vez desenvolvidas (v4 R2).
#[must_use]
pub fn que_mais_desenvolvem(posicao: &Posicao, lances: Vec<Lance>) -> Vec<Lance> {
    let mais = lances
        .iter()
        .map(|&lance| desenvolvidas_depois(posicao, lance))
        .max();
    lances
        .into_iter()
        .filter(|&lance| Some(desenvolvidas_depois(posicao, lance)) == mais)
        .collect()
}

/// `Desenvolvidas: eu 1 × 0 adversário`, do ponto de vista de quem acabou de jogar (v4 R4).
#[must_use]
pub fn descrever_desenvolvimento(depois: &Posicao) -> String {
    let eu = depois.vez.oposta();
    format!(
        "Desenvolvidas: eu {} × {} adversário",
        desenvolvidas(&depois.tabuleiro, eu),
        desenvolvidas(&depois.tabuleiro, eu.oposta()),
    )
}

/// Quantas peças de quem tem a vez ficam desenvolvidas depois do lance.
fn desenvolvidas_depois(posicao: &Posicao, lance: Lance) -> usize {
    desenvolvidas(&posicao.com_lance(lance).tabuleiro, posicao.vez)
}

/// Peões e o rei não contam: o livro fala de "peças" e trata o rei à parte (v4 R1).
fn conta_no_desenvolvimento(peca: Peca) -> bool {
    !matches!(peca.tipo, TipoDePeca::Peao | TipoDePeca::Rei)
}

/// Quantas peças da cor saíram das casas onde começaram (v4 R1).
///
/// Uma peça segue em casa se a posição inicial tem uma peça igual na mesma casa: assim, um
/// cavalo branco que vai de b1 para g1 continua sem contar.
#[must_use]
pub fn desenvolvidas(tabuleiro: &Tabuleiro, cor: Cor) -> usize {
    let inicial = Tabuleiro::inicial();
    tabuleiro
        .pecas()
        .filter(|&(_, peca)| peca.cor == cor)
        .filter(|&(_, peca)| conta_no_desenvolvimento(peca))
        .filter(|&(casa, peca)| inicial.peca_em(casa) != Some(peca))
        .count()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::fen::ErroDeFen;

    // v4 R1: na posição inicial, nenhuma peça saiu de casa.
    #[test]
    fn na_posicao_inicial_nenhuma_peca_esta_desenvolvida() {
        let inicial = Tabuleiro::inicial();

        assert_eq!(desenvolvidas(&inicial, Cor::Brancas), 0);
        assert_eq!(desenvolvidas(&inicial, Cor::Pretas), 0);
    }

    // v4 R1: depois de 1.Cf3, as brancas têm uma peça desenvolvida; um cavalo em g1 não conta.
    #[test]
    fn a_peca_que_sai_de_casa_esta_desenvolvida() -> Result<(), ErroDeFen> {
        let depois_de_cf3 = Tabuleiro::de_fen("rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R")?;
        // A dama em d4, as torres em a3 e h3; o cavalo de b1 foi para g1 (outra casa de cavalo).
        let varias = Tabuleiro::de_fen("rnbqkbnr/pppppppp/8/8/3Q4/R6R/PPPPPPPP/2B1KBN1")?;

        assert_eq!(desenvolvidas(&depois_de_cf3, Cor::Brancas), 1);
        assert_eq!(desenvolvidas(&depois_de_cf3, Cor::Pretas), 0);
        assert_eq!(desenvolvidas(&varias, Cor::Brancas), 3);
        Ok(())
    }

    // v4 R1: peões e o rei não contam, mesmo fora de casa.
    #[test]
    fn peoes_e_rei_nao_contam() -> Result<(), ErroDeFen> {
        let rei_e_peoes_fora =
            Tabuleiro::de_fen("rnbqkbnr/pppppppp/8/8/4P3/4K3/PPPP1PPP/RNBQ1BNR")?;

        assert_eq!(desenvolvidas(&rei_e_peoes_fora, Cor::Brancas), 0);
        Ok(())
    }

    type Erro = Box<dyn std::error::Error>;

    fn lances(textos: &[&str]) -> Result<Vec<Lance>, Erro> {
        Ok(textos
            .iter()
            .map(|texto| Lance::de_texto(texto))
            .collect::<Result<_, _>>()?)
    }

    fn escolhas(posicao: &Posicao) -> Vec<Option<Lance>> {
        (0..40)
            .map(|semente| DesenvolveAsPecas::com_semente(semente).escolher(posicao))
            .collect()
    }

    // v4 R2, exemplo 1: na posição inicial, só os cavalos desenvolvem, e nenhum perde material.
    #[test]
    fn na_posicao_inicial_sai_com_um_cavalo() -> Result<(), Erro> {
        let saidas_de_cavalo = lances(&["b1a3", "b1c3", "g1f3", "g1h3"])?;

        let escolhidos = escolhas(&Posicao::inicial());

        assert!(
            escolhidos
                .iter()
                .all(|escolha| escolha.is_some_and(|lance| saidas_de_cavalo.contains(&lance)))
        );
        Ok(())
    }

    // v4 R2, exemplo 2: os peões de b4 e g4 atacam as quatro casas dos cavalos; ela joga um
    // lance de peão seguro em vez de entregar o cavalo.
    #[test]
    fn nao_desenvolve_se_isso_custa_material() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("4k3/8/8/8/1p4p1/8/PPPPPPPP/RNBQKBNR w - - 0 1")?;
        let seguros = lances(&["b2b3", "d2d3", "d2d4", "e2e3", "e2e4", "g2g3"])?;

        let escolhidos = escolhas(&posicao);

        assert!(
            escolhidos
                .iter()
                .all(|escolha| escolha.is_some_and(|lance| seguros.contains(&lance)))
        );
        Ok(())
    }

    // v4 R3: o que a v3 sabe continua valendo.
    #[test]
    fn continua_sabendo_o_que_a_v3_sabia() -> Result<(), Erro> {
        // Nunca permite o mate do louco.
        let antes_do_mate =
            Posicao::de_fen("rnbqkbnr/pppp1ppp/8/4p3/8/5P2/PPPPP1PP/RNBQKBNR w KQkq e6 0 2")?;
        let g4 = Lance::de_texto("g2g4")?;
        // Captura o que está de graça; dá o mate quando pode; não captura o peão defendido.
        let de_graca = Posicao::de_fen("4k3/8/8/3r4/8/8/3Q4/4K3 w - - 0 1")?;
        let mate = Posicao::de_fen("7k/8/6K1/8/8/8/8/Q7 w - - 0 1")?;
        let defendido = Posicao::de_fen("4k3/8/4p3/3p4/8/8/3Q4/4K3 w - - 0 1")?;
        let mut jogador = DesenvolveAsPecas::com_semente(1);

        assert!(
            escolhas(&antes_do_mate)
                .iter()
                .all(|escolha| *escolha != Some(g4))
        );
        assert_eq!(jogador.escolher(&de_graca), Some(Lance::de_texto("d2d5")?));
        assert_eq!(jogador.escolher(&mate), Some(Lance::de_texto("a1a8")?));
        assert_ne!(jogador.escolher(&defendido), Some(Lance::de_texto("d2d5")?));
        Ok(())
    }

    // v4 R4: o painel mostra as peças desenvolvidas de cada lado, depois do comentário da v3.
    #[test]
    fn comenta_as_pecas_desenvolvidas() -> Result<(), Erro> {
        // As brancas acabaram de jogar 1.Cf3; a resposta prevista é a primeira das que empatam.
        let depois_de_cf3 =
            Posicao::de_fen("rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R b KQkq - 1 1")?;
        let mate = Posicao::de_fen("Q6k/8/6K1/8/8/8/8/8 b - - 0 1")?;
        let jogador = DesenvolveAsPecas::com_semente(1);

        let comentario = jogador.comentar(&depois_de_cf3).ok_or("sem comentário")?;

        assert!(comentario.starts_with("Espero: "));
        assert!(comentario.ends_with(
            " · Material: eu 39 × 39 adversário (saldo 0) · Desenvolvidas: eu 1 × 0 adversário"
        ));
        assert_eq!(
            jogador.comentar(&mate),
            Some(
                "Xeque-mate: o adversário não tem resposta · Desenvolvidas: eu 1 × 0 adversário"
                    .to_owned()
            )
        );
        Ok(())
    }

    #[test]
    fn sem_lance_legal_nao_joga() -> Result<(), Erro> {
        let mate = Posicao::de_fen("7k/6Q1/6K1/8/8/8/8/8 b - - 0 1")?;

        assert_eq!(DesenvolveAsPecas::com_semente(1).escolher(&mate), None);
        Ok(())
    }
}
