//! O tabuleiro: as 64 casas e a peça (ou nada) em cada uma.

use std::sync::LazyLock;

use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::fen::{CampoDoFen, ErroDeFen};
use crate::regras::mapas::{Mapa, bit, casas};
use crate::regras::peca::{Peca, TipoDePeca};

/// Quantas colunas (e quantas fileiras) o tabuleiro tem.
const LADO: usize = 8;

/// Uma fileira do tabuleiro, da coluna a até a coluna h.
type Fileira = [Option<Peca>; LADO];

const FILEIRA_VAZIA: Fileira = [None; LADO];

/// As peças da primeira fileira de cada lado, da coluna a até a h.
const PECAS_DA_PRIMEIRA_FILEIRA: [TipoDePeca; LADO] = [
    TipoDePeca::Torre,
    TipoDePeca::Cavalo,
    TipoDePeca::Bispo,
    TipoDePeca::Dama,
    TipoDePeca::Rei,
    TipoDePeca::Bispo,
    TipoDePeca::Cavalo,
    TipoDePeca::Torre,
];

/// As 64 casas. `fileiras[0]` é a fileira 1 (a das peças brancas).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tabuleiro {
    fileiras: [Fileira; LADO],
    /// Onde está cada peça, em mapas de 64 bits: `mapas[cor * 6 + tipo]` (sempre de acordo com
    /// as fileiras; servem para achar ataques depressa).
    mapas: [Mapa; 12],
}

impl Tabuleiro {
    /// O tabuleiro do começo da partida.
    #[must_use]
    pub fn inicial() -> Self {
        *INICIAL
    }

    /// O tabuleiro do começo, montado uma vez só.
    fn montar_o_inicial() -> Self {
        Self::das_fileiras([
            fileira_de(PECAS_DA_PRIMEIRA_FILEIRA, Cor::Brancas),
            fileira_de([TipoDePeca::Peao; LADO], Cor::Brancas),
            FILEIRA_VAZIA,
            FILEIRA_VAZIA,
            FILEIRA_VAZIA,
            FILEIRA_VAZIA,
            fileira_de([TipoDePeca::Peao; LADO], Cor::Pretas),
            fileira_de(PECAS_DA_PRIMEIRA_FILEIRA, Cor::Pretas),
        ])
    }

    /// O tabuleiro com essas fileiras, e os mapas de bits montados a partir delas.
    fn das_fileiras(fileiras: [Fileira; LADO]) -> Self {
        let vazio = Self {
            fileiras: [FILEIRA_VAZIA; LADO],
            mapas: [0; 12],
        };
        Casa::todas().fold(vazio, |tabuleiro, casa| {
            fileiras[usize::from(casa.fileira())][usize::from(casa.coluna())]
                .map_or(tabuleiro, |peca| tabuleiro.com(casa, peca))
        })
    }

    /// As casas onde está essa peça.
    #[must_use]
    pub const fn mapa(&self, peca: Peca) -> Mapa {
        self.mapas[indice_do_mapa(peca)]
    }

    /// As casas com alguma peça da cor.
    #[must_use]
    pub fn ocupadas_por(&self, cor: Cor) -> Mapa {
        self.mapas[cor.indice() * 6..cor.indice() * 6 + 6]
            .iter()
            .fold(0, |todas, mapa| todas | mapa)
    }

    /// As casas com alguma peça.
    #[must_use]
    pub fn ocupadas(&self) -> Mapa {
        self.mapas.iter().fold(0, |todas, mapa| todas | mapa)
    }

    /// A peça que está na casa, ou `None` se a casa estiver vazia.
    #[must_use]
    pub fn peca_em(&self, casa: Casa) -> Option<Peca> {
        self.fileiras[usize::from(casa.fileira())][usize::from(casa.coluna())]
    }

    /// Lê a primeira parte do FEN, como `rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR`.
    ///
    /// As fileiras vêm da 8 para a 1, separadas por `/`. Letras são peças e
    /// números são quantas casas vazias seguidas há.
    ///
    /// # Errors
    /// [`ErroDeFen`] no campo [`CampoDoFen::Pecas`] se não houver 8 fileiras,
    /// se uma fileira não somar 8 casas ou se aparecer uma letra que não é peça.
    pub fn de_fen(texto: &str) -> Result<Self, ErroDeFen> {
        let partes: [&str; LADO] =
            texto
                .split('/')
                .collect::<Vec<_>>()
                .try_into()
                .map_err(|partes: Vec<&str>| {
                    erro_de_pecas(format!("são 8 fileiras, mas vieram {}", partes.len()))
                })?;
        let lidas = partes
            .iter()
            .enumerate()
            .map(|(posicao, parte)| ler_fileira(parte, LADO - posicao))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self::das_fileiras(std::array::from_fn(|indice| {
            lidas[LADO - 1 - indice]
        })))
    }

    /// Escreve a primeira parte do FEN, juntando as casas vazias seguidas num número.
    #[must_use]
    pub fn para_fen(&self) -> String {
        self.fileiras
            .iter()
            .rev()
            .map(fileira_para_fen)
            .collect::<Vec<_>>()
            .join("/")
    }
}

/// O tabuleiro do começo: a nota consulta muitas vezes onde cada peça começou.
static INICIAL: LazyLock<Tabuleiro> = LazyLock::new(Tabuleiro::montar_o_inicial);

/// Onde fica o mapa da peça: as seis das brancas, depois as seis das pretas.
const fn indice_do_mapa(peca: Peca) -> usize {
    peca.cor.indice() * 6 + peca.tipo.indice()
}

fn fileira_de(tipos: [TipoDePeca; LADO], cor: Cor) -> Fileira {
    tipos.map(|tipo| Some(Peca::nova(tipo, cor)))
}

fn erro_de_pecas(detalhe: String) -> ErroDeFen {
    ErroDeFen::novo(CampoDoFen::Pecas, detalhe)
}

/// Lê uma fileira do FEN; `numero` é o número da fileira (de 1 a 8), para a mensagem de erro.
fn ler_fileira(texto: &str, numero: usize) -> Result<Fileira, ErroDeFen> {
    let casas = texto
        .chars()
        .map(casas_do_caractere)
        .collect::<Result<Vec<_>, _>>()?
        .concat();
    let quantidade = casas.len();
    casas.try_into().map_err(|_| {
        erro_de_pecas(format!(
            "a fileira {numero} tem {quantidade} casas, e não 8"
        ))
    })
}

/// Um caractere do FEN vira casas: um número de 1 a 8 vira casas vazias, uma letra vira uma peça.
fn casas_do_caractere(caractere: char) -> Result<Vec<Option<Peca>>, ErroDeFen> {
    match caractere.to_digit(10) {
        Some(vazias @ 1..=8) => Ok(vec![None; vazias as usize]),
        _ => Peca::de_letra(caractere)
            .map(|peca| vec![Some(peca)])
            .map_err(|erro| erro_de_pecas(erro.to_string())),
    }
}

/// Agrupa as casas vazias seguidas: cada grupo vira um número, e cada peça a sua letra.
fn fileira_para_fen(fileira: &Fileira) -> String {
    fileira
        .chunk_by(|casa, seguinte| casa.or(*seguinte).is_none())
        .map(trecho_para_fen)
        .collect()
}

fn trecho_para_fen(trecho: &[Option<Peca>]) -> String {
    trecho[0].map_or_else(|| trecho.len().to_string(), |peca| peca.letra().to_string())
}

impl Tabuleiro {
    /// Um tabuleiro igual a este, com a peça colocada na casa (substitui o que houver lá).
    #[must_use]
    pub fn com(self, casa: Casa, peca: Peca) -> Self {
        let mut novo = self.sem(casa);
        novo.fileiras[usize::from(casa.fileira())][usize::from(casa.coluna())] = Some(peca);
        novo.mapas[indice_do_mapa(peca)] |= bit(casa);
        novo
    }

    /// Um tabuleiro igual a este, com a casa esvaziada.
    #[must_use]
    pub fn sem(mut self, casa: Casa) -> Self {
        let lugar = &mut self.fileiras[usize::from(casa.fileira())][usize::from(casa.coluna())];
        let tirada = lugar.take();
        // Sem peça na casa, a máscara é vazia e nenhum mapa muda.
        let mascara = tirada.map_or(0, |_| bit(casa));
        self.mapas[tirada.map_or(0, indice_do_mapa)] &= !mascara;
        self
    }

    /// Leva a peça da origem para o destino (capturando o que houver lá); casa vazia não muda nada.
    #[must_use]
    pub fn mover(self, origem: Casa, destino: Casa) -> Self {
        self.peca_em(origem)
            .map_or(self, |peca| self.sem(origem).com(destino, peca))
    }

    /// Cada peça do tabuleiro com a sua casa, de a1 até h8.
    pub fn pecas(&self) -> impl Iterator<Item = (Casa, Peca)> + '_ {
        casas(self.ocupadas()).filter_map(|casa| self.peca_em(casa).map(|peca| (casa, peca)))
    }

    /// Onde está o rei da cor (posições de teste podem não ter rei).
    #[must_use]
    pub fn casa_do_rei(&self, cor: Cor) -> Option<Casa> {
        casas(self.mapa(Peca::nova(TipoDePeca::Rei, cor))).next()
    }
}

#[cfg(test)]
mod testes {
    use crate::regras::mapas::bit as bit_da_casa;

    // Os mapas de bits dizem sempre o mesmo que as fileiras, depois de colocar e tirar peças.
    #[test]
    fn os_mapas_acompanham_as_pecas() -> Result<(), Box<dyn std::error::Error>> {
        let e4 = Casa::de_texto("e4")?;
        let e2 = Casa::de_texto("e2")?;
        let dama = Peca::nova(TipoDePeca::Dama, Cor::Pretas);

        let tabuleiro = Tabuleiro::inicial().mover(e2, e4).com(e4, dama);

        let peao = Peca::nova(TipoDePeca::Peao, Cor::Brancas);
        assert_eq!(
            tabuleiro.mapa(dama),
            bit_da_casa(e4) | bit_da_casa(Casa::de_texto("d8")?)
        );
        assert_eq!(
            tabuleiro.mapa(peao) & (bit_da_casa(e2) | bit_da_casa(e4)),
            0
        );
        // A dama tomou o lugar do peão em e4: continuam 32 peças.
        assert_eq!(tabuleiro.ocupadas().count_ones(), 32);
        assert_eq!(tabuleiro.ocupadas_por(Cor::Pretas).count_ones(), 17);
        assert_eq!(Tabuleiro::de_fen(&tabuleiro.para_fen())?, tabuleiro);
        Ok(())
    }

    use super::*;
    use crate::regras::casa::ErroDeCasa;

    const PECAS_INICIAIS: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";

    fn peca_em(tabuleiro: &Tabuleiro, nome: &str) -> Result<Option<Peca>, ErroDeCasa> {
        Ok(tabuleiro.peca_em(Casa::de_texto(nome)?))
    }

    #[test]
    fn le_as_pecas_da_posicao_inicial() -> Result<(), Box<dyn std::error::Error>> {
        let tabuleiro = Tabuleiro::de_fen(PECAS_INICIAIS)?;

        assert_eq!(
            peca_em(&tabuleiro, "e1")?,
            Some(Peca::nova(TipoDePeca::Rei, Cor::Brancas))
        );
        assert_eq!(
            peca_em(&tabuleiro, "d8")?,
            Some(Peca::nova(TipoDePeca::Dama, Cor::Pretas))
        );
        assert_eq!(
            peca_em(&tabuleiro, "e2")?,
            Some(Peca::nova(TipoDePeca::Peao, Cor::Brancas))
        );
        assert_eq!(peca_em(&tabuleiro, "e4")?, None);
        Ok(())
    }

    #[test]
    fn o_tabuleiro_inicial_e_o_mesmo_do_fen_inicial() -> Result<(), ErroDeFen> {
        assert_eq!(Tabuleiro::inicial(), Tabuleiro::de_fen(PECAS_INICIAIS)?);
        Ok(())
    }

    #[test]
    fn escreve_o_fen_juntando_as_casas_vazias() -> Result<(), ErroDeFen> {
        for fen in [
            PECAS_INICIAIS,
            "r3k2r/8/8/3pP3/8/8/8/R3K2R",
            "8/8/8/8/8/8/8/8",
        ] {
            assert_eq!(Tabuleiro::de_fen(fen)?.para_fen(), fen);
        }
        Ok(())
    }

    #[test]
    fn recusa_quantidade_errada_de_fileiras() {
        let erro = Tabuleiro::de_fen("8/8/8/8/8/8/8");

        assert_eq!(
            erro,
            Err(ErroDeFen::novo(
                CampoDoFen::Pecas,
                "são 8 fileiras, mas vieram 7"
            ))
        );
    }

    #[test]
    fn recusa_fileira_com_casas_demais_ou_de_menos() {
        let demais = Tabuleiro::de_fen("rnbqkbnrr/8/8/8/8/8/8/8");
        let de_menos = Tabuleiro::de_fen("8/8/8/8/8/8/8/7");

        assert_eq!(
            demais,
            Err(ErroDeFen::novo(
                CampoDoFen::Pecas,
                "a fileira 8 tem 9 casas, e não 8"
            ))
        );
        assert_eq!(
            de_menos,
            Err(ErroDeFen::novo(
                CampoDoFen::Pecas,
                "a fileira 1 tem 7 casas, e não 8"
            ))
        );
    }

    #[test]
    fn recusa_letra_que_nao_e_peca() {
        let erro = Tabuleiro::de_fen("8/8/8/8/3x4/8/8/8");

        assert_eq!(
            erro,
            Err(ErroDeFen::novo(
                CampoDoFen::Pecas,
                "letra de peça inválida: 'x' (use K Q R B N P ou k q r b n p)"
            ))
        );
    }

    fn rei_branco() -> Peca {
        Peca::nova(TipoDePeca::Rei, Cor::Brancas)
    }

    #[test]
    fn colocar_e_tirar_peca_devolve_um_tabuleiro_novo() -> Result<(), Box<dyn std::error::Error>> {
        let vazio = Tabuleiro::de_fen("8/8/8/8/8/8/8/8")?;
        let e4 = Casa::de_texto("e4")?;

        let com_rei = vazio.com(e4, rei_branco());

        assert_eq!(com_rei.peca_em(e4), Some(rei_branco()));
        assert_eq!(com_rei.sem(e4), vazio);
        assert_eq!(vazio.peca_em(e4), None);
        Ok(())
    }

    #[test]
    fn mover_leva_a_peca_da_origem_para_o_destino() -> Result<(), Box<dyn std::error::Error>> {
        let tabuleiro = Tabuleiro::inicial().mover(Casa::de_texto("e2")?, Casa::de_texto("e4")?);

        assert_eq!(peca_em(&tabuleiro, "e2")?, None);
        assert_eq!(
            peca_em(&tabuleiro, "e4")?,
            Some(Peca::nova(TipoDePeca::Peao, Cor::Brancas))
        );
        Ok(())
    }

    #[test]
    fn mover_de_casa_vazia_nao_muda_nada() -> Result<(), ErroDeCasa> {
        let tabuleiro = Tabuleiro::inicial();

        assert_eq!(
            tabuleiro.mover(Casa::de_texto("e4")?, Casa::de_texto("e5")?),
            tabuleiro
        );
        Ok(())
    }

    #[test]
    fn lista_as_pecas_com_suas_casas() -> Result<(), Box<dyn std::error::Error>> {
        let tabuleiro = Tabuleiro::de_fen("8/8/8/8/8/8/8/K6k")?;

        let pecas: Vec<(Casa, Peca)> = tabuleiro.pecas().collect();

        assert_eq!(
            pecas,
            [
                (Casa::de_texto("a1")?, rei_branco()),
                (
                    Casa::de_texto("h1")?,
                    Peca::nova(TipoDePeca::Rei, Cor::Pretas)
                ),
            ]
        );
        Ok(())
    }

    #[test]
    fn encontra_a_casa_do_rei_de_cada_cor() -> Result<(), Box<dyn std::error::Error>> {
        let tabuleiro = Tabuleiro::inicial();

        assert_eq!(
            tabuleiro.casa_do_rei(Cor::Brancas),
            Some(Casa::de_texto("e1")?)
        );
        assert_eq!(
            tabuleiro.casa_do_rei(Cor::Pretas),
            Some(Casa::de_texto("e8")?)
        );
        assert_eq!(
            Tabuleiro::de_fen("8/8/8/8/8/8/8/8")?.casa_do_rei(Cor::Brancas),
            None
        );
        Ok(())
    }
}
