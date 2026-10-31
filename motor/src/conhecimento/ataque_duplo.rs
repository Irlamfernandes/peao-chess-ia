//! v5 · O ataque duplo: olhar quatro meios-lances.
//!
//! Fonte: *Xadrez Vitorioso: Táticas*, Seirawan e Silman, cap. 2 p. 19: "o ataque simultâneo a
//! duas peças ou peões, situação em que apenas um pode ser defendido pelo adversário"; p. 27,
//! Diagrama 10: 1.Cc7+ ataca o Rei e a Torre, e depois 2.Cxa8. Ficha: `docs/ENSINAMENTOS.md`, v5.
//!
//! O garfo só custa material no segundo lance de quem o sofre: eu garfo, ele salva uma peça, eu
//! capturo a outra, e ele responde. Por isso a v5 olha 4 meios-lances, e não 2 como a v4.
//!
//! Limite conhecido: o que acontece depois do 4º meio-lance fica invisível (o horizonte).

use crate::conhecimento::desenvolvimento::{descrever_desenvolvimento, que_mais_desenvolvem};
use crate::conhecimento::mate::material_ou_mate;
use crate::conhecimento::material::descrever_material;
use crate::conhecimento::resposta::{VALOR_DO_MATE, comentario_da_resposta};
use crate::jogador::{Aleatorio, Jogador};
use crate::narracao::descrever;
use crate::regras::cor::Cor;
use crate::regras::lance::Lance;
use crate::regras::posicao::Posicao;
use std::ops::ControlFlow;

/// Depois do lance dela: a resposta dele, o lance seguinte dela e a resposta seguinte (v5 R1).
const MEIOS_LANCES_DEPOIS_DO_MEU: u8 = 3;

/// Para quem tem a vez escolher pelo maior valor: `[ele (o menor para mim), eu]`.
const SINAIS: [i32; 2] = [-1, 1];

/// Sem lance, quanto perde quem tem a vez: `[afogado (empate), levou mate]` (como na v2).
const PERDAS_SEM_LANCE: [i32; 2] = [0, VALOR_DO_MATE];

/// Maior que qualquer valor possível (o maior é um mate, pouco acima de [`VALOR_DO_MATE`]).
const INFINITO: i32 = 10 * VALOR_DO_MATE;

/// A janela que não corta nada: o valor sai sempre exato.
const JANELA_TODA: Janela = Janela {
    alfa: -INFINITO,
    beta: INFINITO,
};

/// O intervalo que ainda interessa na poda alfa-beta, do ponto de vista dela (v5 R6).
///
/// `alfa` é o que ela já garantiu por outro caminho; `beta`, o que ele já garantiu. Um valor
/// fora do intervalo não muda a escolha, então a busca para de olhar por ali.
#[derive(Debug, Clone, Copy)]
struct Janela {
    alfa: i32,
    beta: i32,
}

/// Uma etapa da busca: o valor da posição para `eu`, com tantos meios-lances ainda por olhar.
type Etapa = fn(&Posicao, Cor, u8, Janela) -> i32;

/// Quem tem a vez escolhe entre os lances: `[ele, eu]`.
type Escolha = fn(&Posicao, &[Lance], Cor, u8, Janela) -> i32;

/// Continuar olhando ou cortar: `[continua, corta]`.
const CORTES: [fn(i32) -> ControlFlow<i32, i32>; 2] = [ControlFlow::Continue, ControlFlow::Break];

/// A v5: olha 4 meios-lances, para ver os garfos que dá e os que sofre.
#[derive(Debug, Clone)]
pub struct VeOAtaqueDuplo {
    sorteio: Aleatorio,
}

impl VeOAtaqueDuplo {
    /// O jogador, com a semente do sorteio entre lances igualmente bons.
    #[must_use]
    pub const fn com_semente(semente: u64) -> Self {
        Self {
            sorteio: Aleatorio::com_semente(semente),
        }
    }
}

impl Jogador for VeOAtaqueDuplo {
    /// Os lances de maior valor em 4 meios-lances; entre eles, os que mais desenvolvem (como a
    /// v4); o que ainda empatar é sorteado (v5 R2, R3 e R4).
    fn escolher(&mut self, posicao: &Posicao) -> Option<Lance> {
        self.sorteio
            .sortear_entre(&que_mais_desenvolvem(posicao, melhores_lances(posicao)))
    }

    /// `Espero: <resposta> · depois eu: <meu lance> · e ele: <resposta> · Material: ...` no fim
    /// da sequência, e as peças desenvolvidas depois do lance (v5 R5).
    fn comentar(&self, depois: &Posicao) -> Option<String> {
        let eu = depois.vez.oposta();
        let sequencia = sequencia_prevista(depois, eu);
        let previsao = sequencia.last().map_or_else(
            || comentario_da_resposta(depois, material_ou_mate),
            |(_, fim)| {
                let lances: Vec<String> = ROTULOS_DA_SEQUENCIA
                    .iter()
                    .zip(&sequencia)
                    .map(|(rotulo, (narrado, _))| format!("{rotulo}: {narrado}"))
                    .collect();
                format!(
                    "{} · {}",
                    lances.join(" · "),
                    descrever_material(&fim.tabuleiro, eu)
                )
            },
        );
        Some(format!(
            "{previsao} · {}",
            descrever_desenvolvimento(depois)
        ))
    }
}

/// Como o painel apresenta cada meio-lance da sequência prevista (v5 R5).
const ROTULOS_DA_SEQUENCIA: [&str; 3] = ["Espero", "depois eu", "e ele"];

/// A sequência que ela espera depois do próprio lance: cada lance narrado e a posição depois
/// dele. Acaba antes se alguém ficar sem lance (v5 R5).
fn sequencia_prevista(depois: &Posicao, eu: Cor) -> Vec<(String, Posicao)> {
    (1..=MEIOS_LANCES_DEPOIS_DO_MEU)
        .rev()
        .scan(*depois, |posicao, restantes| {
            let lance = melhor_para_quem_joga(posicao, eu, restantes)?;
            let narrado = descrever(posicao, lance);
            *posicao = posicao.com_lance(lance);
            Some((narrado, *posicao))
        })
        .collect()
}

/// O lance que quem tem a vez escolheria: eu o de maior valor, ele o de menor (o primeiro, nos
/// empates).
fn melhor_para_quem_joga(posicao: &Posicao, eu: Cor, restantes: u8) -> Option<Lance> {
    let sinal = SINAIS[usize::from(posicao.vez == eu)];
    posicao.lances_legais().into_iter().min_by_key(|&lance| {
        -sinal * valor(&posicao.com_lance(lance), eu, restantes - 1, JANELA_TODA)
    })
}

/// Os lances de maior valor em 4 meios-lances; vazio se não há lance legal.
///
/// Primeiro acha o melhor valor; depois, todos os lances que o alcançam. A janela começa logo
/// abaixo do melhor, para a poda não esconder os empates (v5 R6).
fn melhores_lances(posicao: &Posicao) -> Vec<Lance> {
    let lances = posicao.lances_legais();
    let melhor = lances.iter().fold(-INFINITO, |melhor, &lance| {
        melhor.max(valor_acima_de(posicao, lance, melhor))
    });
    lances
        .into_iter()
        .filter(|&lance| valor_acima_de(posicao, lance, melhor - 1) >= melhor)
        .collect()
}

/// Quanto vale o lance para quem o joga, olhando 4 meios-lances (v5 R1).
#[must_use]
pub fn valor_do_lance(posicao: &Posicao, lance: Lance) -> i32 {
    valor_acima_de(posicao, lance, -INFINITO)
}

/// O valor do lance, exato se passar de `alfa`; senão, no máximo `alfa` (v5 R6).
fn valor_acima_de(posicao: &Posicao, lance: Lance, alfa: i32) -> i32 {
    let janela = Janela {
        alfa,
        beta: INFINITO,
    };
    valor(
        &posicao.com_lance(lance),
        posicao.vez,
        MEIOS_LANCES_DEPOIS_DO_MEU,
        janela,
    )
}

/// O valor da posição para `eu`: no fim, a avaliação da v3; antes, o melhor para quem joga.
fn valor(posicao: &Posicao, eu: Cor, restantes: u8, janela: Janela) -> i32 {
    const ETAPAS: [Etapa; 2] = [valor_pelos_lances, valor_no_fim];
    ETAPAS[usize::from(restantes == 0)](posicao, eu, restantes, janela)
}

/// No fim da sequência, avalia como a v3: o material, e levar mate pior que qualquer saldo.
fn valor_no_fim(posicao: &Posicao, eu: Cor, _restantes: u8, _janela: Janela) -> i32 {
    material_ou_mate(posicao, eu)
}

/// Quem tem a vez escolhe o melhor para si: eu o maior valor, ele o menor (v5 R1).
fn valor_pelos_lances(posicao: &Posicao, eu: Cor, restantes: u8, janela: Janela) -> i32 {
    const ESCOLHAS: [Escolha; 2] = [escolha_dele, escolha_minha];
    let escolha = ESCOLHAS[usize::from(posicao.vez == eu)];
    Some(posicao.lances_legais())
        .filter(|lances| !lances.is_empty())
        .map_or_else(
            || SINAIS[usize::from(posicao.vez == eu)] * sem_lance(posicao, restantes),
            |lances| escolha(posicao, &lances, eu, restantes, janela),
        )
}

/// A vez é dela: o maior valor, cortando quando passa do que ele já garantiu (`beta`).
fn escolha_minha(
    posicao: &Posicao,
    lances: &[Lance],
    eu: Cor,
    restantes: u8,
    janela: Janela,
) -> i32 {
    resultado(lances.iter().try_fold(janela.alfa, |alfa, &lance| {
        let filho = valor(
            &posicao.com_lance(lance),
            eu,
            restantes - 1,
            Janela { alfa, ..janela },
        );
        let melhor = alfa.max(filho);
        CORTES[usize::from(melhor >= janela.beta)](melhor)
    }))
}

/// A vez é dele: o menor valor, cortando quando fica abaixo do que ela já garantiu (`alfa`).
fn escolha_dele(
    posicao: &Posicao,
    lances: &[Lance],
    eu: Cor,
    restantes: u8,
    janela: Janela,
) -> i32 {
    resultado(lances.iter().try_fold(janela.beta, |beta, &lance| {
        let filho = valor(
            &posicao.com_lance(lance),
            eu,
            restantes - 1,
            Janela { beta, ..janela },
        );
        let pior = beta.min(filho);
        CORTES[usize::from(pior <= janela.alfa)](pior)
    }))
}

/// O valor ao fim da escolha, tenha ela cortado ou não.
fn resultado(fluxo: ControlFlow<i32, i32>) -> i32 {
    let (ControlFlow::Continue(valor) | ControlFlow::Break(valor)) = fluxo;
    valor
}

/// Quem tem a vez e não tem lance: levou mate, se está em xeque; senão, está afogado.
///
/// O mate mais próximo pesa mais (sobram mais meios-lances): sem isso, um mate agora e um mate
/// daqui a dois lances valeriam o mesmo, e ela poderia adiar o mate para sempre (v5 R4).
fn sem_lance(posicao: &Posicao, restantes: u8) -> i32 {
    let em_xeque = usize::from(posicao.em_xeque());
    -(PERDAS_SEM_LANCE[em_xeque] + [0, i32::from(restantes)][em_xeque])
}

#[cfg(test)]
mod testes {
    use super::*;

    type Erro = Box<dyn std::error::Error>;

    fn lance(texto: &str) -> Result<Lance, Erro> {
        Ok(Lance::de_texto(texto)?)
    }

    /// Diagrama 10 (p. 27): o material está igual, e o cavalo de b5 pode garfar rei e torre.
    const DIAGRAMA_10: &str = "r3k3/5ppp/5n2/1N6/8/8/5PPP/5RK1 w - - 0 1";

    // v5 R1: em 4 meios-lances, o garfo Cc7+ ganha a torre: o rei sai e o cavalo captura em a8.
    #[test]
    fn o_garfo_vale_a_peca_que_ganha() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(DIAGRAMA_10)?;

        assert_eq!(valor_do_lance(&posicao, lance("b5c7")?), 5);
        assert_eq!(valor_do_lance(&posicao, lance("h2h3")?), 0);
        Ok(())
    }

    fn escolha(fen: &str) -> Result<Option<Lance>, Erro> {
        Ok(VeOAtaqueDuplo::com_semente(1).escolher(&Posicao::de_fen(fen)?))
    }

    // v5 R2, exemplo 1 (Diagrama 10): aplica o garfo de cavalo.
    #[test]
    fn aplica_o_garfo_de_cavalo() -> Result<(), Erro> {
        assert_eq!(escolha(DIAGRAMA_10)?, Some(lance("b5c7")?));
        Ok(())
    }

    // v5 R2, exemplo 2 (Diagrama 11): o garfo real ataca o rei, a dama e as duas torres.
    #[test]
    fn aplica_o_garfo_real() -> Result<(), Erro> {
        let diagrama_11 = "r3k3/5ppp/r3qn2/1N2p3/4P3/4Q3/5PPP/1R3RK1 w - - 0 1";

        assert_eq!(escolha(diagrama_11)?, Some(lance("b5c7")?));
        Ok(())
    }

    // v5 R3: com as pretas jogando no Diagrama 10, ela não deixa o garfo acontecer.
    #[test]
    fn se_defende_do_garfo() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("r3k3/5ppp/5n2/1N6/8/8/5PPP/5RK1 b - - 0 1")?;

        let escolhido = VeOAtaqueDuplo::com_semente(1)
            .escolher(&posicao)
            .ok_or("sem lance")?;

        assert_eq!(valor_do_lance(&posicao, lance("h7h6")?), -5);
        assert!(valor_do_lance(&posicao, escolhido) >= 0);
        Ok(())
    }

    // v5 R4: o que a v4 sabe continua valendo.
    #[test]
    fn continua_sabendo_o_que_a_v4_sabia() -> Result<(), Erro> {
        let saidas_de_cavalo = [
            lance("b1a3")?,
            lance("b1c3")?,
            lance("g1f3")?,
            lance("g1h3")?,
        ];
        let antes_do_mate_do_louco =
            "rnbqkbnr/pppp1ppp/8/4p3/8/5P2/PPPPP1PP/RNBQKBNR w KQkq e6 0 2";

        let na_inicial: Vec<_> = (0..10)
            .map(|semente| VeOAtaqueDuplo::com_semente(semente).escolher(&Posicao::inicial()))
            .collect();

        // Na posição inicial, desenvolve um cavalo.
        assert!(
            na_inicial
                .iter()
                .all(|escolha| escolha.is_some_and(|lance| saidas_de_cavalo.contains(&lance)))
        );
        // Nunca permite o mate do louco; captura o que está de graça; dá o mate quando pode;
        // não captura o peão defendido.
        assert_ne!(escolha(antes_do_mate_do_louco)?, Some(lance("g2g4")?));
        assert_eq!(
            escolha("4k3/8/8/3r4/8/8/3Q4/4K3 w - - 0 1")?,
            Some(lance("d2d5")?)
        );
        assert_eq!(
            escolha("7k/8/6K1/8/8/8/8/Q7 w - - 0 1")?,
            Some(lance("a1a8")?)
        );
        assert_ne!(
            escolha("4k3/8/4p3/3p4/8/8/3Q4/4K3 w - - 0 1")?,
            Some(lance("d2d5")?)
        );
        Ok(())
    }

    /// A busca completa, sem poda: a referência para conferir a poda alfa-beta (v5 R6).
    fn valor_completo(posicao: &Posicao, eu: Cor, restantes: u8) -> i32 {
        if restantes == 0 {
            return material_ou_mate(posicao, eu);
        }
        let sinal = SINAIS[usize::from(posicao.vez == eu)];
        posicao
            .lances_legais()
            .into_iter()
            .map(|lance| sinal * valor_completo(&posicao.com_lance(lance), eu, restantes - 1))
            .max()
            .map_or_else(
                || sinal * sem_lance(posicao, restantes),
                |melhor| sinal * melhor,
            )
    }

    // v5 R6: a poda alfa-beta dá os mesmos valores e escolhe os mesmos lances que olhar tudo.
    #[test]
    fn a_poda_nao_muda_a_escolha() -> Result<(), Erro> {
        let posicoes = [
            DIAGRAMA_10,
            "r3k3/5ppp/5n2/1N6/8/8/5PPP/5RK1 b - - 0 1",
            "r3k3/5ppp/r3qn2/1N2p3/4P3/4Q3/5PPP/1R3RK1 w - - 0 1",
            "4k3/2p5/3p4/2p5/3Q4/8/8/4K3 w - - 0 1",
            "7k/8/6K1/8/8/8/8/Q7 w - - 0 1",
            "rnbqkbnr/pppp1ppp/8/4p3/8/5P2/PPPPP1PP/RNBQKBNR w KQkq e6 0 2",
        ];

        for fen in posicoes {
            let posicao = Posicao::de_fen(fen)?;
            let lances = posicao.lances_legais();
            let completos: Vec<i32> = lances
                .iter()
                .map(|&lance| {
                    valor_completo(
                        &posicao.com_lance(lance),
                        posicao.vez,
                        MEIOS_LANCES_DEPOIS_DO_MEU,
                    )
                })
                .collect();
            let podados: Vec<i32> = lances
                .iter()
                .map(|&lance| valor_do_lance(&posicao, lance))
                .collect();
            let melhor = completos.iter().max().copied();
            let melhores_completos: Vec<Lance> = lances
                .iter()
                .zip(&completos)
                .filter(|&(_, valor)| Some(*valor) == melhor)
                .map(|(&lance, _)| lance)
                .collect();

            assert_eq!(podados, completos, "{fen}");
            assert_eq!(melhores_lances(&posicao), melhores_completos, "{fen}");
        }
        Ok(())
    }

    // v5 R5: o painel mostra a sequência prevista e o material no fim dela.
    #[test]
    fn comenta_a_sequencia_prevista() -> Result<(), Erro> {
        // As brancas acabaram de jogar 1.Cc7+ no Diagrama 10.
        let depois_do_garfo = Posicao::de_fen("r3k3/2N2ppp/5n2/8/8/8/5PPP/5RK1 b - - 1 1")?;
        let mate = Posicao::de_fen("Q6k/8/6K1/8/8/8/8/8 b - - 0 1")?;
        let jogador = VeOAtaqueDuplo::com_semente(1);

        let comentario = jogador.comentar(&depois_do_garfo).ok_or("sem comentário")?;

        assert!(
            comentario.starts_with("Espero: Rei de e8 para "),
            "{comentario}"
        );
        assert!(
            comentario.contains(" · depois eu: Cavalo de c7 captura a torre em a8 · e ele: "),
            "{comentario}"
        );
        assert!(
            comentario.ends_with(
                " · Material: eu 11 × 6 adversário (saldo +5) · Desenvolvidas: eu 2 × 1 adversário"
            ),
            "{comentario}"
        );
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
        assert_eq!(escolha("7k/6Q1/6K1/8/8/8/8/8 b - - 0 1")?, None);
        Ok(())
    }
}
