//! v11 · Pensar pelo relógio e buscar melhor: a nota da v10, com a busca das etapas 2 e 3 do plano
//! (decisão 0018). Ficha: `docs/ENSINAMENTOS.md`, v11.

use crate::conhecimento::apoio::AJUSTES_DA_V10;
use crate::conhecimento::pensar::Ajustes;
use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::lance::Lance;
use crate::regras::mapas::{
    Mapa, ataques_do_peao, ataques_em_linha, ataques_na_diagonal, bit, casas, passos_do_rei,
    saltos_do_cavalo,
};
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// Quanto vale cada peça na troca, em centipeões, na ordem de [`TipoDePeca::indice`]. O rei vale
/// mais que tudo: capturar com ele numa casa defendida nunca compensa.
const VALORES_NA_TROCA: [i32; 6] = [10_000, 900, 500, 300, 300, 100];

/// Quem pode recapturar, do menos valioso ao mais: é sempre ele que entra primeiro na troca.
const QUEM_RECAPTURA: [TipoDePeca; 6] = [
    TipoDePeca::Peao,
    TipoDePeca::Cavalo,
    TipoDePeca::Bispo,
    TipoDePeca::Torre,
    TipoDePeca::Dama,
    TipoDePeca::Rei,
];

/// Quanto a captura ganha, em centipeões, se os dois lados seguirem capturando na casa com a
/// peça menos valiosa e parando quando continuar for pior (v11 R4).
#[must_use]
pub fn troca(posicao: &Posicao, lance: Lance) -> i32 {
    let tabuleiro = &posicao.tabuleiro;
    let valor_em = |casa| {
        tabuleiro
            .peca_em(casa)
            .map_or(0, |peca| VALORES_NA_TROCA[peca.tipo.indice()])
    };
    let ocupadas = tabuleiro.ocupadas() ^ bit(lance.origem);
    valor_em(lance.destino)
        - ganho_de_quem_recaptura(
            tabuleiro,
            (lance.destino, ocupadas),
            posicao.vez.oposta(),
            valor_em(lance.origem),
        )
}

/// O melhor que o lado consegue recapturando na casa a peça que está lá, ou parando (zero).
fn ganho_de_quem_recaptura(
    tabuleiro: &Tabuleiro,
    (casa, ocupadas): (Casa, Mapa),
    lado: Cor,
    no_alvo: i32,
) -> i32 {
    menor_atacante(tabuleiro, casa, ocupadas, lado).map_or(0, |(origem, valor)| {
        let depois = (casa, ocupadas ^ bit(origem));
        (no_alvo - ganho_de_quem_recaptura(tabuleiro, depois, lado.oposta(), valor)).max(0)
    })
}

/// A peça menos valiosa do lado que ataca a casa, entre as que ainda estão no tabuleiro.
fn menor_atacante(
    tabuleiro: &Tabuleiro,
    casa: Casa,
    ocupadas: Mapa,
    lado: Cor,
) -> Option<(Casa, i32)> {
    QUEM_RECAPTURA.iter().find_map(|&tipo| {
        let atacantes =
            tabuleiro.mapa(Peca::nova(tipo, lado)) & ocupadas & alcance(tipo, casa, ocupadas, lado);
        casas(atacantes)
            .next()
            .map(|origem| (origem, VALORES_NA_TROCA[tipo.indice()]))
    })
}

/// De onde uma peça do tipo, do lado dado, alcança a casa.
pub(crate) fn alcance(tipo: TipoDePeca, casa: Casa, ocupadas: Mapa, lado: Cor) -> Mapa {
    const ALCANCES: [fn(Casa, Mapa, Cor) -> Mapa; 6] = [
        |casa, _, _| passos_do_rei(casa),
        |casa, ocupadas, _| ataques_em_linha(casa, ocupadas) | ataques_na_diagonal(casa, ocupadas),
        |casa, ocupadas, _| ataques_em_linha(casa, ocupadas),
        |casa, ocupadas, _| ataques_na_diagonal(casa, ocupadas),
        |casa, _, _| saltos_do_cavalo(casa),
        |casa, _, lado| ataques_do_peao(lado.oposta(), casa),
    ];
    ALCANCES[tipo.indice()](casa, ocupadas, lado)
}

/// Os ajustes com que a v11 joga: os da v10, obedecendo ao relógio do jogo (v11 R1).
pub const AJUSTES_DA_V11: Ajustes = Ajustes {
    relogio: true,
    troca: true,
    aspiracao: true,
    contra_ataque: true,
    ..AJUSTES_DA_V10
};

/// Os ajustes com que a v12 joga: os da v11, só passando a vez com 4 meios-lances ou mais (v12 R1).
pub const AJUSTES_DA_V12: Ajustes = Ajustes {
    passe_a_partir_de: 4,
    ..AJUSTES_DA_V11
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

    fn troca_do_lance(fen: &str, lance: &str) -> Result<i32, Box<dyn std::error::Error>> {
        let posicao = Posicao::de_fen(fen)?;
        Ok(troca(
            &posicao,
            crate::regras::lance::Lance::de_texto(lance)?,
        ))
    }

    // v11 R4: dama por peão defendido perde 8 peões; peão por cavalo ganha 3.
    #[test]
    fn a_troca_conta_quem_recaptura() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(
            troca_do_lance("4k3/8/4p3/3p4/8/8/3Q4/4K3 w - - 0 1", "d2d5")?,
            -800
        );
        assert_eq!(
            troca_do_lance("4k3/8/8/3n4/4P3/8/8/4K3 w - - 0 1", "e4d5")?,
            300
        );
        assert_eq!(
            troca_do_lance("4k3/8/4p3/3p4/4P3/8/8/4K3 w - - 0 1", "e4d5")?,
            0
        );
        Ok(())
    }

    // v11 R4: a torre de trás entra na troca quando a da frente sai (raio X).
    #[test]
    fn a_peca_de_tras_entra_na_troca() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(
            troca_do_lance("3rk3/8/8/3p4/8/8/3R4/3RK3 w - - 0 1", "d2d5")?,
            100
        );
        assert_eq!(
            troca_do_lance("3rk3/8/8/3p4/8/8/3R4/4K3 w - - 0 1", "d2d5")?,
            -400
        );
        Ok(())
    }

    // v11 R4: quem recaptura pode parar, se continuar for pior.
    #[test]
    fn quem_recaptura_pode_parar() -> Result<(), Box<dyn std::error::Error>> {
        // Bxd5 Dxd5? perderia a dama para a torre: as pretas param, e as brancas ganham o peão.
        assert_eq!(
            troca_do_lance("3qk3/8/8/3p4/8/1B6/8/3RK3 w - - 0 1", "b3d5")?,
            100
        );
        Ok(())
    }

    fn escolha_com(
        ajustes: Ajustes,
        fen: &str,
    ) -> Result<Option<crate::regras::lance::Lance>, Box<dyn std::error::Error>> {
        Ok(NaoJogaForaAVitoria::com_ajustes(1, ajustes).escolher(&Posicao::de_fen(fen)?))
    }

    // v11 R4 e R8: com a troca avaliada, ela continua vendo o garfo e o mate, e não entrega a
    // dama por um peão defendido.
    #[test]
    fn com_a_troca_avaliada_continua_sabendo() -> Result<(), Box<dyn std::error::Error>> {
        let lance = |texto| crate::regras::lance::Lance::de_texto(texto);
        let diagrama_10 = "r3k3/5ppp/5n2/1N6/8/8/5PPP/5RK1 w - - 0 1";
        let mate_em_um = "7k/8/6K1/8/8/8/8/Q7 w - - 0 1";
        let peao_defendido = "4k3/8/4p3/3p4/8/8/3Q4/4K3 w - - 0 1";

        // v12 R3: a v12 também.
        for ajustes in [AJUSTES_DA_V11, AJUSTES_DA_V12] {
            assert_eq!(escolha_com(ajustes, diagrama_10)?, Some(lance("b5c7")?));
            assert_eq!(escolha_com(ajustes, mate_em_um)?, Some(lance("a1a8")?));
            assert_ne!(escolha_com(ajustes, peao_defendido)?, Some(lance("d2d5")?));
        }
        Ok(())
    }

    // v12 R1 e R2: na posição da derrota da v11, ela não abre caminho ao mate em dois.
    #[test]
    fn nao_deixa_o_mate_em_dois_da_v11() -> Result<(), Box<dyn std::error::Error>> {
        let posicao =
            Posicao::de_fen("r2qkb1r/pp3p2/2n3p1/3P1p2/8/2NBPp2/P1PP1PP1/R2Q1RK1 w kq - 0 13")?;
        let dxc6 = crate::regras::lance::Lance::de_texto("d5c6")?;

        let da_v12 = NaoJogaForaAVitoria::com_ajustes(1, AJUSTES_DA_V12).escolher(&posicao);

        assert_ne!(da_v12, Some(dxc6));
        assert_eq!(AJUSTES_DA_V11.passe_a_partir_de, 3);
        Ok(())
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
