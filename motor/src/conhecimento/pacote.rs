//! v7 · O pacote dos três livros (decisão 0015): a busca da v5 com a nota da posição inteira
//! (`posicional.rs`) e as capturas até o fim (`capturas.rs`). Ficha: `docs/ENSINAMENTOS.md`, v7.

use crate::conhecimento::ataque_duplo::{
    Criterio, comentario_da_sequencia, melhores_lances_com, valor_da_sequencia,
};
use crate::conhecimento::capturas::capturas_ate_o_fim;
use crate::conhecimento::desenvolvimento::{descrever_desenvolvimento, que_mais_desenvolvem};
use crate::conhecimento::posicional::nota;
use crate::conhecimento::trocas::aviso_de_trocas;
use crate::jogador::{Aleatorio, Jogador};
use crate::regras::lance::Lance;
use crate::regras::posicao::Posicao;

/// Quanto vale dar mate na v7, em centipeões: acima de qualquer nota possível.
pub const VALOR_DO_MATE: i32 = 100_000;

/// Abaixo disso, mas perto do mate, ainda é mate (o mate mais próximo vale um pouco mais).
pub const PERTO_DO_MATE: i32 = VALOR_DO_MATE - 1_000;

/// O critério da v7: a nota da posição inteira e as capturas até o fim (v7 R1 a R12).
pub const CRITERIO_DA_V7: Criterio = Criterio {
    avaliacao: nota,
    valor_do_mate: VALOR_DO_MATE,
    fim: capturas_ate_o_fim,
};

/// Como escrever a nota: `[em peões, mate]`.
const ESCRITAS: [fn(i32) -> String; 2] = [em_peoes, mate];

/// O sinal da nota, por `signum + 1`: `[negativa, zero, positiva]`.
const SINAIS_DA_NOTA: [&str; 3] = ["-", "", "+"];

/// O mate, por `signum + 1` (nunca zero): `[contra, -, a favor]`.
const MATES: [&str; 3] = ["mate contra", "", "mate a favor"];

/// A v7: o que os três livros ensinam, de uma vez (decisão 0015).
#[derive(Debug, Clone)]
pub struct EstudouOsLivros {
    sorteio: Aleatorio,
}

impl EstudouOsLivros {
    /// O jogador, com a semente do sorteio entre lances igualmente bons.
    #[must_use]
    pub const fn com_semente(semente: u64) -> Self {
        Self {
            sorteio: Aleatorio::com_semente(semente),
        }
    }
}

impl Jogador for EstudouOsLivros {
    /// Os lances de maior nota em 4 meios-lances e capturas até o fim; entre eles, os que mais
    /// desenvolvem; o que ainda empatar é sorteado (v7 R13 e R14).
    fn escolher(&mut self, posicao: &Posicao) -> Option<Lance> {
        let melhores = melhores_lances_com(posicao, CRITERIO_DA_V7);
        self.sorteio
            .sortear_entre(&que_mais_desenvolvem(posicao, melhores))
    }

    /// O comentário da v6 e a nota da posição no fim da sequência prevista (v7 R15).
    fn comentar(&self, depois: &Posicao) -> Option<String> {
        Some(format!(
            "{} · {}{} · {}",
            comentario_da_sequencia(depois, CRITERIO_DA_V7),
            descrever_desenvolvimento(depois),
            aviso_de_trocas(depois),
            nota_escrita(valor_da_sequencia(depois, CRITERIO_DA_V7))
        ))
    }
}

/// `Nota: +0,35` em peões, ou `Nota: mate a favor` / `Nota: mate contra` (v7 R15).
#[must_use]
pub fn nota_escrita(centipeoes: i32) -> String {
    format!(
        "Nota: {}",
        ESCRITAS[usize::from(centipeoes.abs() >= PERTO_DO_MATE)](centipeoes)
    )
}

/// `+0,35`: o sinal, os peões e os centésimos.
fn em_peoes(centipeoes: i32) -> String {
    let sinal = SINAIS_DA_NOTA[sinal_como_indice(centipeoes)];
    let absoluto = centipeoes.unsigned_abs();
    format!("{sinal}{},{:02}", absoluto / 100, absoluto % 100)
}

/// `mate a favor` ou `mate contra`.
fn mate(centipeoes: i32) -> String {
    MATES[sinal_como_indice(centipeoes)].to_owned()
}

/// O sinal como índice de tabela: negativo 0, zero 1, positivo 2.
fn sinal_como_indice(centipeoes: i32) -> usize {
    usize::try_from(centipeoes.signum() + 1).unwrap_or_default()
}

#[cfg(test)]
mod testes {
    use super::*;

    type Erro = Box<dyn std::error::Error>;

    fn escolhas(fen: &str, sementes: u64) -> Result<Vec<Option<Lance>>, Erro> {
        let posicao = Posicao::de_fen(fen)?;
        Ok((0..sementes)
            .map(|semente| EstudouOsLivros::com_semente(semente).escolher(&posicao))
            .collect())
    }

    fn lance(texto: &str) -> Result<Lance, Erro> {
        Ok(Lance::de_texto(texto)?)
    }

    // v7 R13: o que a v6 sabia continua valendo.
    #[test]
    fn continua_sabendo_o_que_a_v6_sabia() -> Result<(), Erro> {
        let diagrama_10 = "r3k3/5ppp/5n2/1N6/8/8/5PPP/5RK1 w - - 0 1";
        let diagrama_10_pretas = "r3k3/5ppp/5n2/1N6/8/8/5PPP/5RK1 b - - 0 1";
        let antes_do_mate_do_louco =
            "rnbqkbnr/pppp1ppp/8/4p3/8/5P2/PPPPP1PP/RNBQKBNR w KQkq e6 0 2";
        let mate_em_um = "7k/8/6K1/8/8/8/8/Q7 w - - 0 1";

        // Aplica o garfo e não deixa o garfo acontecer.
        assert_eq!(escolhas(diagrama_10, 1)?, [Some(lance("b5c7")?)]);
        assert_ne!(escolhas(diagrama_10_pretas, 1)?, [Some(lance("h7h6")?)]);
        // Dá o mate mais próximo e nunca permite o mate do louco.
        assert_eq!(escolhas(mate_em_um, 1)?, [Some(lance("a1a8")?)]);
        assert_ne!(escolhas(antes_do_mate_do_louco, 1)?, [Some(lance("g2g4")?)]);
        Ok(())
    }

    // v7 R14: depois de 1.Cf3 Cf6, não repete os lances sem plano da partida da v6.
    #[test]
    fn nao_repete_os_lances_sem_plano_da_v6() -> Result<(), Erro> {
        let depois_de_cf3_cf6 = "rnbqkb1r/pppppppp/5n2/8/8/5N2/PPPPPPPP/RNBQKB1R w KQkq - 2 2";
        let sem_plano = [lance("b1a3")?, lance("h1g1")?];

        let escolhidos = escolhas(depois_de_cf3_cf6, 1)?;

        assert!(
            escolhidos
                .iter()
                .all(|escolha| escolha.is_some_and(|lance| !sem_plano.contains(&lance)))
        );
        Ok(())
    }

    /// A abertura italiana, com o caminho livre para o roque das brancas.
    const ITALIANA: &str = "r1bqk2r/pppp1ppp/2n2n2/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4";

    // v7 R14: na abertura italiana, o roque está no plano dela: ou roca agora, ou a sequência
    // prevista tem o roque no lance seguinte (em 4 meios-lances, as duas ordens valem o mesmo).
    #[test]
    fn faz_o_roque_na_abertura() -> Result<(), Erro> {
        let italiana = Posicao::de_fen(ITALIANA)?;
        let mut jogador = EstudouOsLivros::com_semente(1);

        let escolhido = jogador.escolher(&italiana).ok_or("sem lance")?;
        let plano = jogador
            .comentar(&italiana.com_lance(escolhido))
            .ok_or("sem comentário")?;

        let roca_agora = escolhido == lance("e1g1")?;
        let roca_depois = plano.contains("depois eu: Roque pequeno");

        assert!(
            [roca_agora, roca_depois].contains(&true),
            "{escolhido} · {plano}"
        );
        Ok(())
    }

    // v7 R15: o painel mostra a nota da posição no fim da sequência prevista.
    #[test]
    fn comenta_a_nota_da_posicao() -> Result<(), Erro> {
        // As brancas acabaram de jogar e têm um peão a mais.
        let a_frente = Posicao::de_fen("4k3/8/8/8/8/8/P7/4K3 b - - 0 1")?;
        let mate = Posicao::de_fen("Q6k/8/6K1/8/8/8/8/8 b - - 0 1")?;
        let jogador = EstudouOsLivros::com_semente(1);

        let comentario = jogador.comentar(&a_frente).ok_or("sem comentário")?;

        assert!(comentario.starts_with("Espero: "), "{comentario}");
        assert!(
            comentario.contains(" · À frente: busco trocas · Nota: +1,"),
            "{comentario}"
        );
        assert_eq!(
            jogador.comentar(&mate),
            Some(
                "Xeque-mate: o adversário não tem resposta · Desenvolvidas: eu 1 × 0 adversário \
                 · À frente: busco trocas · Nota: mate a favor"
                    .to_owned()
            )
        );
        Ok(())
    }

    // v7 R15: a nota em peões, com o sinal e duas casas depois da vírgula.
    #[test]
    fn escreve_a_nota_em_peoes() {
        assert_eq!(nota_escrita(35), "Nota: +0,35");
        assert_eq!(nota_escrita(-1_250), "Nota: -12,50");
        assert_eq!(nota_escrita(0), "Nota: 0,00");
        assert_eq!(nota_escrita(VALOR_DO_MATE + 3), "Nota: mate a favor");
        assert_eq!(nota_escrita(-VALOR_DO_MATE), "Nota: mate contra");
    }

    #[test]
    fn sem_lance_legal_nao_joga() -> Result<(), Erro> {
        assert_eq!(escolhas("7k/6Q1/6K1/8/8/8/8/8 b - - 0 1", 1)?, [None]);
        Ok(())
    }
}
