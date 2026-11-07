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

use crate::conhecimento::capturas::em_ordem;
use crate::conhecimento::desenvolvimento::{descrever_desenvolvimento, que_mais_desenvolvem};
use crate::conhecimento::mate::material_ou_mate;
use crate::conhecimento::material::descrever_material;
use crate::conhecimento::resposta::{Avaliacao, VALOR_DO_MATE, comentario_da_resposta};
use crate::jogador::{Aleatorio, Jogador};
use crate::narracao::descrever;
use crate::regras::cor::Cor;
use crate::regras::lance::Lance;
use crate::regras::posicao::Posicao;
use std::ops::ControlFlow;

/// Depois do lance dela: a resposta dele, o lance seguinte dela e a resposta seguinte (v5 R1).
const MEIOS_LANCES_DEPOIS_DO_MEU: u8 = 3;

/// Para quem tem a vez escolher pelo maior valor: `[ele (o menor para mim), eu]`.
pub(crate) const SINAIS: [i32; 2] = [-1, 1];

/// Maior que qualquer valor possível, com folga para somar e subtrair sem estourar.
pub(crate) const INFINITO: i32 = i32::MAX / 4;

/// A janela que não corta nada: o valor sai sempre exato.
pub const JANELA_TODA: Janela = Janela {
    alfa: -INFINITO,
    beta: INFINITO,
};

/// Como a busca dá valor ao fim da sequência (padrão Strategy): a avaliação da posição e quanto
/// vale um mate, que precisa ficar acima de qualquer valor da avaliação.
#[derive(Debug, Clone, Copy)]
pub struct Criterio {
    /// O valor da posição no fim da sequência, para quem pensa.
    pub avaliacao: Avaliacao,
    /// Quanto vale dar mate; o mate mais próximo vale um pouco mais.
    pub valor_do_mate: i32,
    /// O que fazer quando os meios-lances acabam: avaliar parado (até a v6) ou deixar as
    /// capturas chegarem ao fim (a v7).
    pub fim: Fim,
}

/// O valor da posição quando os meios-lances da busca acabam.
pub type Fim = fn(&Posicao, Busca, Janela) -> i32;

/// O fim da busca até a v6: avalia a posição como está.
#[must_use]
pub fn avaliar_parado(posicao: &Posicao, busca: Busca, _janela: Janela) -> i32 {
    (busca.criterio.avaliacao)(posicao, busca.eu)
}

/// O critério da v5: a avaliação da v3 (material, e levar mate pior que qualquer saldo).
pub const CRITERIO_DA_V5: Criterio = Criterio {
    avaliacao: material_ou_mate,
    valor_do_mate: VALOR_DO_MATE,
    fim: avaliar_parado,
};

/// Quem pensa e com que critério: o mesmo do começo ao fim da busca.
#[derive(Debug, Clone, Copy)]
pub struct Busca {
    /// A cor de quem pensa: os valores são sempre do ponto de vista dela.
    pub eu: Cor,
    /// Como dar valor ao fim da sequência.
    pub criterio: Criterio,
}

/// O intervalo que ainda interessa na poda alfa-beta, do ponto de vista dela (v5 R6).
///
/// `alfa` é o que ela já garantiu por outro caminho; `beta`, o que ele já garantiu. Um valor
/// fora do intervalo não muda a escolha, então a busca para de olhar por ali.
#[derive(Debug, Clone, Copy)]
pub struct Janela {
    /// O que ela já garantiu por outro caminho.
    pub alfa: i32,
    /// O que ele já garantiu por outro caminho.
    pub beta: i32,
}

/// Uma etapa da busca: o valor da posição para quem pensa, com tantos meios-lances por olhar.
type Etapa = fn(&Posicao, Busca, u8, Janela) -> i32;

/// Quem tem a vez escolhe entre os lances: `[ele, eu]`.
type Escolha = fn(&Posicao, &[Lance], Busca, u8, Janela) -> i32;

/// Continuar olhando ou cortar: `[continua, corta]`.
pub(crate) const CORTES: [fn(i32) -> ControlFlow<i32, i32>; 2] =
    [ControlFlow::Continue, ControlFlow::Break];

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
        let melhores = melhores_lances_com(posicao, CRITERIO_DA_V5);
        self.sorteio
            .sortear_entre(&que_mais_desenvolvem(posicao, melhores))
    }

    /// `Espero: <resposta> · depois eu: <meu lance> · e ele: <resposta> · Material: ...` no fim
    /// da sequência, e as peças desenvolvidas depois do lance (v5 R5).
    fn comentar(&self, depois: &Posicao) -> Option<String> {
        Some(format!(
            "{} · {}",
            comentario_da_sequencia(depois, CRITERIO_DA_V5),
            descrever_desenvolvimento(depois)
        ))
    }
}

/// Como o painel apresenta cada meio-lance da sequência prevista (v5 R5).
const ROTULOS_DA_SEQUENCIA: [&str; 3] = ["Espero", "depois eu", "e ele"];

/// `Espero: <resposta> · depois eu: <meu lance> · e ele: <resposta> · Material: ...` no fim da
/// sequência prevista pelo critério, ou por que não há resposta (v5 R5).
#[must_use]
pub fn comentario_da_sequencia(depois: &Posicao, criterio: Criterio) -> String {
    let eu = depois.vez.oposta();
    let sequencia = sequencia_prevista(depois, Busca { eu, criterio });
    sequencia.last().map_or_else(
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
    )
}

/// A sequência que ela espera depois do próprio lance: cada lance narrado e a posição depois
/// dele. Acaba antes se alguém ficar sem lance (v5 R5).
fn sequencia_prevista(depois: &Posicao, busca: Busca) -> Vec<(String, Posicao)> {
    (1..=MEIOS_LANCES_DEPOIS_DO_MEU)
        .rev()
        .scan(*depois, |posicao, restantes| {
            let lance = melhor_para_quem_joga(posicao, busca, restantes)?;
            let narrado = descrever(posicao, lance);
            *posicao = posicao.com_lance(lance);
            Some((narrado, *posicao))
        })
        .collect()
}

/// O lance que quem tem a vez escolheria: eu o de maior valor, ele o de menor (o primeiro, nos
/// empates).
///
/// Com poda: cada lance só precisa mostrar se é melhor que o melhor até agora.
fn melhor_para_quem_joga(posicao: &Posicao, busca: Busca, restantes: u8) -> Option<Lance> {
    const PREFERENCIAS: [Preferencia; 2] = [preferido_dele, preferido_meu];
    let preferido = PREFERENCIAS[usize::from(posicao.vez == busca.eu)];
    posicao
        .lances_legais()
        .into_iter()
        .fold(
            preferido(None, posicao, busca, restantes),
            |escolhido, lance| preferido(Some((escolhido, lance)), posicao, busca, restantes),
        )
        .1
}

/// O melhor até agora (valor e lance) diante de mais um lance; sem lance, o ponto de partida.
type Preferencia =
    fn(Option<((i32, Option<Lance>), Lance)>, &Posicao, Busca, u8) -> (i32, Option<Lance>);

/// Para ela: o maior valor; nos empates, fica o primeiro.
fn preferido_meu(
    comparacao: Option<((i32, Option<Lance>), Lance)>,
    posicao: &Posicao,
    busca: Busca,
    restantes: u8,
) -> (i32, Option<Lance>) {
    comparacao.map_or((-INFINITO, None), |((melhor, escolhido), lance)| {
        let janela = Janela {
            alfa: melhor,
            beta: INFINITO,
        };
        let valor = valor(&posicao.com_lance(lance), busca, restantes - 1, janela);
        [(melhor, escolhido), (valor, Some(lance))][usize::from(valor > melhor)]
    })
}

/// Para ele: o menor valor (o pior para ela); nos empates, fica o primeiro.
fn preferido_dele(
    comparacao: Option<((i32, Option<Lance>), Lance)>,
    posicao: &Posicao,
    busca: Busca,
    restantes: u8,
) -> (i32, Option<Lance>) {
    comparacao.map_or((INFINITO, None), |((pior, escolhido), lance)| {
        let janela = Janela {
            alfa: -INFINITO,
            beta: pior,
        };
        let valor = valor(&posicao.com_lance(lance), busca, restantes - 1, janela);
        [(pior, escolhido), (valor, Some(lance))][usize::from(valor < pior)]
    })
}

/// Os lances de maior valor em 4 meios-lances pelo critério; vazio se não há lance legal.
///
/// Uma passada só, na ordem dos lances legais: cada lance é olhado com a janela logo abaixo do
/// melhor até agora, para a poda não esconder os empates (v5 R6).
#[must_use]
pub fn melhores_lances_com(posicao: &Posicao, criterio: Criterio) -> Vec<Lance> {
    posicao
        .lances_legais()
        .into_iter()
        .fold((-INFINITO, Vec::new()), |(melhor, melhores), lance| {
            let valor = valor_acima_de(posicao, lance, melhor - 1, criterio);
            somar_aos_melhores((melhor, melhores), valor, lance)
        })
        .1
}

/// Junta mais um lance aos melhores até agora, pelo valor dele.
pub(crate) fn somar_aos_melhores(
    (melhor, melhores): (i32, Vec<Lance>),
    valor: i32,
    lance: Lance,
) -> (i32, Vec<Lance>) {
    const ACUMULAR: [Acumular; 3] = [manter, juntar, recomecar];
    let comparacao = usize::try_from(valor.cmp(&melhor) as i8 + 1).unwrap_or_default();
    ACUMULAR[comparacao](melhor, melhores, valor, lance)
}

/// Junta mais um lance aos melhores, pelo valor dele: `[pior, igual, melhor]`.
type Acumular = fn(i32, Vec<Lance>, i32, Lance) -> (i32, Vec<Lance>);

/// Pior que o melhor: fica tudo como está.
fn manter(melhor: i32, melhores: Vec<Lance>, _valor: i32, _lance: Lance) -> (i32, Vec<Lance>) {
    (melhor, melhores)
}

/// Igual ao melhor: entra na lista.
fn juntar(melhor: i32, mut melhores: Vec<Lance>, _valor: i32, lance: Lance) -> (i32, Vec<Lance>) {
    melhores.push(lance);
    (melhor, melhores)
}

/// Melhor que todos: a lista recomeça com ele.
fn recomecar(_melhor: i32, _melhores: Vec<Lance>, valor: i32, lance: Lance) -> (i32, Vec<Lance>) {
    (valor, vec![lance])
}

/// Quanto vale o lance para quem o joga, olhando 4 meios-lances (v5 R1).
#[must_use]
pub fn valor_do_lance(posicao: &Posicao, lance: Lance) -> i32 {
    valor_do_lance_com(posicao, lance, CRITERIO_DA_V5)
}

/// O valor, para quem acabou de jogar, da sequência prevista depois do lance dele (v7 R15).
#[must_use]
pub fn valor_da_sequencia(depois: &Posicao, criterio: Criterio) -> i32 {
    let busca = Busca {
        eu: depois.vez.oposta(),
        criterio,
    };
    valor(depois, busca, MEIOS_LANCES_DEPOIS_DO_MEU, JANELA_TODA)
}

/// Como [`valor_do_lance`], com outro critério.
#[must_use]
pub fn valor_do_lance_com(posicao: &Posicao, lance: Lance, criterio: Criterio) -> i32 {
    valor_acima_de(posicao, lance, -INFINITO, criterio)
}

/// O valor do lance, exato se passar de `alfa`; senão, no máximo `alfa` (v5 R6).
fn valor_acima_de(posicao: &Posicao, lance: Lance, alfa: i32, criterio: Criterio) -> i32 {
    let busca = Busca {
        eu: posicao.vez,
        criterio,
    };
    let janela = Janela {
        alfa,
        beta: INFINITO,
    };
    valor(
        &posicao.com_lance(lance),
        busca,
        MEIOS_LANCES_DEPOIS_DO_MEU,
        janela,
    )
}

/// O valor da posição para quem pensa: no fim, a avaliação do critério; antes, o melhor para
/// quem joga.
fn valor(posicao: &Posicao, busca: Busca, restantes: u8, janela: Janela) -> i32 {
    const ETAPAS: [Etapa; 2] = [valor_pelos_lances, valor_no_fim];
    ETAPAS[usize::from(restantes == 0)](posicao, busca, restantes, janela)
}

/// No fim da sequência, o fim do critério (até a v6, avaliar parado).
fn valor_no_fim(posicao: &Posicao, busca: Busca, _restantes: u8, janela: Janela) -> i32 {
    (busca.criterio.fim)(posicao, busca, janela)
}

/// Quem tem a vez escolhe o melhor para si: eu o maior valor, ele o menor (v5 R1).
fn valor_pelos_lances(posicao: &Posicao, busca: Busca, restantes: u8, janela: Janela) -> i32 {
    const ESCOLHAS: [Escolha; 2] = [escolha_dele, escolha_minha];
    let minha_vez = usize::from(posicao.vez == busca.eu);
    Some(posicao.lances_legais())
        .filter(|lances| !lances.is_empty())
        .map_or_else(
            || SINAIS[minha_vez] * sem_lance(posicao, restantes, busca.criterio.valor_do_mate),
            |lances| {
                ESCOLHAS[minha_vez](
                    posicao,
                    &em_ordem(posicao, lances),
                    busca,
                    restantes,
                    janela,
                )
            },
        )
}

/// A vez é dela: o maior valor, cortando quando passa do que ele já garantiu (`beta`).
fn escolha_minha(
    posicao: &Posicao,
    lances: &[Lance],
    busca: Busca,
    restantes: u8,
    janela: Janela,
) -> i32 {
    resultado(lances.iter().try_fold(janela.alfa, |alfa, &lance| {
        let filho = valor(
            &posicao.com_lance(lance),
            busca,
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
    busca: Busca,
    restantes: u8,
    janela: Janela,
) -> i32 {
    resultado(lances.iter().try_fold(janela.beta, |beta, &lance| {
        let filho = valor(
            &posicao.com_lance(lance),
            busca,
            restantes - 1,
            Janela { beta, ..janela },
        );
        let pior = beta.min(filho);
        CORTES[usize::from(pior <= janela.alfa)](pior)
    }))
}

/// O valor ao fim da escolha, tenha ela cortado ou não.
pub(crate) fn resultado(fluxo: ControlFlow<i32, i32>) -> i32 {
    let (ControlFlow::Continue(valor) | ControlFlow::Break(valor)) = fluxo;
    valor
}

/// Quem tem a vez e não tem lance: levou mate, se está em xeque; senão, está afogado (vale 0,
/// como na v2).
///
/// O mate mais próximo pesa mais (sobram mais meios-lances): sem isso, um mate agora e um mate
/// daqui a dois lances valeriam o mesmo, e ela poderia adiar o mate para sempre (v5 R4).
pub(crate) fn sem_lance(posicao: &Posicao, restantes: u8, valor_do_mate: i32) -> i32 {
    let em_xeque = usize::from(posicao.em_xeque());
    -[0, valor_do_mate + i32::from(restantes)][em_xeque]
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
                || sinal * sem_lance(posicao, restantes, VALOR_DO_MATE),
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
            assert_eq!(
                melhores_lances_com(&posicao, CRITERIO_DA_V5),
                melhores_completos,
                "{fen}"
            );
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
