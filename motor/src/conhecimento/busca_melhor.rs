//! v11 · Pensar pelo relógio e buscar melhor: a nota da v10, com a busca das etapas 2 e 3 do plano
//! (decisão 0018). Ficha: `docs/ENSINAMENTOS.md`, v11.

use crate::conhecimento::apoio::AJUSTES_DA_V10;
use crate::conhecimento::pensar::Ajustes;

/// Os ajustes com que a v11 joga: os da v10, obedecendo ao relógio do jogo (v11 R1).
pub const AJUSTES_DA_V11: Ajustes = Ajustes {
    relogio: true,
    ..AJUSTES_DA_V10
};

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::pensar::NaoJogaForaAVitoria;
    use crate::jogador::{Jogador, Prazo, Relogio};
    use crate::regras::posicao::Posicao;
    use std::rc::Rc;

    /// Um relógio sempre depois de qualquer prazo.
    struct Atrasado;

    impl Relogio for Atrasado {
        fn milissegundos(&self) -> u64 {
            u64::MAX
        }
    }

    /// Até onde o jogador olhou, pelo que ele conta ao painel.
    fn olhou(jogador: &mut NaoJogaForaAVitoria, posicao: &Posicao) -> Option<u32> {
        let lance = jogador.escolher(posicao)?;
        let comentario = jogador.comentar(&posicao.com_lance(lance))?;
        let (_, depois) = comentario.split_once(" · Olhei ")?;
        depois.split(' ').next()?.parse().ok()
    }

    // v11 R1: a v11 obedece ao relógio: com o prazo vencido, olha bem menos.
    #[test]
    fn a_v11_obedece_ao_relogio() -> Result<(), Box<dyn std::error::Error>> {
        let posicao = Posicao::inicial();
        let mut sem_prazo = NaoJogaForaAVitoria::com_ajustes(1, AJUSTES_DA_V11);
        let mut com_prazo = NaoJogaForaAVitoria::com_ajustes(1, AJUSTES_DA_V11);
        com_prazo.pensar_ate(Some(Prazo {
            relogio: Rc::new(Atrasado),
            ate: 0,
        }));

        let livre = olhou(&mut sem_prazo, &posicao).ok_or("sem comentário")?;
        let apertado = olhou(&mut com_prazo, &posicao).ok_or("sem comentário")?;

        assert!(apertado < livre, "{apertado} {livre}");
        Ok(())
    }
}
