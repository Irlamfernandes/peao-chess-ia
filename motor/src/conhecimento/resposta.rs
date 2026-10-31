//! v2 · Pensar na resposta do adversário.
//!
//! Fonte: *Xadrez Vitorioso: Estratégias*, Seirawan e Silman, cap. 1 p. 12, mandamento nº 5:
//! "Suponhamos que a Dama seja atacada. Se não for movida, será capturada. Se recuar, será
//! salva." Ficha: `docs/ENSINAMENTOS.md`, v2.
//!
//! Limite conhecido: olha uma resposta só; não vê as trocas que continuam depois dela.

use crate::conhecimento::material::{descrever_material, saldo};
use crate::jogador::{Aleatorio, Jogador};
use crate::narracao::descrever;
use crate::regras::cor::Cor;
use crate::regras::lance::Lance;
use crate::regras::posicao::Posicao;

/// Quanto vale, para `eu`, a posição depois da resposta do adversário (padrão Strategy).
///
/// A v2 conta só o material; as versões seguintes trocam a avaliação, mantendo o resto.
pub type Avaliacao = fn(&Posicao, Cor) -> i32;

/// A avaliação da v2: o saldo de material de `eu`.
#[must_use]
pub fn saldo_de_material(depois_da_resposta: &Posicao, eu: Cor) -> i32 {
    saldo(&depois_da_resposta.tabuleiro, eu)
}

/// A v2: joga o lance cujo pior caso, depois da resposta do adversário, é o melhor.
#[derive(Debug, Clone)]
pub struct PensaNaResposta {
    sorteio: Aleatorio,
    avaliacao: Avaliacao,
}

impl PensaNaResposta {
    /// A v2: o jogador que avalia pelo material, com a semente do sorteio entre lances iguais.
    #[must_use]
    pub const fn com_semente(semente: u64) -> Self {
        Self::com_avaliacao(semente, saldo_de_material)
    }

    /// O mesmo jeito de pensar na resposta, com outra avaliação (para as versões seguintes).
    #[must_use]
    pub const fn com_avaliacao(semente: u64, avaliacao: Avaliacao) -> Self {
        Self {
            sorteio: Aleatorio::com_semente(semente),
            avaliacao,
        }
    }
}

/// Quanto vale dar mate: mais que qualquer saldo possível (no máximo 103 pontos de cada lado).
pub const VALOR_DO_MATE: i32 = 1_000;

/// O afogamento é empate: vale saldo 0 (v2 R3).
const VALOR_DO_AFOGAMENTO: i32 = 0;

/// Sem resposta possível: `[afogamento, mate]`, pelo adversário estar ou não em xeque (v2 R3).
const VALORES_SEM_RESPOSTA: [i32; 2] = [VALOR_DO_AFOGAMENTO, VALOR_DO_MATE];

/// O que se diz quando o adversário não tem resposta: `[afogamento, mate]`.
const COMENTARIOS_SEM_RESPOSTA: [&str; 2] = [
    "Afogamento: o adversário não tem lance (empate)",
    "Xeque-mate: o adversário não tem resposta",
];

/// O saldo de quem joga o lance depois da pior resposta do adversário (v2 R1 e R3).
#[must_use]
pub fn pior_caso(posicao: &Posicao, lance: Lance) -> i32 {
    pior_caso_com(posicao, lance, saldo_de_material)
}

/// Como [`pior_caso`], com outra avaliação da posição depois da resposta.
#[must_use]
pub fn pior_caso_com(posicao: &Posicao, lance: Lance, avaliacao: Avaliacao) -> i32 {
    let depois = posicao.com_lance(lance);
    pior_resposta(&depois, avaliacao).map_or_else(
        || VALORES_SEM_RESPOSTA[usize::from(depois.em_xeque())],
        |(valor, _)| valor,
    )
}

/// A resposta do adversário que deixa pior quem acabou de jogar, com o valor depois dela.
///
/// O adversário também sabe avaliar: entre as respostas igualmente ruins, vale a primeira.
fn pior_resposta(depois: &Posicao, avaliacao: Avaliacao) -> Option<(i32, Lance)> {
    let eu = depois.vez.oposta();
    depois
        .lances_legais()
        .into_iter()
        .map(|resposta| (avaliacao(&depois.com_lance(resposta), eu), resposta))
        .min_by_key(|&(valor, _)| valor)
}

/// Os lances com o melhor pior caso pela avaliação (v2 R2); vazio se não há lance legal.
#[must_use]
pub fn melhores_lances(posicao: &Posicao, avaliacao: Avaliacao) -> Vec<Lance> {
    let avaliados: Vec<(i32, Lance)> = posicao
        .lances_legais()
        .into_iter()
        .map(|lance| (pior_caso_com(posicao, lance, avaliacao), lance))
        .collect();
    let melhor = avaliados.iter().map(|&(valor, _)| valor).max();
    avaliados
        .into_iter()
        .filter(|&(valor, _)| Some(valor) == melhor)
        .map(|(_, lance)| lance)
        .collect()
}

/// `Espero: <a resposta prevista> · Material: ...` depois dela, ou por que não há resposta (v2 R4).
#[must_use]
pub fn comentario_da_resposta(depois: &Posicao, avaliacao: Avaliacao) -> String {
    let eu = depois.vez.oposta();
    pior_resposta(depois, avaliacao).map_or_else(
        || COMENTARIOS_SEM_RESPOSTA[usize::from(depois.em_xeque())].to_owned(),
        |(_, resposta)| {
            format!(
                "Espero: {} · {}",
                descrever(depois, resposta),
                descrever_material(&depois.com_lance(resposta).tabuleiro, eu)
            )
        },
    )
}

impl Jogador for PensaNaResposta {
    /// Um dos lances com o melhor pior caso; empates são sorteados (v2 R2).
    fn escolher(&mut self, posicao: &Posicao) -> Option<Lance> {
        self.sorteio
            .sortear_entre(&melhores_lances(posicao, self.avaliacao))
    }

    /// `Espero: <a resposta prevista> · Material: ...` depois dela (v2 R4).
    fn comentar(&self, depois: &Posicao) -> Option<String> {
        Some(comentario_da_resposta(depois, self.avaliacao))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::estado::EstadoDaPartida;

    type Erro = Box<dyn std::error::Error>;

    fn lance(texto: &str) -> Result<Lance, Erro> {
        Ok(Lance::de_texto(texto)?)
    }

    fn escolha(fen: &str) -> Result<Option<Lance>, Erro> {
        Ok(PensaNaResposta::com_semente(1).escolher(&Posicao::de_fen(fen)?))
    }

    /// O limite da v1: o peão de d5 está defendido pelo de e6.
    const PEAO_DEFENDIDO: &str = "4k3/8/4p3/3p4/8/8/3Q4/4K3 w - - 0 1";

    // v2 R1: o saldo das brancas é +7; capturar o peão defendido leva a +8 na hora,
    // mas a −1 depois da recaptura (sobra só o peão preto que recapturou).
    #[test]
    fn o_pior_caso_considera_a_resposta_do_adversario() -> Result<(), Erro> {
        let posicao = Posicao::de_fen(PEAO_DEFENDIDO)?;

        assert_eq!(pior_caso(&posicao, lance("d2d5")?), -1);
        assert_eq!(pior_caso(&posicao, lance("d2d3")?), 7);
        Ok(())
    }

    // v2 R2, exemplo 1: não captura o peão defendido.
    #[test]
    fn nao_captura_a_peca_defendida() -> Result<(), Erro> {
        assert_ne!(escolha(PEAO_DEFENDIDO)?, Some(lance("d2d5")?));
        Ok(())
    }

    // v2 R2, exemplo 2 (a dama atacada, como no livro): as duas capturas são armadilhas; ela recua.
    #[test]
    fn a_dama_atacada_recua_para_uma_casa_segura() -> Result<(), Erro> {
        let fen = "4k3/2p5/3p4/2p5/3Q4/8/8/4K3 w - - 0 1";
        let posicao = Posicao::de_fen(fen)?;

        let escolhido = escolha(fen)?.ok_or("sem lance")?;

        assert_eq!(escolhido.origem.to_string(), "d4");
        assert_ne!(escolhido, lance("d4c5")?);
        assert_ne!(escolhido, lance("d4d6")?);
        assert_eq!(pior_caso(&posicao, escolhido), 6);
        Ok(())
    }

    // v2 R2, exemplo 3: continua capturando o que está de graça.
    #[test]
    fn continua_capturando_a_peca_de_graca() -> Result<(), Erro> {
        assert_eq!(
            escolha("4k3/8/8/3r4/8/8/3Q4/4K3 w - - 0 1")?,
            Some(lance("d2d5")?)
        );
        Ok(())
    }

    // v2 R3: o mate é sempre o melhor lance.
    #[test]
    fn o_xeque_mate_e_sempre_o_melhor() -> Result<(), Erro> {
        assert_eq!(
            escolha("7k/8/6K1/8/8/8/8/Q7 w - - 0 1")?,
            Some(lance("a1a8")?)
        );
        Ok(())
    }

    // v2 R3: o afogamento vale saldo 0, então ela não afoga quando está ganhando.
    #[test]
    fn nao_afoga_o_adversario_quando_esta_ganhando() -> Result<(), Erro> {
        let fen = "7k/5K2/8/8/8/8/8/6Q1 w - - 0 1";
        let posicao = Posicao::de_fen(fen)?;

        let escolhido = escolha(fen)?.ok_or("sem lance")?;

        assert_eq!(pior_caso(&posicao, lance("g1g6")?), 0);
        assert_eq!(
            posicao.com_lance(escolhido).estado(),
            EstadoDaPartida::XequeMate
        );
        Ok(())
    }

    #[test]
    fn sem_lance_legal_nao_joga() -> Result<(), Erro> {
        assert_eq!(escolha("7k/6Q1/6K1/8/8/8/8/8 b - - 0 1")?, None);
        Ok(())
    }

    // v2 R4: o painel mostra a resposta prevista e o material depois dela.
    #[test]
    fn comenta_a_resposta_prevista() -> Result<(), Erro> {
        // As brancas acabaram de capturar o peão de d5 com a dama.
        let depois = Posicao::de_fen("4k3/8/4p3/3Q4/8/8/8/4K3 b - - 0 1")?;

        let comentario = PensaNaResposta::com_semente(1).comentar(&depois);

        assert_eq!(
            comentario,
            Some(
                "Espero: Peão de e6 captura a dama em d5 · \
                 Material: eu 0 × 1 adversário (saldo -1)"
                    .to_owned()
            )
        );
        Ok(())
    }

    // v2 R4: depois do mate ou do afogamento, não há resposta a prever.
    #[test]
    fn sem_resposta_o_comentario_diz_por_que() -> Result<(), Erro> {
        let jogador = PensaNaResposta::com_semente(1);
        let mate = Posicao::de_fen("Q6k/8/6K1/8/8/8/8/8 b - - 0 1")?;
        let afogado = Posicao::de_fen("7k/5K2/6Q1/8/8/8/8/8 b - - 0 1")?;

        assert_eq!(
            jogador.comentar(&mate),
            Some("Xeque-mate: o adversário não tem resposta".to_owned())
        );
        assert_eq!(
            jogador.comentar(&afogado),
            Some("Afogamento: o adversário não tem lance (empate)".to_owned())
        );
        Ok(())
    }
}
