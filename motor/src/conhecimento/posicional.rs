//! v7 · A nota da posição inteira, em centipeões (o pacote dos três livros, decisão 0015).
//!
//! Fontes: *Xadrez Vitorioso* (*Estratégias*, *Táticas* e *Aberturas*), com as páginas de cada
//! ensinamento na ficha da v7 em `docs/ENSINAMENTOS.md`. Os livros dizem o que é bom; os pesos
//! (quanto vale) são nossos, escolhidos para que o material decida quase sempre.

use crate::conhecimento::material::{pontos, valor};
use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::movimento::{casa_atacada, destinos};
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::tabuleiro::Tabuleiro;

/// Quantos centipeões vale um ponto do livro (100 = um peão).
const CENTIPEOES_POR_PONTO: i32 = 100;

/// O material dos dois lados na posição inicial: 39 pontos cada.
const MATERIAL_INICIAL_DOS_DOIS: i32 = 78;

/// Peão numa das 4 casas centrais, d4, e4, d5 e e5 (*Aberturas* p. 38): `[fora, dentro]`.
const PEAO_NO_CENTRO: [i32; 2] = [0, 20];

/// Cavalo ou bispo: `[fora do centro, no centro de 16 casas, nas 4 casas centrais]`.
const MENOR_NO_CENTRO: [i32; 3] = [0, 8, 15];

/// Cavalo ou bispo fora da casa inicial (*Aberturas* p. 37): `[em casa, desenvolvido]`.
const DESENVOLVIDA: [i32; 2] = [0, 10];

/// Cavalo nas duas primeiras fileiras dele (*Estratégias* p. 43): `[à frente, atrás]`.
const CAVALO_ATRAS: [i32; 2] = [0, -10];

/// Dama fora de casa com 2 ou mais peças menores ainda em casa (*Estratégias* p. 72).
const DAMA_CEDO: [i32; 2] = [0, -20];

/// Quantas peças menores em casa fazem a dama fora de casa ser "cedo".
const MENORES_EM_CASA_PARA_A_DAMA_ESPERAR: usize = 2;

/// Rei rocado, nas casas de roque da primeira fileira (*Aberturas* p. 78): `[não, sim]`.
const REI_ROCADO: [i32; 2] = [0, 30];

/// Cada peão na frente do rei rocado (*Táticas* p. 59).
const PEAO_NA_FRENTE_DO_REI: i32 = 10;

/// Rei nas colunas d ou e com damas no tabuleiro (*Táticas* p. 59): `[fora, no centro]`.
const REI_NO_CENTRO: [i32; 2] = [0, -20];

/// No final, o rei perto do centro (*Estratégias* p. 69): o máximo e quanto perde por casa.
const REI_ATIVO_NO_FINAL: i32 = 30;
const REI_ATIVO_POR_CASA_DE_DISTANCIA: i32 = 6;

/// Torre pela coluna: `[[aberta, semiaberta], [com peão meu, com peão meu]]`, por ter peão meu
/// e peão dele na coluna (*Estratégias* p. 59, *Aberturas* p. 79).
const TORRE_NA_COLUNA: [[i32; 2]; 2] = [[20, 10], [0, 0]];

/// Torre na sétima fileira, a segunda do adversário (*Táticas* p. 75).
const TORRE_NA_SETIMA: [i32; 2] = [0, 20];

/// Bispo: cada casa que alcança, e cada peão próprio na cor dele (*Estratégias* p. 52–53).
const BISPO_POR_CASA_ALCANCADA: i32 = 2;
const BISPO_POR_PEAO_NA_COR_DELE: i32 = -4;

/// Par de bispos, metade para cada bispo (*Táticas* p. 208): `[sem par, com par]`.
const METADE_DO_PAR_DE_BISPOS: [i32; 2] = [0, 15];

/// Peão dobrado (com outro peão meu atrás na coluna) e isolado (*Estratégias* p. 119).
const PEAO_DOBRADO: [i32; 2] = [0, -15];
const PEAO_ISOLADO: [i32; 2] = [0, -15];

/// Peão passado, pela fileira que alcançou, contada do lado dele (*Táticas* p. 85–86).
const PEAO_PASSADO: [i32; 8] = [0, 10, 15, 25, 40, 60, 90, 0];

/// Peça (não peão, não rei) sem defesa (*Táticas* p. 18 e 24): `[defendida, sem defesa]`.
const SEM_DEFESA: [i32; 2] = [0, -10];

/// Que peças contam como "peça" para a defesa, na ordem de [`TipoDePeca::indice`].
const PRECISA_DE_DEFESA: [bool; 6] = [false, true, true, true, true, false];

/// O material das peças (sem peões) que ainda deixa a partida no final: uma torre e uma
/// peça menor de cada lado (*Estratégias* p. 69).
const PECAS_DO_FINAL: u32 = 8;

/// As casas de roque do rei, pelas colunas: b, c, g e h.
const COLUNAS_DO_ROQUE: [bool; 8] = [false, true, true, false, false, false, true, true];

/// Uma parte da nota de uma peça, pelo tipo (padrão Strategy, tabela de despacho).
type Termo = fn(&Lado, Casa, Peca) -> i32;

/// Os termos de cada tipo, na ordem de [`TipoDePeca::indice`]: rei, dama, torre, bispo,
/// cavalo e peão.
const TERMOS: [Termo; 6] = [
    termo_do_rei,
    termo_da_dama,
    termo_da_torre,
    termo_do_bispo,
    termo_do_cavalo,
    termo_do_peao,
];

/// O material da cor em centipeões: os valores da v1 × 100 (v7 R1).
#[must_use]
pub fn material(tabuleiro: &Tabuleiro, cor: Cor) -> i32 {
    em_centipeoes(pontos(tabuleiro, cor))
}

/// A nota da posição para `eu`, em centipeões: o que é bom para mim menos o que é bom para o
/// adversário, mais as trocas quando alguém está à frente (v7 R1 a R10).
#[must_use]
pub fn nota(posicao: &Posicao, eu: Cor) -> i32 {
    let comum = Comum::de(posicao);
    nota_do_lado(&comum, eu) - nota_do_lado(&comum, eu.oposta()) + trocas(posicao, eu)
}

/// Pontos do livro em centipeões.
fn em_centipeoes(pontos: u32) -> i32 {
    i32::try_from(pontos).unwrap_or_default() * CENTIPEOES_POR_PONTO
}

/// O que vale para os dois lados, calculado uma vez por nota: as peças, as casas iniciais, se
/// é final e onde estão os peões.
struct Comum<'a> {
    posicao: &'a Posicao,
    pecas: Vec<(Casa, Peca)>,
    inicial: Tabuleiro,
    no_final: bool,
    peoes: [Vec<Casa>; 2],
}

impl<'a> Comum<'a> {
    fn de(posicao: &'a Posicao) -> Self {
        let pecas: Vec<_> = posicao.tabuleiro.pecas().collect();
        let peoes_da = |cor| {
            pecas
                .iter()
                .filter(|&&(_, peca)| peca == Peca::nova(TipoDePeca::Peao, cor))
                .map(|&(casa, _)| casa)
                .collect()
        };
        let peoes = [peoes_da(Cor::Brancas), peoes_da(Cor::Pretas)];
        Self {
            posicao,
            inicial: Tabuleiro::inicial(),
            no_final: no_final(&pecas),
            peoes,
            pecas,
        }
    }
}

/// O que uma cor precisa saber da posição para dar nota às próprias peças.
struct Lado<'a> {
    comum: &'a Comum<'a>,
    cor: Cor,
    menores_em_casa: usize,
    bispos: usize,
}

/// A nota das peças de uma cor.
fn nota_do_lado(comum: &Comum, cor: Cor) -> i32 {
    let lado = Lado::de(comum, cor);
    comum
        .pecas
        .iter()
        .filter(|&&(_, peca)| peca.cor == cor)
        .map(|&(casa, peca)| nota_da_peca(&lado, casa, peca))
        .sum()
}

impl<'a> Lado<'a> {
    fn de(comum: &'a Comum<'a>, cor: Cor) -> Self {
        let minhas = || {
            comum
                .pecas
                .iter()
                .filter(move |&&(_, peca)| peca.cor == cor)
        };
        let menores_em_casa = minhas()
            .filter(|&&(_, peca)| e_menor(peca))
            .filter(|&&(casa, peca)| comum.inicial.peca_em(casa) == Some(peca))
            .count();
        let bispos = minhas()
            .filter(|&&(_, peca)| peca.tipo == TipoDePeca::Bispo)
            .count();
        Self {
            comum,
            cor,
            menores_em_casa,
            bispos,
        }
    }

    /// A fileira contada do lado desta cor: a primeira fileira dela é a 0.
    fn fileira(&self, casa: Casa) -> u8 {
        [casa.fileira(), 7 - casa.fileira()][self.cor.indice()]
    }

    /// Os peões de uma cor, com a casa.
    fn peoes(&self, cor: Cor) -> impl Iterator<Item = Casa> + '_ {
        self.comum.peoes[cor.indice()].iter().copied()
    }

    /// A peça saiu da casa onde começou?
    fn desenvolvida(&self, casa: Casa, peca: Peca) -> bool {
        self.comum.inicial.peca_em(casa) != Some(peca)
    }
}

/// O material de cada peça e os termos do tipo dela, menos a falta de defesa (v7 R8).
fn nota_da_peca(lado: &Lado, casa: Casa, peca: Peca) -> i32 {
    let sem_defesa = PRECISA_DE_DEFESA[peca.tipo.indice()]
        & !casa_atacada(&lado.comum.posicao.tabuleiro, casa, lado.cor);
    em_centipeoes(valor(peca.tipo))
        + TERMOS[peca.tipo.indice()](lado, casa, peca)
        + SEM_DEFESA[usize::from(sem_defesa)]
}

/// Cavalo ou bispo.
fn e_menor(peca: Peca) -> bool {
    matches!(peca.tipo, TipoDePeca::Cavalo | TipoDePeca::Bispo)
}

/// Sem damas, ou com no máximo uma torre e uma peça menor de cada lado além dos peões (v7 R9).
fn no_final(pecas: &[(Casa, Peca)]) -> bool {
    let sem_damas = !pecas.iter().any(|(_, peca)| peca.tipo == TipoDePeca::Dama);
    let poucas_pecas = [Cor::Brancas, Cor::Pretas]
        .iter()
        .all(|&cor| pecas_sem_peoes(pecas, cor) <= PECAS_DO_FINAL);
    sem_damas | poucas_pecas
}

/// Os pontos das peças da cor, sem contar os peões.
fn pecas_sem_peoes(pecas: &[(Casa, Peca)], cor: Cor) -> u32 {
    pecas
        .iter()
        .filter(|(_, peca)| peca.cor == cor)
        .filter(|(_, peca)| peca.tipo != TipoDePeca::Peao)
        .map(|(_, peca)| valor(peca.tipo))
        .sum()
}

/// Nas 4 casas centrais (d4, e4, d5, e5)?
fn no_centro(casa: Casa) -> bool {
    (3..=4).contains(&casa.coluna()) & (3..=4).contains(&casa.fileira())
}

/// No centro de 16 casas (c3 a f6)?
fn no_centro_maior(casa: Casa) -> bool {
    (2..=5).contains(&casa.coluna()) & (2..=5).contains(&casa.fileira())
}

/// Quão perto do centro, para cavalos e bispos: 0 fora, 1 no centro de 16 casas, 2 nas 4 (v7 R2).
fn centralidade(casa: Casa) -> usize {
    usize::from(no_centro_maior(casa)) + usize::from(no_centro(casa))
}

/// Cavalo: centro, desenvolvimento e as duas primeiras fileiras (v7 R2 e R3).
fn termo_do_cavalo(lado: &Lado, casa: Casa, peca: Peca) -> i32 {
    MENOR_NO_CENTRO[centralidade(casa)]
        + DESENVOLVIDA[usize::from(lado.desenvolvida(casa, peca))]
        + CAVALO_ATRAS[usize::from(lado.fileira(casa) <= 1)]
}

/// Bispo: centro, desenvolvimento, diagonais livres, bispo ruim e par de bispos (v7 R2, R3 e R6).
fn termo_do_bispo(lado: &Lado, casa: Casa, peca: Peca) -> i32 {
    let alcance = i32::try_from(destinos(lado.comum.posicao, casa, peca).len()).unwrap_or_default();
    let cor_da_casa = (casa.coluna() + casa.fileira()) % 2;
    let peoes_na_cor = lado
        .peoes(lado.cor)
        .filter(|peao| (peao.coluna() + peao.fileira()) % 2 == cor_da_casa)
        .count();
    MENOR_NO_CENTRO[centralidade(casa)]
        + DESENVOLVIDA[usize::from(lado.desenvolvida(casa, peca))]
        + BISPO_POR_CASA_ALCANCADA * alcance
        + BISPO_POR_PEAO_NA_COR_DELE * i32::try_from(peoes_na_cor).unwrap_or_default()
        + METADE_DO_PAR_DE_BISPOS[usize::from(lado.bispos >= 2)]
}

/// Torre: coluna aberta ou semiaberta e sétima fileira (v7 R5).
fn termo_da_torre(lado: &Lado, casa: Casa, _peca: Peca) -> i32 {
    let na_coluna = |cor| lado.peoes(cor).any(|peao| peao.coluna() == casa.coluna());
    let meu = usize::from(na_coluna(lado.cor));
    let dele = usize::from(na_coluna(lado.cor.oposta()));
    TORRE_NA_COLUNA[meu][dele] + TORRE_NA_SETIMA[usize::from(lado.fileira(casa) == 6)]
}

/// Dama: fora de casa cedo demais (v7 R3).
fn termo_da_dama(lado: &Lado, casa: Casa, peca: Peca) -> i32 {
    let fora_de_casa = usize::from(lado.desenvolvida(casa, peca));
    let menores_esperando =
        usize::from(lado.menores_em_casa >= MENORES_EM_CASA_PARA_A_DAMA_ESPERAR);
    DAMA_CEDO[fora_de_casa * menores_esperando]
}

/// Rei: seguro antes do final, ativo no final (v7 R4 e R9).
fn termo_do_rei(lado: &Lado, casa: Casa, peca: Peca) -> i32 {
    const FASES: [Termo; 2] = [rei_antes_do_final, rei_no_final];
    FASES[usize::from(lado.comum.no_final)](lado, casa, peca)
}

/// Antes do final (com damas): rocado atrás dos peões vale mais; no centro, perde (v7 R4).
fn rei_antes_do_final(lado: &Lado, casa: Casa, _peca: Peca) -> i32 {
    let rocado = (lado.fileira(casa) == 0) & COLUNAS_DO_ROQUE[usize::from(casa.coluna())];
    let na_frente = lado
        .peoes(lado.cor)
        .filter(|peao| peao.coluna().abs_diff(casa.coluna()) <= 1)
        .filter(|&peao| (1..=2).contains(&(lado.fileira(peao).wrapping_sub(lado.fileira(casa)))))
        .count();
    let escudo = PEAO_NA_FRENTE_DO_REI * i32::try_from(na_frente).unwrap_or_default();
    REI_ROCADO[usize::from(rocado)]
        + escudo * i32::from(rocado)
        + REI_NO_CENTRO[usize::from((3..=4).contains(&casa.coluna()))]
}

/// No final: quanto mais perto do centro, melhor (v7 R9).
fn rei_no_final(_lado: &Lado, casa: Casa, _peca: Peca) -> i32 {
    let distancia = |posicao: u8| 3_u8.saturating_sub(posicao).max(posicao.saturating_sub(4));
    let ate_o_centro = distancia(casa.coluna()).max(distancia(casa.fileira()));
    REI_ATIVO_NO_FINAL - REI_ATIVO_POR_CASA_DE_DISTANCIA * i32::from(ate_o_centro)
}

/// Peão: centro, dobrado, isolado e passado (v7 R2 e R7).
fn termo_do_peao(lado: &Lado, casa: Casa, _peca: Peca) -> i32 {
    let fileira = lado.fileira(casa);
    let dobrado = lado
        .peoes(lado.cor)
        .any(|peao| (peao.coluna() == casa.coluna()) & (lado.fileira(peao) < fileira));
    let isolado = !lado
        .peoes(lado.cor)
        .any(|peao| peao.coluna().abs_diff(casa.coluna()) == 1);
    let passado = !lado
        .peoes(lado.cor.oposta())
        .any(|peao| (peao.coluna().abs_diff(casa.coluna()) <= 1) & (lado.fileira(peao) > fileira));
    PEAO_NO_CENTRO[usize::from(no_centro(casa))]
        + PEAO_DOBRADO[usize::from(dobrado)]
        + PEAO_ISOLADO[usize::from(isolado)]
        + [0, PEAO_PASSADO[usize::from(fileira)]][usize::from(passado)]
}

/// À frente em material, cada ponto a menos no tabuleiro vale 1 centipeão; atrás, o contrário
/// (a v6, v7 R10).
fn trocas(posicao: &Posicao, eu: Cor) -> i32 {
    let meus = material(&posicao.tabuleiro, eu);
    let dele = material(&posicao.tabuleiro, eu.oposta());
    let no_tabuleiro = (meus + dele) / CENTIPEOES_POR_PONTO;
    (meus - dele).signum() * (MATERIAL_INICIAL_DOS_DOIS - no_tabuleiro).max(0)
}

#[cfg(test)]
mod testes {
    use super::*;

    type Erro = Box<dyn std::error::Error>;

    /// A nota das brancas na posição (as brancas ou as pretas jogando, tanto faz).
    fn das_brancas(fen: &str) -> Result<i32, Erro> {
        Ok(nota(
            &Posicao::de_fen(&format!("{fen} w - - 0 1"))?,
            Cor::Brancas,
        ))
    }

    // v7 R1: na posição inicial, os dois lados estão iguais.
    #[test]
    fn na_posicao_inicial_a_nota_e_zero() {
        assert_eq!(nota(&Posicao::inicial(), Cor::Brancas), 0);
    }

    // v7 R1: a mesma posição vista pelos dois lados dá notas opostas.
    #[test]
    fn a_nota_e_simetrica() -> Result<(), Erro> {
        let posicoes = [
            "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4",
            "4k3/8/P7/8/8/8/8/4K3 b - - 0 1",
            "3rk3/8/8/8/8/8/P7/3RK3 w - - 0 1",
        ];

        let somas: Vec<i32> = posicoes
            .iter()
            .map(|fen| Posicao::de_fen(fen))
            .collect::<Result<Vec<_>, _>>()?
            .iter()
            .map(|posicao| nota(posicao, Cor::Brancas) + nota(posicao, Cor::Pretas))
            .collect();

        assert_eq!(somas, [0, 0, 0]);
        Ok(())
    }

    // v7 R1: o material da v1, em centipeões (100 por ponto).
    #[test]
    fn o_material_vale_cem_por_ponto() {
        assert_eq!(material(&Tabuleiro::inicial(), Cor::Brancas), 3_900);
    }

    // v7 R2: o peão no centro vale mais (1.e4 contra 1.a3).
    #[test]
    fn o_peao_no_centro_vale_mais() -> Result<(), Erro> {
        let e4 = das_brancas("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR")?;
        let a3 = das_brancas("rnbqkbnr/pppppppp/8/8/8/P7/1PPPPPPP/RNBQKBNR")?;

        assert!(e4 > 0);
        assert!(e4 > a3);
        Ok(())
    }

    // v7 R2: o cavalo em e4 vale mais que em a4.
    #[test]
    fn a_peca_menor_no_centro_vale_mais() -> Result<(), Erro> {
        assert!(das_brancas("4k3/8/8/8/4N3/8/8/4K3")? > das_brancas("4k3/8/8/8/N7/8/8/4K3")?);
        Ok(())
    }

    // v7 R3: 1.Cf3 sobe a nota das brancas.
    #[test]
    fn desenvolver_as_pecas_menores_vale_mais() -> Result<(), Erro> {
        assert!(das_brancas("rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R")? > 0);
        Ok(())
    }

    // v7 R3: a dama fora de casa com as peças menores ainda em casa perde pontos.
    #[test]
    fn a_dama_cedo_perde_pontos() -> Result<(), Erro> {
        assert!(das_brancas("rnbqkbnr/pppppppp/8/7Q/8/8/PPPPPPPP/RNB1KBNR")? < 0);
        Ok(())
    }

    // v7 R3: o cavalo nas duas primeiras fileiras dele vale menos.
    #[test]
    fn cavalo_atras_perde_pontos() -> Result<(), Erro> {
        assert!(das_brancas("4k3/8/8/8/8/3N4/8/4K3")? > das_brancas("4k3/8/8/8/8/8/3N4/4K3")?);
        Ok(())
    }

    // v7 R4: com damas no tabuleiro, o rei rocado atrás dos peões vale mais que o rei em e1.
    #[test]
    fn o_rei_rocado_atras_dos_peoes_vale_mais() -> Result<(), Erro> {
        let rocado = das_brancas("r2qk2r/pppppppp/8/8/8/8/PPPPPPPP/R2Q1RK1")?;
        let em_casa = das_brancas("r2qk2r/pppppppp/8/8/8/8/PPPPPPPP/R2QK2R")?;

        assert!(rocado > em_casa);
        Ok(())
    }

    // v7 R4: com damas no tabuleiro, o rei no centro perde pontos.
    #[test]
    fn o_rei_no_centro_perde_pontos() -> Result<(), Erro> {
        assert!(das_brancas("3qk3/8/8/8/8/8/8/3Q2K1")? > das_brancas("3qk3/8/8/8/8/8/8/3QK3")?);
        Ok(())
    }

    // v7 R5: a torre na coluna aberta vale mais que atrás do próprio peão.
    #[test]
    fn torre_na_coluna_aberta_vale_mais() -> Result<(), Erro> {
        let aberta = das_brancas("4k3/pppp1ppp/8/8/8/8/PPPP1PPP/4RK2")?;
        let fechada = das_brancas("4k3/pppp1ppp/8/8/8/8/PPPP1PPP/R4K2")?;

        assert!(aberta > fechada);
        Ok(())
    }

    // v7 R5: na mesma coluna aberta, a torre na sétima vale mais.
    #[test]
    fn torre_na_setima_vale_mais() -> Result<(), Erro> {
        let setima = das_brancas("4k3/R7/8/8/8/8/8/4K3")?;
        let sexta = das_brancas("4k3/8/R7/8/8/8/8/4K3")?;

        assert_eq!(setima - sexta, 20);
        Ok(())
    }

    // v7 R6: o bispo de c1 com a diagonal livre (o peão em d3) vale mais que preso (em d2).
    #[test]
    fn bispo_com_diagonal_livre_vale_mais() -> Result<(), Erro> {
        let livre = das_brancas("4k3/8/8/8/8/3P4/1P6/2B1K3")?;
        let preso = das_brancas("4k3/8/8/8/8/8/1P1P4/2B1K3")?;

        assert!(livre > preso);
        Ok(())
    }

    // v7 R6: o bispo das casas escuras com os próprios peões nas escuras vale menos.
    #[test]
    fn bispo_ruim_vale_menos() -> Result<(), Erro> {
        let bom = das_brancas("4k3/8/8/8/8/1P1P4/8/2B1K3")?;
        let ruim = das_brancas("4k3/8/8/8/8/P1P5/8/2B1K3")?;

        assert!(bom > ruim);
        Ok(())
    }

    // v7 R6: dois bispos valem mais que bispo e cavalo.
    #[test]
    fn o_par_de_bispos_vale_mais() -> Result<(), Erro> {
        assert!(das_brancas("4k3/8/8/8/8/8/8/2B1KB2")? > das_brancas("4k3/8/8/8/8/8/8/1NB1K3")?);
        Ok(())
    }

    // v7 R7: peões dobrados (e isolados) valem menos que lado a lado.
    #[test]
    fn peao_dobrado_perde_pontos() -> Result<(), Erro> {
        let dobrados = das_brancas("4k3/8/8/8/8/3P4/3P4/4K3")?;
        let juntos = das_brancas("4k3/8/8/8/8/2P5/3P4/4K3")?;

        assert!(juntos > dobrados);
        Ok(())
    }

    // v7 R7: peões isolados valem menos que vizinhos.
    #[test]
    fn peao_isolado_perde_pontos() -> Result<(), Erro> {
        assert!(das_brancas("4k3/8/8/8/8/8/PP6/4K3")? > das_brancas("4k3/8/8/8/8/8/P1P5/4K3")?);
        Ok(())
    }

    // v7 R7: o peão passado vale mais quanto mais avançado; barrado, deixa de ser passado.
    #[test]
    fn peao_passado_vale_mais_quanto_mais_avancado() -> Result<(), Erro> {
        let em_a6 = das_brancas("4k3/8/P7/8/8/8/8/4K3")?;
        let em_a3 = das_brancas("4k3/8/8/8/8/P7/8/4K3")?;
        let barrado = das_brancas("4k3/1p6/P7/8/8/8/8/4K3")?;
        let com_o_peao_preto_sem_barrar = das_brancas("4k3/7p/P7/8/8/8/8/4K3")?;

        assert!(em_a6 > em_a3);
        assert!(com_o_peao_preto_sem_barrar - barrado > 0);
        Ok(())
    }

    // v7 R8: o cavalo ao lado do rei (defendido) vale 10 a mais que sozinho.
    #[test]
    fn peca_sem_defesa_perde_pontos() -> Result<(), Erro> {
        let defendido = das_brancas("4k3/8/8/8/8/8/3N4/4K3")?;
        let sozinho = das_brancas("4k3/8/8/8/8/8/3N4/7K")?;

        assert_eq!(defendido - sozinho, 10);
        Ok(())
    }

    // v7 R9: no final, o rei no centro vale mais (e o rei dele na borda conta a favor).
    #[test]
    fn no_final_o_rei_no_centro_vale_mais() -> Result<(), Erro> {
        assert!(das_brancas("8/8/8/4k3/8/8/8/K7")? < 0);
        assert!(das_brancas("k7/8/8/8/3K4/8/8/8")? > 0);
        Ok(())
    }

    // v7 R9: com damas no tabuleiro, o rei no centro não ganha nada (e na coluna d perde).
    #[test]
    fn antes_do_final_o_rei_no_centro_nao_ganha() -> Result<(), Erro> {
        let no_centro = das_brancas("3qk3/8/8/8/3K4/8/8/3Q4")?;
        let na_borda = das_brancas("3qk3/8/8/8/K7/8/8/3Q4")?;

        assert!(no_centro <= na_borda);
        Ok(())
    }

    // v7 R10: à frente em material, com menos peças no tabuleiro a nota é maior (a v6).
    #[test]
    fn a_frente_trocar_continua_valendo() -> Result<(), Erro> {
        let trocadas = das_brancas("4k3/8/8/8/8/8/P7/4K3")?;
        let com_as_torres = das_brancas("3rk3/8/8/8/8/8/P7/3RK3")?;

        assert_eq!(trocadas - com_as_torres, 10);
        Ok(())
    }
}
