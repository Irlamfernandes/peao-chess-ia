//! O critério da Fase 2: uma partida inteira, do primeiro lance ao fim, sem nenhum lance ilegal.
//!
//! Duas IAs v0 jogam entre si pelo UCI, e a `Partida` faz o papel de juiz.

use motor::acontecimento::Ninguem;
use motor::jogador::Aleatorio;
use motor::regras::estado::EstadoDaPartida;
use motor::regras::lance::Lance;
use motor::regras::partida::Partida;
use motor::regras::posicao::Posicao;
use motor::uci::{Resposta, Sessao};

type Resultado = Result<(), Box<dyn std::error::Error>>;

/// Uma partida de lances aleatórios acaba bem antes disso (pela regra dos 50 lances, no pior caso).
const LIMITE_DE_MEIOS_LANCES: usize = 6000;

/// Pede à sessão o lance para a posição e devolve o texto dele.
fn pedir_lance(sessao: &mut Sessao, posicao: &Posicao) -> Result<String, String> {
    sessao.responder(&format!("position fen {}", posicao.para_fen()));
    let Resposta::Linhas(linhas) = sessao.responder("go") else {
        return Err("a sessão encerrou no meio da partida".to_owned());
    };
    linhas
        .first()
        .and_then(|linha| linha.strip_prefix("bestmove "))
        .map(ToOwned::to_owned)
        .ok_or_else(|| format!("resposta sem bestmove: {linhas:?}"))
}

/// O juiz confere o lance; um lance ilegal derruba o teste.
fn jogar(partida: &mut Partida, sessao: &mut Sessao) -> Resultado {
    let texto = pedir_lance(sessao, partida.posicao())?;
    partida.jogar(Lance::de_texto(&texto)?)?;
    Ok(())
}

fn jogar_ate_o_fim(sementes: [u64; 2]) -> Result<Partida, Box<dyn std::error::Error>> {
    let mut sessoes = sementes.map(|semente| {
        Sessao::nova(
            "v0",
            Box::new(Aleatorio::com_semente(semente)),
            Box::new(Ninguem),
        )
    });
    (0..LIMITE_DE_MEIOS_LANCES)
        .try_fold(Partida::nova(Posicao::inicial()), |partida, meio_lance| {
            avancar(partida, &mut sessoes[meio_lance % 2])
        })
}

/// Joga mais um lance, se a partida ainda não acabou.
fn avancar(
    mut partida: Partida,
    sessao: &mut Sessao,
) -> Result<Partida, Box<dyn std::error::Error>> {
    let em_andamento = partida.estado() == EstadoDaPartida::EmAndamento;
    em_andamento
        .then(|| jogar(&mut partida, sessao))
        .transpose()?;
    Ok(partida)
}

#[test]
fn duas_v0_jogam_partidas_inteiras_so_com_lances_legais() -> Resultado {
    let finais: Vec<EstadoDaPartida> = [[1, 2], [3, 4], [5, 6]]
        .into_iter()
        .map(|sementes| jogar_ate_o_fim(sementes).map(|partida| partida.estado()))
        .collect::<Result<_, _>>()?;

    assert!(
        finais
            .iter()
            .all(|estado| *estado != EstadoDaPartida::EmAndamento)
    );
    Ok(())
}
