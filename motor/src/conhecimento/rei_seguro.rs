//! v13 · O rei sem proteção: as peças inimigas que miram a zona do rei e as colunas abertas perto
//! dele. Fontes na ficha da v13 em `docs/ENSINAMENTOS.md`.

use crate::conhecimento::apoio::nota_da_v10;
use crate::conhecimento::busca_melhor::{AJUSTES_DA_V12, alcance};
use crate::conhecimento::pensar::Ajustes;
use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::mapas::{Mapa, bit, casas, passos_do_rei};
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// As peças que atacam o rei de longe ou aos saltos; o peão e o rei não contam.
pub(crate) const ATACANTES: [TipoDePeca; 4] = [
    TipoDePeca::Dama,
    TipoDePeca::Torre,
    TipoDePeca::Bispo,
    TipoDePeca::Cavalo,
];

/// Unidades de ataque de cada peça que mira a zona do rei, na ordem de [`TipoDePeca::indice`].
pub(crate) const UNIDADES_DE_ATAQUE: [i32; 6] = [0, 5, 3, 2, 2, 0];

/// Centipeões por unidade, pelo número de atacantes: um sozinho não basta (v13 R1).
pub(crate) const FATOR_POR_ATACANTES: [i32; 6] = [0, 0, 5, 8, 10, 12];

/// Cada coluna do rei, ou vizinha dele, sem peão próprio (v13 R2).
const COLUNA_ABERTA: i32 = 15;

/// As casas da coluna a; as outras colunas são ela deslocada.
const COLUNA_A: Mapa = 0x0101_0101_0101_0101;

/// Os ajustes com que a v13 joga: a busca da v12, com a nota da v13 (v13 R4).
pub const AJUSTES_DA_V13: Ajustes = Ajustes {
    avaliacao: nota_da_v13,
    ..AJUSTES_DA_V12
};

/// A nota da v10 mais a segurança de cada rei: simétrica, como a da v10 (v13 R4).
#[must_use]
pub fn nota_da_v13(posicao: &Posicao, eu: Cor) -> i32 {
    nota_da_v10(posicao, eu) + seguranca_do_rei(posicao, eu)
        - seguranca_do_rei(posicao, eu.oposta())
}

/// Quanto a cor perde pela falta de proteção do rei: zero ou menos (v13 R1 a R3).
#[must_use]
pub fn seguranca_do_rei(posicao: &Posicao, cor: Cor) -> i32 {
    let tabuleiro = &posicao.tabuleiro;
    let com_a_dama_dele = tabuleiro.mapa(Peca::nova(TipoDePeca::Dama, cor.oposta())) != 0;
    let perigo = tabuleiro.casa_do_rei(cor).map_or(0, |rei| {
        ataque_ao_rei(tabuleiro, rei, cor) + colunas_abertas(tabuleiro, rei, cor)
    });
    -perigo * i32::from(com_a_dama_dele)
}

/// A zona do rei: as casas em volta, a dele e as três à frente delas, do lado do adversário.
pub(crate) fn zona_do_rei(rei: Casa, cor: Cor) -> Mapa {
    let perto = passos_do_rei(rei) | bit(rei);
    perto | [perto << 8, perto >> 8][cor.indice()]
}

/// As unidades das peças inimigas que miram a zona, vezes o fator do número delas (v13 R1).
pub(crate) fn ataque_ao_rei(tabuleiro: &Tabuleiro, rei: Casa, cor: Cor) -> i32 {
    let zona = zona_do_rei(rei, cor);
    let ocupadas = tabuleiro.ocupadas();
    let dele = cor.oposta();
    let unidades: Vec<i32> = ATACANTES
        .iter()
        .flat_map(|&tipo| {
            casas(tabuleiro.mapa(Peca::nova(tipo, dele)))
                .filter(move |&casa| alcance(tipo, casa, ocupadas, dele) & zona != 0)
                .map(move |_| UNIDADES_DE_ATAQUE[tipo.indice()])
        })
        .collect();
    unidades.iter().sum::<i32>()
        * FATOR_POR_ATACANTES[unidades.len().min(FATOR_POR_ATACANTES.len() - 1)]
}

/// As colunas do rei e as vizinhas sem peão próprio, vezes o peso de cada uma (v13 R2).
fn colunas_abertas(tabuleiro: &Tabuleiro, rei: Casa, cor: Cor) -> i32 {
    COLUNA_ABERTA * quantas_colunas_abertas(tabuleiro, rei, cor)
}

/// Quantas são as colunas do rei e as vizinhas sem peão próprio (v13 R2).
pub(crate) fn quantas_colunas_abertas(tabuleiro: &Tabuleiro, rei: Casa, cor: Cor) -> i32 {
    let peoes = tabuleiro.mapa(Peca::nova(TipoDePeca::Peao, cor));
    let perto = rei.coluna().saturating_sub(1)..=(rei.coluna() + 1).min(7);
    let abertas = perto
        .filter(|&coluna| peoes & COLUNA_A << coluna == 0)
        .count();
    i32::try_from(abertas).unwrap_or_default()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::pensar::{NaoJogaForaAVitoria, refletir};
    use crate::jogador::Jogador;
    use crate::regras::cor::Cor;
    use crate::regras::posicao::Posicao;

    type Erro = Box<dyn std::error::Error>;

    fn seguranca(fen: &str, cor: Cor) -> Result<i32, Erro> {
        Ok(seguranca_do_rei(&Posicao::de_fen(fen)?, cor))
    }

    // v13 R1: a dama branca sozinha mira g6, na zona do rei preto, e não tira nada.
    #[test]
    fn um_atacante_so_nao_preocupa() -> Result<(), Erro> {
        let so_a_dama = seguranca("6k1/5ppp/8/8/8/3Q4/8/4K3 w - - 0 1", Cor::Pretas)?;

        assert_eq!(so_a_dama, 0);
        Ok(())
    }

    // v13 R1: a dama em d3 (mira g6) e o bispo em b2 (mira f6): (5 + 2) × 5.
    #[test]
    fn dois_atacantes_tiram_pontos() -> Result<(), Erro> {
        let dama_e_bispo = seguranca("6k1/5ppp/8/8/8/3Q4/1B6/4K3 w - - 0 1", Cor::Pretas)?;

        assert_eq!(dama_e_bispo, -35);
        Ok(())
    }

    // v13 R1: com a torre em g1 mirando g7, são três atacantes: (5 + 3 + 2) × 8.
    #[test]
    fn mais_atacantes_tiram_mais() -> Result<(), Erro> {
        let tres = seguranca("6k1/5ppp/8/8/8/3Q4/1B6/4K1R1 w - - 0 1", Cor::Pretas)?;

        assert_eq!(tres, -80);
        Ok(())
    }

    // v13 R2: sem peão na coluna g, −15; sem os de f e g, −30.
    #[test]
    fn a_coluna_aberta_perto_do_rei_tira_pontos() -> Result<(), Erro> {
        let sem_o_g = seguranca("6k1/5p1p/8/8/8/3Q4/8/4K3 w - - 0 1", Cor::Pretas)?;
        let sem_f_e_g = seguranca("6k1/7p/8/8/8/3Q4/8/4K3 w - - 0 1", Cor::Pretas)?;

        assert_eq!((sem_o_g, sem_f_e_g), (-15, -30));
        Ok(())
    }

    // v13 R3: sem a dama branca, a torre e o bispo mirando o rei e a coluna g aberta não contam.
    #[test]
    fn sem_a_dama_dele_o_rei_nao_corre_perigo() -> Result<(), Erro> {
        let sem_dama = seguranca("6k1/5p1p/8/8/8/8/1B6/4K1R1 w - - 0 1", Cor::Pretas)?;

        assert_eq!(sem_dama, 0);
        Ok(())
    }

    // v13 R4: a mesma posição vista pelos dois lados dá notas opostas.
    #[test]
    fn a_nota_da_v13_e_simetrica() -> Result<(), Erro> {
        let posicao =
            Posicao::de_fen("r3r1k1/1pp2p2/1p2b2p/nNqp4/8/3P3P/2P2PP1/B1Q1RBK1 b - - 6 28")?;

        assert_eq!(
            nota_da_v13(&posicao, Cor::Brancas),
            -nota_da_v13(&posicao, Cor::Pretas)
        );
        Ok(())
    }

    // v13 R4: a busca da v13 usa a nota nova, e a da v12 não.
    #[test]
    fn a_v13_pensa_com_a_nota_nova() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("6k1/5p1p/8/8/8/3Q4/1B6/4K1R1 b - - 0 1")?;
        let rapido = |ajustes| Ajustes {
            rodadas: 1,
            ..ajustes
        };

        let da_v12 = refletir(&posicao, rapido(AJUSTES_DA_V12)).valor;
        let da_v13 = refletir(&posicao, rapido(AJUSTES_DA_V13)).valor;

        assert_ne!(da_v12, da_v13);
        Ok(())
    }

    // v13 R5: no lance 28 da partida perdida pela v12, ela não pega o cavalo com Dxb5.
    #[test]
    fn nao_pega_o_cavalo_com_o_rei_aberto() -> Result<(), Erro> {
        let posicao =
            Posicao::de_fen("r3r1k1/1pp2p2/1p2b2p/nNqp4/8/3P3P/2P2PP1/B1Q1RBK1 b - - 6 28")?;
        let mut jogador = NaoJogaForaAVitoria::com_ajustes(0, AJUSTES_DA_V13);

        let lance = jogador.escolher(&posicao).map(|lance| lance.to_string());

        assert_ne!(lance.as_deref(), Some("c5b5"));
        Ok(())
    }
}
