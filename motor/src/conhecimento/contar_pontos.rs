//! v1 · Contar os pontos para escolher o lance: ficar com mais pontos que o adversário.
//!
//! Fonte: *Xadrez Vitorioso: Estratégias*, cap. 1 p. 12 e cap. 2 p. 15 ("de todas as possíveis
//! vantagens, a material é a mais poderosa"). Ficha: `docs/ENSINAMENTOS.md`, v1 R5 e R6.
//!
//! Limite conhecido: olha só o próprio lance, sem ver a resposta do adversário.

use crate::conhecimento::material::{pontos, saldo};
use crate::jogador::{Aleatorio, Jogador};
use crate::regras::lance::Lance;
use crate::regras::posicao::Posicao;

/// A v1: entre os lances legais, joga um dos que deixam o saldo de material maior.
#[derive(Debug, Clone)]
pub struct ContadorDePontos {
    sorteio: Aleatorio,
}

impl ContadorDePontos {
    /// O jogador, com a semente do sorteio entre lances igualmente bons.
    #[must_use]
    pub const fn com_semente(semente: u64) -> Self {
        Self {
            sorteio: Aleatorio::com_semente(semente),
        }
    }
}

impl Jogador for ContadorDePontos {
    /// Um dos lances que deixam o saldo maior logo depois dele; empates são sorteados (v1 R5).
    fn escolher(&mut self, posicao: &Posicao) -> Option<Lance> {
        let lances = posicao.lances_legais();
        let melhor = lances
            .iter()
            .map(|&lance| saldo_depois(posicao, lance))
            .max()?;
        let melhores: Vec<Lance> = lances
            .into_iter()
            .filter(|&lance| saldo_depois(posicao, lance) == melhor)
            .collect();
        self.sorteio.sortear_entre(&melhores)
    }

    /// `Material: eu 39 × 30 adversário (saldo +9)`, do ponto de vista de quem jogou (v1 R6).
    fn comentar(&self, depois: &Posicao) -> Option<String> {
        let eu = depois.vez.oposta();
        let saldo = saldo(&depois.tabuleiro, eu);
        let saldo_escrito = [format!("{saldo:+}"), "0".to_owned()][usize::from(saldo == 0)].clone();
        Some(format!(
            "Material: eu {} × {} adversário (saldo {saldo_escrito})",
            pontos(&depois.tabuleiro, eu),
            pontos(&depois.tabuleiro, depois.vez),
        ))
    }
}

/// O saldo de quem tem a vez, depois de jogar o lance.
fn saldo_depois(posicao: &Posicao, lance: Lance) -> i32 {
    saldo(&posicao.com_lance(lance).tabuleiro, posicao.vez)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::HashSet;

    type Resultado = Result<(), Box<dyn std::error::Error>>;

    fn escolha(fen: &str) -> Result<Option<String>, Box<dyn std::error::Error>> {
        let posicao = Posicao::de_fen(fen)?;
        Ok(ContadorDePontos::com_semente(1)
            .escolher(&posicao)
            .map(|lance| lance.to_string()))
    }

    // v1 R5, exemplo 1: captura a torre (o saldo vai de +4 para +9).
    #[test]
    fn captura_a_peca_que_esta_de_graca() -> Resultado {
        assert_eq!(
            escolha("4k3/8/8/3r4/8/8/3Q4/4K3 w - - 0 1")?,
            Some("d2d5".to_owned())
        );
        Ok(())
    }

    // v1 R5, exemplo 2: entre capturar a dama e capturar um peão, captura a dama.
    #[test]
    fn prefere_capturar_a_peca_que_vale_mais() -> Resultado {
        assert_eq!(
            escolha("4k3/8/8/1q1p4/2P5/8/8/4K3 w - - 0 1")?,
            Some("c4b5".to_owned())
        );
        Ok(())
    }

    // v1 R5, exemplo 3: sem nada para ganhar, sorteia entre todos, como a v0.
    #[test]
    fn sem_nada_para_ganhar_sorteia_entre_todos() {
        let mut jogador = ContadorDePontos::com_semente(4);
        let inicial = Posicao::inicial();

        let diferentes: HashSet<_> = (0..100).map(|_| jogador.escolher(&inicial)).collect();

        assert!(diferentes.len() > 10);
        assert!(diferentes.iter().all(Option::is_some));
    }

    // v1 R5: a promoção também conta pontos (vira dama: +8 em vez de +1).
    #[test]
    fn promove_a_dama_porque_vale_mais() -> Resultado {
        assert_eq!(
            escolha("8/P6k/8/8/8/8/8/4K3 w - - 0 1")?,
            Some("a7a8q".to_owned())
        );
        Ok(())
    }

    // v1, limite conhecido: captura o peão defendido sem ver que perde a dama.
    #[test]
    fn limite_conhecido_nao_ve_a_resposta_do_adversario() -> Resultado {
        assert_eq!(
            escolha("4k3/8/4p3/3p4/8/8/3Q4/4K3 w - - 0 1")?,
            Some("d2d5".to_owned())
        );
        Ok(())
    }

    #[test]
    fn sem_lance_legal_nao_joga() -> Resultado {
        assert_eq!(escolha("7k/6Q1/6K1/8/8/8/8/8 b - - 0 1")?, None);
        Ok(())
    }

    // v1 R6: o comentário do painel mostra os pontos de cada lado e o saldo de quem jogou.
    #[test]
    fn comenta_o_material_depois_do_lance() -> Resultado {
        // As brancas acabaram de capturar a torre: agora é a vez das pretas.
        let depois = Posicao::de_fen("4k3/8/8/3Q4/8/8/8/4K3 b - - 0 1")?;
        let empatado = Posicao::de_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 1")?;

        let jogador = ContadorDePontos::com_semente(1);

        assert_eq!(
            jogador.comentar(&depois),
            Some("Material: eu 9 × 0 adversário (saldo +9)".to_owned())
        );
        assert_eq!(
            jogador.comentar(&empatado),
            Some("Material: eu 0 × 0 adversário (saldo 0)".to_owned())
        );
        Ok(())
    }
}
