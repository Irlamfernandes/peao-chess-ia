//! Mapas de casas em 64 bits: um bit por casa (a1 é o bit 0, h8 o bit 63).
//!
//! Com eles, "quem ataca esta casa?" vira poucas operações de bits, em vez de andar casa a casa.
//! As tabelas são calculadas na compilação, a partir das mesmas direções das regras.

use std::iter;

use crate::regras::casa::Casa;
use crate::regras::cor::Cor;

/// Um conjunto de casas: o bit `n` ligado quer dizer que a casa de índice `n` está no conjunto.
pub type Mapa = u64;

/// Um passo de (colunas, fileiras).
pub type Direcao = (i8, i8);

/// As oito direções, na mesma ordem de `TODAS_AS_DIRECOES` do movimento das peças.
const DIRECOES: [Direcao; 8] = [
    (0, 1),
    (0, -1),
    (1, 0),
    (-1, 0),
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
];

/// Os saltos do cavalo.
const SALTOS: [Direcao; 8] = [
    (1, 2),
    (2, 1),
    (2, -1),
    (1, -2),
    (-1, -2),
    (-2, -1),
    (-2, 1),
    (-1, 2),
];

/// As direções da torre (índices em [`DIRECOES`]) e as do bispo.
const EM_LINHA: [usize; 4] = [0, 1, 2, 3];
const NA_DIAGONAL: [usize; 4] = [4, 5, 6, 7];

/// As casas que cada peça de passo curto alcança, de cada casa.
const CAVALO: [Mapa; 64] = tabela(&SALTOS, false);
const REI: [Mapa; 64] = tabela(&DIRECOES, false);

/// O peão ataca as duas diagonais da frente: `[brancas, pretas]`.
const PEAO: [[Mapa; 64]; 2] = [
    tabela(&[(-1, 1), (1, 1)], false),
    tabela(&[(-1, -1), (1, -1)], false),
];

/// Todas as casas de cada direção, a partir de cada casa, até a borda.
const RAIOS: [[Mapa; 64]; 8] = raios();

/// A casa de índice dado andando um passo, se não sair do tabuleiro.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "índices de 0 a 63 e passos de -2 a 2; o resultado é conferido antes de virar índice"
)]
const fn deslocada(indice: usize, (colunas, fileiras): Direcao) -> Option<usize> {
    let coluna = (indice % 8) as i8 + colunas;
    let fileira = (indice / 8) as i8 + fileiras;
    // Tabelas montadas na compilação: um `if` aqui não pesa na busca.
    if coluna < 0 || coluna > 7 || fileira < 0 || fileira > 7 {
        None
    } else {
        Some(fileira as usize * 8 + coluna as usize)
    }
}

/// O mapa das casas alcançadas a partir da origem, um passo ou repetindo até a borda.
const fn alcance(origem: usize, passos: &[Direcao], repetir: bool) -> Mapa {
    let mut mapa = 0;
    let mut indice = 0;
    while indice < passos.len() {
        let mut atual = deslocada(origem, passos[indice]);
        while let Some(casa) = atual {
            mapa |= 1 << casa;
            atual = if repetir {
                deslocada(casa, passos[indice])
            } else {
                None
            };
        }
        indice += 1;
    }
    mapa
}

/// A tabela de alcance de cada uma das 64 casas.
const fn tabela(passos: &[Direcao], repetir: bool) -> [Mapa; 64] {
    let mut mapas = [0; 64];
    let mut casa = 0;
    while casa < 64 {
        mapas[casa] = alcance(casa, passos, repetir);
        casa += 1;
    }
    mapas
}

/// Os raios de cada direção.
const fn raios() -> [[Mapa; 64]; 8] {
    let mut todos = [[0; 64]; 8];
    let mut direcao = 0;
    while direcao < 8 {
        todos[direcao] = tabela(&[DIRECOES[direcao]], true);
        direcao += 1;
    }
    todos
}

/// O bit da casa.
#[must_use]
pub const fn bit(casa: Casa) -> Mapa {
    1 << casa.indice()
}

/// As casas que um cavalo alcança.
#[must_use]
pub const fn saltos_do_cavalo(casa: Casa) -> Mapa {
    CAVALO[casa.indice()]
}

/// As casas em volta do rei.
#[must_use]
pub const fn passos_do_rei(casa: Casa) -> Mapa {
    REI[casa.indice()]
}

/// As casas que um peão da cor ataca.
#[must_use]
pub const fn ataques_do_peao(cor: Cor, casa: Casa) -> Mapa {
    PEAO[cor.indice()][casa.indice()]
}

/// O raio de uma direção até a primeira casa ocupada, inclusive.
#[must_use]
pub fn raio(casa: Casa, direcao: Direcao, ocupadas: Mapa) -> Mapa {
    raio_pelo_indice(casa, indice_da_direcao(direcao), ocupadas)
}

/// Torre e dama: as quatro linhas retas.
#[must_use]
pub fn ataques_em_linha(casa: Casa, ocupadas: Mapa) -> Mapa {
    EM_LINHA.iter().fold(0, |mapa, &direcao| {
        mapa | raio_pelo_indice(casa, direcao, ocupadas)
    })
}

/// Bispo e dama: as quatro diagonais.
#[must_use]
pub fn ataques_na_diagonal(casa: Casa, ocupadas: Mapa) -> Mapa {
    NA_DIAGONAL.iter().fold(0, |mapa, &direcao| {
        mapa | raio_pelo_indice(casa, direcao, ocupadas)
    })
}

/// A direção cresce o índice da casa (para cima ou para a direita)?
const fn crescente((colunas, fileiras): Direcao) -> bool {
    fileiras * 8 + colunas > 0
}

/// Onde a direção está em [`DIRECOES`].
fn indice_da_direcao(direcao: Direcao) -> usize {
    DIRECOES
        .iter()
        .position(|&outra| outra == direcao)
        .unwrap_or_default()
}

/// O raio cortado na primeira peça: o raio dela, além do bloqueio, sai do mapa. Uma casa
/// sentinela na ponta (h8 ou a1, que não têm raio para aquele lado) evita o caso sem bloqueio.
fn raio_pelo_indice(casa: Casa, direcao: usize, ocupadas: Mapa) -> Mapa {
    const PRIMEIROS: [fn(Mapa) -> u32; 2] = [
        |mapa| (mapa | 1).ilog2(),
        |mapa| (mapa | 1 << 63).trailing_zeros(),
    ];
    let inteiro = RAIOS[direcao][casa.indice()];
    let primeiro = PRIMEIROS[usize::from(crescente(DIRECOES[direcao]))](inteiro & ocupadas);
    inteiro ^ RAIOS[direcao][primeiro as usize]
}

/// As casas do mapa, da mais perto à mais longe da origem, andando na direção.
pub fn casas_pela_distancia(mapa: Mapa, direcao: Direcao) -> impl Iterator<Item = Casa> {
    const PROXIMAS: [fn(Mapa) -> u32; 2] = [Mapa::ilog2, Mapa::trailing_zeros];
    let proxima = PROXIMAS[usize::from(crescente(direcao))];
    iter::successors(Some(mapa).filter(|&mapa| mapa != 0), move |&restante| {
        Some(restante ^ 1 << proxima(restante)).filter(|&mapa| mapa != 0)
    })
    .filter_map(move |restante| casa_do_indice(proxima(restante)))
}

/// As casas do mapa, de a1 até h8.
#[must_use]
pub const fn casas(mapa: Mapa) -> CasasDoMapa {
    CasasDoMapa(mapa)
}

/// As casas de um mapa, de a1 até h8: a cada passo, tira o bit mais baixo. É o percurso mais
/// usado do motor (na nota, na rede e na geração dos lances), por isso não passa por
/// conferências.
#[derive(Debug, Clone)]
pub struct CasasDoMapa(Mapa);

impl Iterator for CasasDoMapa {
    type Item = Casa;

    #[expect(
        clippy::cast_possible_truncation,
        reason = "o bit mais baixo de um mapa vai de 0 a 63"
    )]
    fn next(&mut self) -> Option<Casa> {
        let restante = self.0;
        self.0 &= restante.wrapping_sub(1);
        (restante != 0).then(|| Casa::do_indice(restante.trailing_zeros() as u8))
    }
}

/// A casa de índice dado (de 0 a 63).
fn casa_do_indice(indice: u32) -> Option<Casa> {
    let indice = u8::try_from(indice).ok()?;
    Casa::de_coordenadas(indice % 8, indice / 8).ok()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::casa::Casa;
    use crate::regras::cor::Cor;

    type Erro = Box<dyn std::error::Error>;

    #[test]
    fn as_casas_do_mapa_vao_de_a1_a_h8() -> Result<(), Erro> {
        let mapa = mapa_de(&["h8", "a1", "e4", "d5", "b1"])?;

        let nomes: Vec<String> = casas(mapa).map(|casa| casa.to_string()).collect();

        assert_eq!(nomes, ["a1", "b1", "e4", "d5", "h8"]);
        assert_eq!(casas(0).next(), None);
        Ok(())
    }

    fn mapa_de(nomes: &[&str]) -> Result<Mapa, Erro> {
        nomes
            .iter()
            .try_fold(0, |mapa, nome| Ok(mapa | bit(Casa::de_texto(nome)?)))
    }

    fn casa(nome: &str) -> Result<Casa, Erro> {
        Ok(Casa::de_texto(nome)?)
    }

    // As tabelas nascem na compilação; refeitas agora, dão o mesmo resultado.
    #[test]
    fn as_tabelas_da_compilacao_sao_as_mesmas_de_agora() {
        let saltos = std::hint::black_box(&SALTOS);

        assert_eq!(tabela(saltos, false), CAVALO);
        assert_eq!(raios(), RAIOS);
    }

    #[test]
    fn o_cavalo_e_o_rei_no_canto() -> Result<(), Erro> {
        assert_eq!(saltos_do_cavalo(casa("a1")?), mapa_de(&["b3", "c2"])?);
        assert_eq!(passos_do_rei(casa("h8")?), mapa_de(&["g8", "g7", "h7"])?);
        Ok(())
    }

    #[test]
    fn o_peao_ataca_na_diagonal_da_frente() -> Result<(), Erro> {
        assert_eq!(
            ataques_do_peao(Cor::Brancas, casa("e4")?),
            mapa_de(&["d5", "f5"])?
        );
        assert_eq!(ataques_do_peao(Cor::Pretas, casa("a5")?), mapa_de(&["b4"])?);
        Ok(())
    }

    #[test]
    fn a_torre_para_na_primeira_peca_e_inclui_a_casa_dela() -> Result<(), Erro> {
        let ocupadas = mapa_de(&["d6", "b4"])?;

        assert_eq!(
            ataques_em_linha(casa("d4")?, ocupadas),
            mapa_de(&[
                "d5", "d6", "d3", "d2", "d1", "c4", "b4", "e4", "f4", "g4", "h4"
            ])?
        );
        Ok(())
    }

    #[test]
    fn o_bispo_para_na_primeira_peca_e_inclui_a_casa_dela() -> Result<(), Erro> {
        let ocupadas = mapa_de(&["f6", "b2"])?;

        assert_eq!(
            ataques_na_diagonal(casa("d4")?, ocupadas),
            mapa_de(&["e5", "f6", "c3", "b2", "c5", "b6", "a7", "e3", "f2", "g1"])?
        );
        Ok(())
    }

    // As casas de um raio saem na ordem da distância, como andando casa a casa.
    #[test]
    fn as_casas_do_raio_saem_pela_distancia() -> Result<(), Erro> {
        let para_baixo = casas_pela_distancia(mapa_de(&["d1", "d2", "d3"])?, (0, -1));
        let para_cima = casas_pela_distancia(mapa_de(&["d5", "d6"])?, (0, 1));

        assert_eq!(
            para_baixo.collect::<Vec<_>>(),
            [casa("d3")?, casa("d2")?, casa("d1")?]
        );
        assert_eq!(para_cima.collect::<Vec<_>>(), [casa("d5")?, casa("d6")?]);
        Ok(())
    }

    #[test]
    fn o_raio_numa_direcao_para_no_bloqueio() -> Result<(), Erro> {
        let ocupadas = mapa_de(&["d6"])?;

        assert_eq!(raio(casa("d4")?, (0, 1), ocupadas), mapa_de(&["d5", "d6"])?);
        assert_eq!(
            raio(casa("d4")?, (-1, -1), ocupadas),
            mapa_de(&["c3", "b2", "a1"])?
        );
        Ok(())
    }
}
