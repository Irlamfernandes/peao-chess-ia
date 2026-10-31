//! v6 · À frente em material, trocar peças.
//!
//! Fonte: *Xadrez Vitorioso: Estratégias*, Seirawan e Silman, cap. 2 p. 26: "Quando estiver numa
//! posição de superioridade material, troque, troque!"; *Táticas* cap. 2 p. 23: "à medida que o
//! número de peças no tabuleiro diminui, aumenta a importância relativa da vantagem material".
//! Ficha: `docs/ENSINAMENTOS.md`, v6.

use crate::conhecimento::ataque_duplo::{
    Criterio, avaliar_parado, comentario_da_sequencia, melhores_lances_com,
};
use crate::conhecimento::desenvolvimento::{descrever_desenvolvimento, que_mais_desenvolvem};
use crate::conhecimento::mate::material_ou_mate;
use crate::conhecimento::material::{pontos, saldo};
use crate::conhecimento::resposta::VALOR_DO_MATE;
use crate::jogador::{Aleatorio, Jogador};
use crate::regras::cor::Cor;
use crate::regras::lance::Lance;
use crate::regras::posicao::Posicao;

/// O máximo de material dos dois lados juntos: 103 pontos cada (oito peões promovidos a dama).
const MATERIAL_MAXIMO: i32 = 206;

/// Quanto vale um ponto de saldo, acima de qualquer diferença de material no tabuleiro: assim o
/// saldo vem sempre primeiro, e o material no tabuleiro só desempata (v6 R1).
pub const ESCALA: i32 = 256;

/// A avaliação da v6: a da v3 com o saldo em primeiro lugar; à frente, menos material no
/// tabuleiro vale mais (v6 R1 e R2).
#[must_use]
pub fn material_com_trocas(posicao: &Posicao, eu: Cor) -> i32 {
    let material_ou_mate = material_ou_mate(posicao, eu);
    let a_frente = usize::from(material_ou_mate > 0);
    material_ou_mate * ESCALA + [0, MATERIAL_MAXIMO - material_no_tabuleiro(posicao)][a_frente]
}

/// O critério da v6: a busca da v5 com a avaliação que prefere as trocas quando está à frente. O
/// mate é escalado junto, para continuar valendo mais que qualquer saldo.
pub const CRITERIO_DA_V6: Criterio = Criterio {
    avaliacao: material_com_trocas,
    valor_do_mate: VALOR_DO_MATE * ESCALA,
    fim: avaliar_parado,
};

/// O aviso do painel, por ela estar ou não à frente em material: `[nada, aviso]` (v6 R5).
const AVISOS_DE_TROCA: [&str; 2] = ["", " · À frente: busco trocas"];

/// A v6: pensa como a v5 e, à frente em material, prefere os caminhos que trocam peças.
#[derive(Debug, Clone)]
pub struct TrocaPecas {
    sorteio: Aleatorio,
}

impl TrocaPecas {
    /// O jogador, com a semente do sorteio entre lances igualmente bons.
    #[must_use]
    pub const fn com_semente(semente: u64) -> Self {
        Self {
            sorteio: Aleatorio::com_semente(semente),
        }
    }
}

impl Jogador for TrocaPecas {
    /// Os lances de maior valor em 4 meios-lances pela avaliação da v6; entre eles, os que mais
    /// desenvolvem; o que ainda empatar é sorteado (v6 R3 e R4).
    fn escolher(&mut self, posicao: &Posicao) -> Option<Lance> {
        let melhores = melhores_lances_com(posicao, CRITERIO_DA_V6);
        self.sorteio
            .sortear_entre(&que_mais_desenvolvem(posicao, melhores))
    }

    /// O comentário da v5 e, se ela estiver à frente em material, `· À frente: busco trocas`
    /// (v6 R5).
    fn comentar(&self, depois: &Posicao) -> Option<String> {
        Some(format!(
            "{} · {}{}",
            comentario_da_sequencia(depois, CRITERIO_DA_V6),
            descrever_desenvolvimento(depois),
            aviso_de_trocas(depois)
        ))
    }
}

/// `· À frente: busco trocas`, se quem acabou de jogar está à frente em material (v6 R5).
#[must_use]
pub fn aviso_de_trocas(depois: &Posicao) -> &'static str {
    let eu = depois.vez.oposta();
    AVISOS_DE_TROCA[usize::from(saldo(&depois.tabuleiro, eu) > 0)]
}

/// Os pontos dos dois lados juntos.
fn material_no_tabuleiro(posicao: &Posicao) -> i32 {
    let total = pontos(&posicao.tabuleiro, Cor::Brancas) + pontos(&posicao.tabuleiro, Cor::Pretas);
    i32::try_from(total).unwrap_or(MATERIAL_MAXIMO)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::ataque_duplo::{CRITERIO_DA_V5, valor_do_lance_com};

    type Erro = Box<dyn std::error::Error>;

    /// Um peão a mais para as brancas, e só os reis além dele: 1 ponto no tabuleiro.
    const PEAO_A_MAIS_E_POUCO_MATERIAL: &str = "4k3/8/8/8/8/8/P7/4K3 b - - 0 1";

    // v6 R1: com o mesmo saldo (+1), menos material no tabuleiro vale mais.
    #[test]
    fn a_frente_menos_material_vale_mais() -> Result<(), Erro> {
        let pouco = Posicao::de_fen(PEAO_A_MAIS_E_POUCO_MATERIAL)?;
        // Uma torre de cada lado e o peão a mais: 11 pontos no tabuleiro.
        let muito = Posicao::de_fen("4k3/3r4/8/8/8/8/P2R4/4K3 b - - 0 1")?;

        assert!(
            material_com_trocas(&pouco, Cor::Brancas) > material_com_trocas(&muito, Cor::Brancas)
        );
        Ok(())
    }

    // v6 R1: um saldo maior vale mais que qualquer saldo menor, com qualquer material.
    #[test]
    fn o_saldo_continua_vindo_primeiro() -> Result<(), Erro> {
        let mais_um = Posicao::de_fen(PEAO_A_MAIS_E_POUCO_MATERIAL)?;
        // Dama e torre de cada lado e dois peões a mais: saldo +2, com 30 pontos no tabuleiro.
        let mais_dois = Posicao::de_fen("3qk2r/8/8/8/8/8/PP6/3QK2R b - - 0 1")?;

        assert!(
            material_com_trocas(&mais_dois, Cor::Brancas)
                > material_com_trocas(&mais_um, Cor::Brancas)
        );
        Ok(())
    }

    // v6 R2: sem vantagem (saldo 0, saldo negativo ou levando mate), é a avaliação da v5.
    #[test]
    fn sem_vantagem_nada_muda() -> Result<(), Erro> {
        let atras = Posicao::de_fen(PEAO_A_MAIS_E_POUCO_MATERIAL)?;
        let levou_mate = Posicao::de_fen("Q6k/8/6K1/8/8/8/8/8 b - - 0 1")?;
        let casos = [
            (Posicao::inicial(), Cor::Brancas),
            (atras, Cor::Pretas),
            (levou_mate, Cor::Pretas),
        ];

        let da_v6: Vec<i32> = casos
            .iter()
            .map(|(posicao, eu)| material_com_trocas(posicao, *eu))
            .collect();
        let da_v5: Vec<i32> = casos
            .iter()
            .map(|(posicao, eu)| material_ou_mate(posicao, *eu) * ESCALA)
            .collect();

        assert_eq!(da_v6, da_v5);
        Ok(())
    }

    type Lances = Result<Vec<Lance>, crate::regras::lance::ErroDeLance>;

    fn lances(textos: &[&str]) -> Lances {
        textos.iter().map(|texto| Lance::de_texto(texto)).collect()
    }

    fn escolhas(fen: &str, sementes: u64) -> Result<Vec<Option<Lance>>, Erro> {
        let posicao = Posicao::de_fen(fen)?;
        Ok((0..sementes)
            .map(|semente| TrocaPecas::com_semente(semente).escolher(&posicao))
            .collect())
    }

    /// Um peão a mais para as brancas; cavalo e torre de cada lado, e as torres se olham na
    /// coluna e, cada uma defendida pelo seu rei.
    const TORRES_SE_OLHANDO: &str = "4k3/3nr3/8/8/8/8/P2NR3/4K3 w - - 0 1";

    // v6 R3: para a v5, a troca das torres (Txe7+ Rxe7) empata com outros 11 lances, porque o
    // saldo fica em +1 em todos; a v6 troca sempre.
    #[test]
    fn com_vantagem_troca_pecas() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(TORRES_SE_OLHANDO)?;
        let troca = Lance::de_texto("e2e7")?;

        let da_v5 = melhores_lances_com(&posicao, CRITERIO_DA_V5);
        let da_v6 = melhores_lances_com(&posicao, CRITERIO_DA_V6);

        assert!(da_v5.contains(&troca));
        assert_eq!(da_v5.len(), 12);
        assert_eq!(da_v6, [troca]);
        assert!(
            escolhas(TORRES_SE_OLHANDO, 10)?
                .iter()
                .all(|escolha| *escolha == Some(troca))
        );
        Ok(())
    }

    // v6 R4: o que a v5 sabe continua valendo.
    #[test]
    fn continua_sabendo_o_que_a_v5_sabia() -> Result<(), Erro> {
        let diagrama_10 = "r3k3/5ppp/5n2/1N6/8/8/5PPP/5RK1 w - - 0 1";
        let diagrama_10_pretas = "r3k3/5ppp/5n2/1N6/8/8/5PPP/5RK1 b - - 0 1";
        let antes_do_mate_do_louco =
            "rnbqkbnr/pppp1ppp/8/4p3/8/5P2/PPPPP1PP/RNBQKBNR w KQkq e6 0 2";
        let saidas_de_cavalo = lances(&["b1a3", "b1c3", "g1f3", "g1h3"])?;
        let h6 = Lance::de_texto("h7h6")?;
        let g4 = Lance::de_texto("g2g4")?;
        let defesas = escolhas(diagrama_10_pretas, 3)?;
        let defendido = Posicao::de_fen(diagrama_10_pretas)?;

        // Aplica o garfo e se defende dele.
        assert_eq!(escolhas(diagrama_10, 1)?, [Some(Lance::de_texto("b5c7")?)]);
        assert!(defesas.iter().all(|escolha| *escolha != Some(h6)));
        assert!(
            defesas
                .iter()
                .flatten()
                .all(|&lance| { valor_do_lance_com(&defendido, lance, CRITERIO_DA_V6) >= 0 })
        );
        // Dá o mate mais próximo; nunca permite o mate do louco; na inicial, sai com um cavalo.
        assert_eq!(
            escolhas("7k/8/6K1/8/8/8/8/Q7 w - - 0 1", 1)?,
            [Some(Lance::de_texto("a1a8")?)]
        );
        assert!(
            escolhas(antes_do_mate_do_louco, 3)?
                .iter()
                .all(|escolha| *escolha != Some(g4))
        );
        assert!(
            (0..3)
                .map(|semente| TrocaPecas::com_semente(semente).escolher(&Posicao::inicial()))
                .all(|escolha| escolha.is_some_and(|lance| saidas_de_cavalo.contains(&lance)))
        );
        Ok(())
    }

    /// A busca completa com a avaliação da v6, sem poda: a referência (v6 R4).
    fn valor_completo(posicao: &Posicao, eu: Cor, restantes: u8) -> i32 {
        if restantes == 0 {
            return material_com_trocas(posicao, eu);
        }
        let sinal = [-1, 1][usize::from(posicao.vez == eu)];
        let sem_lance = -[0, CRITERIO_DA_V6.valor_do_mate + i32::from(restantes)]
            [usize::from(posicao.em_xeque())];
        posicao
            .lances_legais()
            .into_iter()
            .map(|lance| sinal * valor_completo(&posicao.com_lance(lance), eu, restantes - 1))
            .max()
            .map_or(sinal * sem_lance, |melhor| sinal * melhor)
    }

    // v6 R4: com a avaliação da v6, a poda continua dando os mesmos valores da busca completa.
    #[test]
    fn a_poda_nao_muda_a_escolha() -> Result<(), Erro> {
        let posicoes = [
            TORRES_SE_OLHANDO,
            PEAO_A_MAIS_E_POUCO_MATERIAL,
            "4k3/3r4/8/8/8/8/P2R4/4K3 w - - 0 1",
            "7k/8/6K1/8/8/8/8/Q7 w - - 0 1",
        ];

        let lidas: Vec<Posicao> = posicoes
            .iter()
            .map(|fen| Posicao::de_fen(fen))
            .collect::<Result<_, _>>()?;
        let iguais = lidas.iter().all(|posicao| {
            posicao.lances_legais().into_iter().all(|lance| {
                valor_do_lance_com(posicao, lance, CRITERIO_DA_V6)
                    == valor_completo(&posicao.com_lance(lance), posicao.vez, 3)
            })
        });

        assert!(iguais);
        Ok(())
    }

    // v6 R5: à frente em material, o painel avisa que ela busca trocas; sem vantagem, não.
    #[test]
    fn avisa_quando_busca_trocas() -> Result<(), Erro> {
        // As brancas acabaram de jogar e têm um peão a mais.
        let a_frente = Posicao::de_fen(PEAO_A_MAIS_E_POUCO_MATERIAL)?;
        let empatado = Posicao::de_fen("4k3/8/8/8/8/8/8/4K3 b - - 0 1")?;
        let jogador = TrocaPecas::com_semente(1);

        let com_vantagem = jogador.comentar(&a_frente).ok_or("sem comentário")?;
        let sem_vantagem = jogador.comentar(&empatado).ok_or("sem comentário")?;

        assert!(com_vantagem.starts_with("Espero: "), "{com_vantagem}");
        assert!(
            com_vantagem
                .ends_with(" · Desenvolvidas: eu 0 × 0 adversário · À frente: busco trocas"),
            "{com_vantagem}"
        );
        assert!(
            sem_vantagem.ends_with(" · Desenvolvidas: eu 0 × 0 adversário"),
            "{sem_vantagem}"
        );
        Ok(())
    }

    #[test]
    fn sem_lance_legal_nao_joga() -> Result<(), Erro> {
        assert_eq!(escolhas("7k/6Q1/6K1/8/8/8/8/8 b - - 0 1", 1)?, [None]);
        Ok(())
    }
}
