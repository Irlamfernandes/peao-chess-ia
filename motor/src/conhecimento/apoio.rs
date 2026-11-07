//! v10 · O resto dos livros: ponto de apoio do cavalo, peão atrasado, cravada contra o rei e a
//! dama que sai cedo. Fontes na ficha da v10 em `docs/ENSINAMENTOS.md`.

use std::iter;

use crate::conhecimento::pensar::{AJUSTES_DA_V9, Ajustes};
use crate::conhecimento::posicional::nota;
use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// Cavalo num ponto de apoio avançado (*Estratégias* p. 42 e 80): `[fora, no apoio]`.
const PONTO_DE_APOIO: [i32; 2] = [0, 20];

/// O apoio defendido por um peão próprio vale mais: `[sem defesa, com defesa]`.
const APOIO_DEFENDIDO: [i32; 2] = [0, 10];

/// Peão atrasado numa coluna sem peão adversário à frente (*Estratégias* p. 119 e 123).
const PEAO_ATRASADO: [i32; 2] = [0, -12];

/// Peça cravada contra o próprio rei (*Táticas* p. 39).
const CRAVADA: i32 = -15;

/// Dama fora de casa com exatamente uma peça menor em casa (*Estratégias* p. 72); com duas ou
/// mais, a nota da v7 já tira os pontos.
const DAMA_CEDO_COM_UMA_EM_CASA: [i32; 2] = [0, -20];

/// A partir de que fileira, contada do próprio lado, a casa está na metade do adversário.
const METADE_DO_ADVERSARIO: u8 = 4;

/// As oito direções a partir do rei, e quem crava em cada uma.
const LINHAS_DO_REI: [((i8, i8), [TipoDePeca; 2]); 8] = [
    ((0, 1), [TipoDePeca::Torre, TipoDePeca::Dama]),
    ((0, -1), [TipoDePeca::Torre, TipoDePeca::Dama]),
    ((1, 0), [TipoDePeca::Torre, TipoDePeca::Dama]),
    ((-1, 0), [TipoDePeca::Torre, TipoDePeca::Dama]),
    ((1, 1), [TipoDePeca::Bispo, TipoDePeca::Dama]),
    ((1, -1), [TipoDePeca::Bispo, TipoDePeca::Dama]),
    ((-1, 1), [TipoDePeca::Bispo, TipoDePeca::Dama]),
    ((-1, -1), [TipoDePeca::Bispo, TipoDePeca::Dama]),
];

/// Os ajustes com que a v10 joga: a busca da v9, com a nota da v10 (v10 R5).
pub const AJUSTES_DA_V10: Ajustes = Ajustes {
    avaliacao: nota_da_v10,
    ..AJUSTES_DA_V9
};

/// A nota da v7 mais os termos da v10 de cada lado: simétrica, como a da v7 (v10 R5).
#[must_use]
pub fn nota_da_v10(posicao: &Posicao, eu: Cor) -> i32 {
    let pecas: Vec<_> = posicao.tabuleiro.pecas().collect();
    nota(posicao, eu) + termos_entre(&posicao.tabuleiro, &pecas, eu)
        - termos_entre(&posicao.tabuleiro, &pecas, eu.oposta())
}

/// O que a v10 acrescenta para uma cor (v10 R1 a R4).
#[must_use]
pub fn termos_da_v10(posicao: &Posicao, cor: Cor) -> i32 {
    let pecas: Vec<_> = posicao.tabuleiro.pecas().collect();
    termos_entre(&posicao.tabuleiro, &pecas, cor)
}

/// Os termos de uma cor, com as peças do tabuleiro já listadas uma vez só.
fn termos_entre(tabuleiro: &Tabuleiro, pecas: &[(Casa, Peca)], cor: Cor) -> i32 {
    let minhas: Vec<_> = pecas
        .iter()
        .copied()
        .filter(|(_, peca)| peca.cor == cor)
        .collect();
    let peoes = |dono| -> Vec<Casa> {
        pecas
            .iter()
            .filter(|&&(_, peca)| peca == Peca::nova(TipoDePeca::Peao, dono))
            .map(|&(casa, _)| casa)
            .collect()
    };
    let lado = Lado {
        cor,
        meus_peoes: peoes(cor),
        peoes_dele: peoes(cor.oposta()),
    };
    let por_peca: i32 = minhas
        .iter()
        .map(|&(casa, peca)| TERMOS[peca.tipo.indice()](&lado, casa))
        .sum();
    por_peca + cravadas(tabuleiro, cor) + dama_cedo(&minhas)
}

/// O que se precisa saber dos peões para dar nota às peças de uma cor.
struct Lado {
    cor: Cor,
    meus_peoes: Vec<Casa>,
    peoes_dele: Vec<Casa>,
}

impl Lado {
    /// A fileira contada do lado desta cor: a primeira fileira dela é a 0.
    fn fileira(&self, casa: Casa) -> u8 {
        [casa.fileira(), 7 - casa.fileira()][self.cor.indice()]
    }

    /// Os peões nas colunas vizinhas à da casa.
    fn vizinhos(peoes: &[Casa], casa: Casa) -> impl Iterator<Item = Casa> + '_ {
        peoes
            .iter()
            .copied()
            .filter(move |peao| peao.coluna().abs_diff(casa.coluna()) == 1)
    }
}

/// O termo de cada tipo, na ordem de [`TipoDePeca::indice`]: só o cavalo e o peão têm.
const TERMOS: [fn(&Lado, Casa) -> i32; 6] = [
    |_, _| 0,
    |_, _| 0,
    |_, _| 0,
    |_, _| 0,
    ponto_de_apoio,
    peao_atrasado,
];

/// O cavalo na metade do adversário, numa casa que nenhum peão inimigo alcança (v10 R1).
fn ponto_de_apoio(lado: &Lado, casa: Casa) -> i32 {
    let fileira = lado.fileira(casa);
    let expulsavel =
        Lado::vizinhos(&lado.peoes_dele, casa).any(|peao| lado.fileira(peao) > fileira);
    let no_apoio = [fileira >= METADE_DO_ADVERSARIO, !expulsavel] == [true; 2];
    let defendido =
        Lado::vizinhos(&lado.meus_peoes, casa).any(|peao| lado.fileira(peao) + 1 == fileira);
    PONTO_DE_APOIO[usize::from(no_apoio)]
        + APOIO_DEFENDIDO[usize::from([no_apoio, defendido] == [true; 2])]
}

/// O peão cujos vizinhos estão todos à frente, numa coluna sem peão adversário à frente
/// (v10 R2). Sem vizinhos, é isolado, e a nota da v7 já conta.
fn peao_atrasado(lado: &Lado, casa: Casa) -> i32 {
    let fileira = lado.fileira(casa);
    let vizinhos: Vec<_> = Lado::vizinhos(&lado.meus_peoes, casa).collect();
    let todos_a_frente = vizinhos.iter().all(|&peao| lado.fileira(peao) > fileira);
    let coluna_aberta = !lado
        .peoes_dele
        .iter()
        .any(|peao| (peao.coluna() == casa.coluna()) & (lado.fileira(*peao) > fileira));
    let atrasado = [!vizinhos.is_empty(), todos_a_frente, coluna_aberta] == [true; 3];
    PEAO_ATRASADO[usize::from(atrasado)]
}

/// As peças cravadas contra o próprio rei, por bispo, torre ou dama inimigos (v10 R3).
fn cravadas(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    tabuleiro.casa_do_rei(cor).map_or(0, |rei| {
        let quantas = LINHAS_DO_REI
            .iter()
            .filter(|&&(direcao, cravadores)| {
                cravada_na_linha(tabuleiro, rei, cor, direcao, cravadores)
            })
            .count();
        CRAVADA * i32::try_from(quantas).unwrap_or_default()
    })
}

/// Na linha a partir do rei, a primeira peça é minha e a segunda é um cravador dele?
fn cravada_na_linha(
    tabuleiro: &Tabuleiro,
    rei: Casa,
    cor: Cor,
    (colunas, fileiras): (i8, i8),
    cravadores: [TipoDePeca; 2],
) -> bool {
    let mut pecas = iter::successors(rei.deslocada(colunas, fileiras), |casa| {
        casa.deslocada(colunas, fileiras)
    })
    .filter_map(|casa| tabuleiro.peca_em(casa));
    let primeira_minha = pecas.next().is_some_and(|peca| peca.cor == cor);
    let segunda_cravadora = pecas
        .next()
        .is_some_and(|peca| (peca.cor != cor) & cravadores.contains(&peca.tipo));
    [primeira_minha, segunda_cravadora] == [true; 2]
}

/// A dama fora de casa com uma peça menor ainda em casa (v10 R4).
fn dama_cedo(minhas: &[(Casa, Peca)]) -> i32 {
    let inicial = Tabuleiro::inicial();
    let em_casa = |&&(casa, peca): &&(Casa, Peca)| inicial.peca_em(casa) == Some(peca);
    let menores_em_casa = minhas
        .iter()
        .filter(|(_, peca)| matches!(peca.tipo, TipoDePeca::Cavalo | TipoDePeca::Bispo))
        .filter(em_casa)
        .count();
    let damas: Vec<_> = minhas
        .iter()
        .filter(|(_, peca)| peca.tipo == TipoDePeca::Dama)
        .collect();
    let fora_de_casa = !damas.is_empty() && !damas.iter().any(em_casa);
    DAMA_CEDO_COM_UMA_EM_CASA[usize::from([fora_de_casa, menores_em_casa == 1] == [true; 2])]
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conhecimento::pensar::{AJUSTES_DA_V9, refletir};
    use crate::regras::cor::Cor;

    type Erro = Box<dyn std::error::Error>;

    /// Os termos da v10 para as brancas, numa posição com as brancas jogando.
    fn das_brancas(pecas: &str) -> Result<i32, Erro> {
        Ok(termos_da_v10(
            &Posicao::de_fen(&format!("{pecas} w - - 0 1"))?,
            Cor::Brancas,
        ))
    }

    // v10 R1: o cavalo no ponto de apoio vale mais que onde um peão pode expulsá-lo.
    #[test]
    fn o_cavalo_no_ponto_de_apoio_vale_mais() -> Result<(), Erro> {
        let no_apoio = das_brancas("4k3/8/8/3N4/8/8/8/4K3")?;
        let expulsavel = das_brancas("4k3/2p5/8/3N4/8/8/8/4K3")?;
        let em_casa = das_brancas("4k3/8/8/8/8/8/8/3NK3")?;

        assert!(no_apoio > expulsavel);
        assert!(no_apoio > em_casa);
        Ok(())
    }

    // v10 R1: com um peão próprio defendendo, o apoio vale mais.
    #[test]
    fn o_peao_que_defende_o_apoio_vale_mais() -> Result<(), Erro> {
        let defendido = das_brancas("4k3/8/8/3N4/4P3/8/8/4K3")?;
        let sozinho = das_brancas("4k3/8/8/3N4/8/4P3/8/4K3")?;

        assert!(defendido > sozinho);
        Ok(())
    }

    // v10 R2: o peão de c2, atrás do vizinho de b4, numa coluna sem peão preto, é fraco.
    #[test]
    fn o_peao_atrasado_numa_coluna_aberta_e_fraco() -> Result<(), Erro> {
        let atrasado = das_brancas("4k3/8/8/8/1P6/8/2P5/4K3")?;
        let lado_a_lado = das_brancas("4k3/8/8/8/8/8/1PP5/4K3")?;

        assert!(atrasado < lado_a_lado);
        Ok(())
    }

    // v10 R2: com um peão preto na frente, a coluna não está aberta, e não conta.
    #[test]
    fn com_peao_adversario_na_frente_nao_conta() -> Result<(), Erro> {
        let coberto = das_brancas("4k3/2p5/8/8/1P6/8/2P5/4K3")?;
        let lado_a_lado = das_brancas("4k3/2p5/8/8/8/8/1PP5/4K3")?;

        assert_eq!(coberto, lado_a_lado);
        Ok(())
    }

    // v10 R3: o cavalo cravado pelo bispo contra o rei perde pontos.
    #[test]
    fn a_peca_cravada_no_rei_perde_pontos() -> Result<(), Erro> {
        let cravado = das_brancas("4k3/8/8/b7/8/8/3N4/4K3")?;
        let livre = das_brancas("4k3/8/8/b7/8/8/5N2/4K3")?;
        let sem_bispo = das_brancas("4k3/8/8/8/8/8/3N4/4K3")?;

        assert!(cravado < livre);
        assert_eq!(livre, sem_bispo);
        Ok(())
    }

    // v10 R4: a dama fora de casa com só o bispo de f1 em casa perde pontos.
    #[test]
    fn a_dama_cedo_conta_com_uma_peca_em_casa() -> Result<(), Erro> {
        let fora = das_brancas("rnbqkbnr/pppppppp/8/8/5B2/2NQ1N2/PPP1PPPP/R3KB1R")?;
        let em_casa = das_brancas("rnbqkbnr/pppppppp/8/8/5B2/2N2N2/PPP1PPPP/R2QKB1R")?;
        let todas_fora = das_brancas("rnbqkbnr/pppppppp/8/8/2B2B2/2NQ1N2/PPP1PPPP/R3K2R")?;

        assert!(fora < em_casa);
        assert_eq!(todas_fora, em_casa);
        Ok(())
    }

    // v10 R5: a mesma posição vista pelos dois lados dá notas opostas.
    #[test]
    fn a_nota_da_v10_e_simetrica() -> Result<(), Erro> {
        let posicao = Posicao::de_fen("r3k2r/pp3ppp/2n5/3N4/b3P3/2P5/P2N1PPP/R2QK2R w KQkq - 0 1")?;

        assert_eq!(
            nota_da_v10(&posicao, Cor::Brancas),
            -nota_da_v10(&posicao, Cor::Pretas)
        );
        Ok(())
    }

    // v10 R5: a busca da v10 usa a nota nova.
    #[test]
    fn a_v10_pensa_com_a_nota_nova() -> Result<(), Erro> {
        // O cavalo preto está cravado pela torre: só a nota da v10 vê isso.
        let posicao = Posicao::de_fen("4k3/4n3/8/8/8/8/8/K3R3 w - - 0 1")?;
        let rapido = |ajustes| crate::conhecimento::pensar::Ajustes {
            rodadas: 1,
            ..ajustes
        };

        let da_v9 = refletir(&posicao, rapido(AJUSTES_DA_V9)).valor;
        let da_v10 = refletir(&posicao, rapido(AJUSTES_DA_V10)).valor;

        assert_ne!(da_v9, da_v10);
        Ok(())
    }
}
