//! v15 · As torres ativas e as baterias: a torre que alcança mais casas, as peças pesadas que se
//! apoiam numa coluna, a dama com o bispo numa diagonal e as duas torres na sétima. Fontes na
//! ficha da v15 em `docs/ENSINAMENTOS.md` (*Táticas*, cap. 7).

use crate::conhecimento::nucleos::AJUSTES_DA_V14;
use crate::conhecimento::pensar::Ajustes;
use crate::conhecimento::rei_seguro::nota_da_v13;
use crate::regras::cor::Cor;
use crate::regras::mapas::{Direcao, Mapa, ataques_em_linha, ataques_na_diagonal, casas, raio};
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// Pontos por casa que a torre alcança, como o bispo da v7 (v15 R1).
const TORRE_POR_CASA_ALCANCADA: i32 = 2;

/// Duas peças pesadas apoiadas numa coluna sem peão próprio (v15 R2).
const BATERIA_NA_COLUNA: i32 = 15;

/// A dama e o bispo apoiados numa diagonal (v15 R3).
const BATERIA_NA_DIAGONAL: i32 = 10;

/// As duas torres juntas na sétima, além dos pontos de cada uma (v15 R4).
const DUAS_TORRES_NA_SETIMA: i32 = 20;

/// Para o norte: com um raio só, cada par numa coluna é contado uma vez.
const NORTE: Direcao = (0, 1);

/// As casas da coluna a; as outras colunas são ela deslocada.
const COLUNA_A: Mapa = 0x0101_0101_0101_0101;

/// A sétima fileira de cada cor, na ordem de [`Cor::indice`].
const SETIMA: [Mapa; 2] = [0x00FF_0000_0000_0000, 0x0000_0000_0000_FF00];

/// Os ajustes com que a v15 joga: a busca da v14, com a nota da v15 (v15 R5).
pub const AJUSTES_DA_V15: Ajustes = Ajustes {
    avaliacao: nota_da_v15,
    ..AJUSTES_DA_V14
};

/// A nota da v13 mais as torres e as baterias de cada lado: simétrica (v15 R5).
#[must_use]
pub fn nota_da_v15(posicao: &Posicao, eu: Cor) -> i32 {
    let tabuleiro = &posicao.tabuleiro;
    nota_da_v13(posicao, eu) + torres_e_baterias(tabuleiro, eu)
        - torres_e_baterias(tabuleiro, eu.oposta())
}

/// Os quatro termos da v15 para uma cor.
fn torres_e_baterias(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    torres_ativas(tabuleiro, cor)
        + baterias_na_coluna(tabuleiro, cor)
        + baterias_na_diagonal(tabuleiro, cor)
        + torres_na_setima(tabuleiro, cor)
}

/// As casas de uma peça desta cor.
fn de(tabuleiro: &Tabuleiro, tipo: TipoDePeca, cor: Cor) -> Mapa {
    tabuleiro.mapa(Peca::nova(tipo, cor))
}

/// Quantas casas há no mapa, como pontos.
fn quantas(mapa: Mapa) -> i32 {
    i32::try_from(mapa.count_ones()).unwrap_or_default()
}

/// As casas que as torres alcançam, vazias ou com peça inimiga, vezes o peso (v15 R1).
fn torres_ativas(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    TORRE_POR_CASA_ALCANCADA * casas_das_torres(tabuleiro, cor)
}

/// Quantas casas as torres alcançam, vazias ou com peça inimiga (v15 R1).
pub(crate) fn casas_das_torres(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    let ocupadas = tabuleiro.ocupadas();
    let livres = !tabuleiro.ocupadas_por(cor);
    casas(de(tabuleiro, TipoDePeca::Torre, cor))
        .map(|torre| quantas(ataques_em_linha(torre, ocupadas) & livres))
        .sum()
}

/// As baterias numa coluna, vezes o peso (v15 R2).
fn baterias_na_coluna(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    BATERIA_NA_COLUNA * quantas_baterias_na_coluna(tabuleiro, cor)
}

/// Cada torre ou dama que vê, para o norte, outra torre ou dama sua, numa coluna sem peão
/// próprio (v15 R2).
pub(crate) fn quantas_baterias_na_coluna(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    let ocupadas = tabuleiro.ocupadas();
    let pesadas = de(tabuleiro, TipoDePeca::Torre, cor) | de(tabuleiro, TipoDePeca::Dama, cor);
    let peoes = de(tabuleiro, TipoDePeca::Peao, cor);
    let baterias = casas(pesadas)
        .filter(|casa| peoes & COLUNA_A << casa.coluna() == 0)
        .filter(|&casa| raio(casa, NORTE, ocupadas) & pesadas != 0)
        .count();
    i32::try_from(baterias).unwrap_or_default()
}

/// As baterias numa diagonal, vezes o peso (v15 R3).
fn baterias_na_diagonal(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    BATERIA_NA_DIAGONAL * quantas_baterias_na_diagonal(tabuleiro, cor)
}

/// Cada bispo que a dama vê pela diagonal (v15 R3).
pub(crate) fn quantas_baterias_na_diagonal(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    let ocupadas = tabuleiro.ocupadas();
    let bispos = de(tabuleiro, TipoDePeca::Bispo, cor);
    casas(de(tabuleiro, TipoDePeca::Dama, cor))
        .map(|dama| quantas(ataques_na_diagonal(dama, ocupadas) & bispos))
        .sum()
}

/// Duas torres ou mais na sétima, vezes o peso (v15 R4).
fn torres_na_setima(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    DUAS_TORRES_NA_SETIMA * torres_juntas_na_setima(tabuleiro, cor)
}

/// 1 com duas torres ou mais na sétima, 0 sem (v15 R4).
pub(crate) fn torres_juntas_na_setima(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    let na_setima = de(tabuleiro, TipoDePeca::Torre, cor) & SETIMA[cor.indice()];
    i32::from(na_setima.count_ones() >= 2)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::pensar::refletir;

    type Erro = Box<dyn std::error::Error>;

    fn pontos(termo: fn(&Tabuleiro, Cor) -> i32, fen: &str, cor: Cor) -> Result<i32, Erro> {
        Ok(termo(&Posicao::de_fen(fen)?.tabuleiro, cor))
    }

    // v15 R1: a torre em a1, presa pelo cavalo e pelo peão, não alcança nada; em d1, alcança
    // d2 a d8 e c1: 8 casas, 16 pontos.
    #[test]
    fn a_torre_ativa_vale_mais() -> Result<(), Erro> {
        let presa = "4k3/8/8/8/8/8/PPP5/RN2K3 w - - 0 1";
        let presa = pontos(torres_ativas, presa, Cor::Brancas)?;
        let ativa = "4k3/8/8/8/8/8/PPP5/1N1RK3 w - - 0 1";
        let ativa = pontos(torres_ativas, ativa, Cor::Brancas)?;

        assert_eq!((presa, ativa), (0, 16));
        Ok(())
    }

    // v15 R2: duas torres, ou a torre e a dama, na coluna d sem peão branco.
    #[test]
    fn a_bateria_na_coluna_ganha_pontos() -> Result<(), Erro> {
        let torres = "4k3/8/8/8/8/8/3R4/3RK3 w - - 0 1";
        let torres = pontos(baterias_na_coluna, torres, Cor::Brancas)?;
        let dama = "4k3/8/8/8/3Q4/8/8/3RK3 w - - 0 1";
        let dama = pontos(baterias_na_coluna, dama, Cor::Brancas)?;
        let pretas = "3rk3/3r4/8/8/8/8/8/4K3 b - - 0 1";
        let pretas = pontos(baterias_na_coluna, pretas, Cor::Pretas)?;

        assert_eq!((torres, dama, pretas), (15, 15, 15));
        Ok(())
    }

    // v15 R2: o cavalo entre as torres corta a bateria; o peão próprio na coluna também.
    #[test]
    fn com_peca_no_meio_nao_e_bateria() -> Result<(), Erro> {
        let cavalo = "4k3/8/8/3R4/8/3N4/8/3RK3 w - - 0 1";
        let peao = "4k3/8/8/8/3P4/8/3R4/3RK3 w - - 0 1";

        let com_cavalo = pontos(baterias_na_coluna, cavalo, Cor::Brancas)?;
        let com_peao = pontos(baterias_na_coluna, peao, Cor::Brancas)?;

        assert_eq!((com_cavalo, com_peao), (0, 0));
        Ok(())
    }

    // v15 R3: a dama em d3 e o bispo em c2 formam bateria; com o cavalo entre a dama em f4 e o
    // bispo em d2, não.
    #[test]
    fn a_bateria_na_diagonal_ganha_pontos() -> Result<(), Erro> {
        let livre = "4k3/8/8/8/8/3Q4/2B5/4K3 w - - 0 1";
        let cortada = "4k3/8/8/8/5Q2/4N3/3B4/4K3 w - - 0 1";

        let com_bateria = pontos(baterias_na_diagonal, livre, Cor::Brancas)?;
        let sem_bateria = pontos(baterias_na_diagonal, cortada, Cor::Brancas)?;

        assert_eq!((com_bateria, sem_bateria), (10, 0));
        Ok(())
    }

    // v15 R4: o Diagrama 72, torres brancas em d7 e e7; uma torre só não ganha nada a mais; para
    // as pretas, a sétima é a segunda fileira.
    #[test]
    fn duas_torres_na_setima_valem_mais() -> Result<(), Erro> {
        let duas = "4k3/3RR3/8/8/8/8/8/4K3 w - - 0 1";
        let duas = pontos(torres_na_setima, duas, Cor::Brancas)?;
        let uma = "4k3/3R4/8/8/8/8/8/4K3 w - - 0 1";
        let uma = pontos(torres_na_setima, uma, Cor::Brancas)?;
        let pretas = "4k3/8/8/8/8/8/3rr3/4K3 b - - 0 1";
        let pretas = pontos(torres_na_setima, pretas, Cor::Pretas)?;

        assert_eq!((duas, uma, pretas), (20, 0, 20));
        Ok(())
    }

    // v15 R5: a mesma posição vista pelos dois lados dá notas opostas.
    #[test]
    fn a_nota_da_v15_e_simetrica() -> Result<(), Erro> {
        let posicao =
            Posicao::de_fen("2r3k1/1pr2pp1/p3pq1p/8/3P4/2PBQ2P/PP3PP1/3RR1K1 w - - 0 25")?;

        assert_eq!(
            nota_da_v15(&posicao, Cor::Brancas),
            -nota_da_v15(&posicao, Cor::Pretas)
        );
        Ok(())
    }

    // v15 R5: a busca da v15 usa a nota nova, e a da v14 não.
    #[test]
    fn a_v15_pensa_com_a_nota_nova() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("4k3/8/8/8/8/3Q4/2B5/3RK2R w - - 0 1")?;
        let rapido = |ajustes| Ajustes {
            rodadas: 1,
            nucleos: 1,
            ..ajustes
        };

        let da_v14 = refletir(&posicao, rapido(AJUSTES_DA_V14)).valor;
        let da_v15 = refletir(&posicao, rapido(AJUSTES_DA_V15)).valor;

        assert_ne!(da_v14, da_v15);
        Ok(())
    }
}
