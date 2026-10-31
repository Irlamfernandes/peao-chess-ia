//! A narração: o lance contado em português, para o painel ("Cavalo de g1 para f3").

use crate::regras::estado::EstadoDaPartida;
use crate::regras::lance::Lance;
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;

/// O nome de cada tipo de peça, na ordem de [`TipoDePeca::indice`].
const NOMES: [&str; 6] = ["Rei", "Dama", "Torre", "Bispo", "Cavalo", "Peão"];

/// O nome com artigo, para contar a peça capturada.
const COM_ARTIGO: [&str; 6] = [
    "o rei", "a dama", "a torre", "o bispo", "o cavalo", "o peão",
];

/// Tabela de despacho: o rei andou para a direita? (0 = não, 1 = sim) → nome do roque.
const ROQUES: [&str; 2] = ["Roque grande", "Roque pequeno"];

/// Quantas colunas o rei anda no roque.
const SALTO_DO_REI_NO_ROQUE: u8 = 2;

/// O lance, jogado na posição, contado em português.
///
/// Se não houver peça na origem (lance que não é desta posição), conta só o texto do lance.
#[must_use]
pub fn descrever(posicao: &Posicao, lance: Lance) -> String {
    posicao.tabuleiro.peca_em(lance.origem).map_or_else(
        || lance.to_string(),
        |peca| {
            let depois = posicao.com_lance(lance);
            format!(
                "{}{}{}",
                movimento(posicao, lance, peca),
                promocao(lance),
                aviso(&depois)
            )
        },
    )
}

/// Conta um lance, conforme o tipo de movimento.
type Narrador = fn(&Posicao, Lance, Peca) -> String;

/// Tabela de despacho: é roque? (0 = não, 1 = sim) → quem conta o movimento.
const NARRADORES: [Narrador; 2] = [deslocamento, roque];

/// O roque pelo nome, ou a peça saindo da origem para o destino (capturando ou não).
fn movimento(posicao: &Posicao, lance: Lance, peca: Peca) -> String {
    let e_roque = peca.tipo == TipoDePeca::Rei
        && lance.origem.coluna().abs_diff(lance.destino.coluna()) == SALTO_DO_REI_NO_ROQUE;
    NARRADORES[usize::from(e_roque)](posicao, lance, peca)
}

fn roque(_: &Posicao, lance: Lance, _: Peca) -> String {
    ROQUES[usize::from(lance.destino.coluna() > lance.origem.coluna())].to_owned()
}

fn deslocamento(posicao: &Posicao, lance: Lance, peca: Peca) -> String {
    let nome = NOMES[peca.tipo.indice()];
    let (origem, destino) = (lance.origem, lance.destino);
    capturada(posicao, lance, peca).map_or_else(
        || format!("{nome} de {origem} para {destino}"),
        |(tipo, detalhe)| {
            format!(
                "{nome} de {origem} captura {} em {destino}{detalhe}",
                COM_ARTIGO[tipo.indice()]
            )
        },
    )
}

/// O tipo da peça capturada, com um detalhe quando a captura é en passant.
fn capturada(posicao: &Posicao, lance: Lance, peca: Peca) -> Option<(TipoDePeca, &'static str)> {
    let en_passant = peca.tipo == TipoDePeca::Peao && posicao.en_passant == Some(lance.destino);
    posicao
        .tabuleiro
        .peca_em(lance.destino)
        .map(|alvo| (alvo.tipo, ""))
        .or_else(|| en_passant.then_some((TipoDePeca::Peao, " (en passant)")))
}

fn promocao(lance: Lance) -> String {
    lance.promocao.map_or_else(String::new, |tipo| {
        format!(" e vira {}", NOMES[tipo.indice()].to_lowercase())
    })
}

/// Avisa se o lance deu xeque ou xeque-mate.
fn aviso(depois: &Posicao) -> &'static str {
    let avisos = [
        (
            depois.estado() == EstadoDaPartida::XequeMate,
            " (xeque-mate)",
        ),
        (depois.em_xeque(), " (xeque)"),
    ];
    avisos
        .iter()
        .find(|(acontece, _)| *acontece)
        .map_or("", |(_, texto)| texto)
}

#[cfg(test)]
mod testes {
    use super::*;

    type Resultado = Result<(), Box<dyn std::error::Error>>;

    fn narrar(fen: &str, lance: &str) -> Result<String, Box<dyn std::error::Error>> {
        Ok(descrever(&Posicao::de_fen(fen)?, Lance::de_texto(lance)?))
    }

    const INICIAL: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    #[test]
    fn conta_a_peca_a_origem_e_o_destino() -> Resultado {
        assert_eq!(narrar(INICIAL, "e2e4")?, "Peão de e2 para e4");
        assert_eq!(narrar(INICIAL, "g1f3")?, "Cavalo de g1 para f3");
        Ok(())
    }

    #[test]
    fn conta_qual_peca_foi_capturada() -> Resultado {
        let fen = "r1bqkbnr/pppp1ppp/2n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 2 3";

        assert_eq!(narrar(fen, "b5c6")?, "Bispo de b5 captura o cavalo em c6");
        assert_eq!(
            narrar("4k3/8/8/8/8/8/1q6/R3K3 w - - 0 1", "a1a8")?,
            "Torre de a1 para a8 (xeque)"
        );
        assert_eq!(
            narrar("4k3/8/8/8/8/8/q7/R3K3 w - - 0 1", "a1a2")?,
            "Torre de a1 captura a dama em a2"
        );
        Ok(())
    }

    #[test]
    fn conta_o_en_passant_como_captura_de_peao() -> Resultado {
        assert_eq!(
            narrar("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", "e5d6")?,
            "Peão de e5 captura o peão em d6 (en passant)"
        );
        Ok(())
    }

    #[test]
    fn conta_os_roques_pelo_nome() -> Resultado {
        let fen = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";

        assert_eq!(narrar(fen, "e1g1")?, "Roque pequeno");
        assert_eq!(narrar(fen, "e1c1")?, "Roque grande");
        Ok(())
    }

    #[test]
    fn conta_em_que_peca_o_peao_se_transformou() -> Resultado {
        assert_eq!(
            narrar("8/P6k/8/8/8/8/8/4K3 w - - 0 1", "a7a8n")?,
            "Peão de a7 para a8 e vira cavalo"
        );
        Ok(())
    }

    #[test]
    fn avisa_o_xeque_e_o_xeque_mate() -> Resultado {
        assert_eq!(
            narrar("7k/8/6K1/8/8/8/8/Q7 w - - 0 1", "a1a8")?,
            "Dama de a1 para a8 (xeque-mate)"
        );
        assert_eq!(
            narrar("7k/8/8/8/8/8/8/Q3K3 w - - 0 1", "a1a8")?,
            "Dama de a1 para a8 (xeque)"
        );
        Ok(())
    }

    #[test]
    fn um_lance_sem_peca_na_origem_e_contado_pelo_texto() -> Resultado {
        assert_eq!(narrar(INICIAL, "e4e5")?, "e4e5");
        Ok(())
    }
}
