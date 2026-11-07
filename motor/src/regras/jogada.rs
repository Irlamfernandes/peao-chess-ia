//! Jogar um lance: a posição que resulta dele (peças, vez, roques, en passant e contadores).

use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::lance::Lance;
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::roque::{CASAS_QUE_TIRAM_ROQUE, DireitosDeRoque, ROQUES};
use crate::regras::tabuleiro::Tabuleiro;

/// Uma mudança que o lance faz no tabuleiro, olhando a posição de antes.
type Efeito = fn(&Posicao, Lance, Peca, Tabuleiro) -> Tabuleiro;

/// Os efeitos de um lance no tabuleiro, aplicados em sequência (cada um só age quando é o caso).
const EFEITOS_NO_TABULEIRO: [Efeito; 3] = [
    tirar_o_peao_capturado_en_passant,
    mover_a_peca,
    mover_a_torre_do_roque,
];

impl Posicao {
    /// A mesma posição com a vez do outro lado, e sem en passant: é o que a busca usa para
    /// perguntar "e se eu pudesse não jogar?" (v8 R9). Não existe nas regras do xadrez.
    #[must_use]
    pub fn com_a_vez_passada(&self) -> Self {
        Self {
            vez: self.vez.oposta(),
            en_passant: None,
            ..*self
        }
    }

    /// A posição depois do lance (padrão Command: o lance vira uma posição nova; a antiga não muda).
    ///
    /// Não confere se o lance é legal: isso é papel de [`Posicao::lances_legais`].
    /// Se não houver peça na origem, devolve a mesma posição.
    #[must_use]
    pub fn com_lance(&self, lance: Lance) -> Self {
        self.tabuleiro
            .peca_em(lance.origem)
            .map_or(*self, |peca| self.aplicar(lance, peca))
    }

    fn aplicar(&self, lance: Lance, peca: Peca) -> Self {
        let captura =
            self.tabuleiro.peca_em(lance.destino).is_some() || self.e_en_passant(lance, peca);
        let zera_o_contador = captura || peca.tipo == TipoDePeca::Peao;
        let tabuleiro = EFEITOS_NO_TABULEIRO
            .iter()
            .fold(self.tabuleiro, |tabuleiro, efeito| {
                efeito(self, lance, peca, tabuleiro)
            });
        Self {
            tabuleiro,
            vez: self.vez.oposta(),
            roques: roques_depois(self.roques, lance),
            en_passant: en_passant_depois(lance, peca),
            // Captura ou lance de peão zeram; qualquer outro lance conta mais um meio-lance.
            contador_dos_50_lances: (self.contador_dos_50_lances + 1) * u32::from(!zera_o_contador),
            numero_do_lance: self
                .numero_do_lance
                .saturating_add(u32::from(self.vez == Cor::Pretas)),
        }
    }

    /// O lance é um peão capturando na casa de en passant?
    fn e_en_passant(&self, lance: Lance, peca: Peca) -> bool {
        peca.tipo == TipoDePeca::Peao && self.en_passant == Some(lance.destino)
    }
}

/// No en passant o peão capturado não está no destino: está ao lado da origem, na mesma fileira.
fn tirar_o_peao_capturado_en_passant(
    antes: &Posicao,
    lance: Lance,
    peca: Peca,
    tabuleiro: Tabuleiro,
) -> Tabuleiro {
    Casa::de_coordenadas(lance.destino.coluna(), lance.origem.fileira())
        .ok()
        .filter(|_| antes.e_en_passant(lance, peca))
        .map_or(tabuleiro, |casa| tabuleiro.sem(casa))
}

/// Leva a peça ao destino (capturando o que houver lá); na promoção, ela chega como a peça nova.
fn mover_a_peca(_antes: &Posicao, lance: Lance, peca: Peca, tabuleiro: Tabuleiro) -> Tabuleiro {
    let chegada = lance
        .promocao
        .map_or(peca, |tipo| Peca::nova(tipo, peca.cor));
    tabuleiro.sem(lance.origem).com(lance.destino, chegada)
}

/// Se o rei andou duas colunas é roque: a torre daquele lado pula para o outro lado do rei.
fn mover_a_torre_do_roque(
    _antes: &Posicao,
    lance: Lance,
    peca: Peca,
    tabuleiro: Tabuleiro,
) -> Tabuleiro {
    let salto = i16::from(lance.destino.coluna()) - i16::from(lance.origem.coluna());
    let fileira = lance.origem.fileira();
    ROQUES
        .iter()
        .find(|roque| peca.tipo == TipoDePeca::Rei && i16::from(roque.salto_do_rei) == salto)
        .and_then(|roque| {
            let origem = Casa::de_coordenadas(roque.coluna_da_torre, fileira).ok()?;
            let destino = Casa::de_coordenadas(roque.coluna_nova_da_torre, fileira).ok()?;
            Some((origem, destino))
        })
        .map_or(tabuleiro, |(origem, destino)| {
            tabuleiro.mover(origem, destino)
        })
}

/// Mexer no rei ou numa torre do canto (ou capturar a torre lá) tira os roques correspondentes.
fn roques_depois(roques: DireitosDeRoque, lance: Lance) -> DireitosDeRoque {
    let tocadas = [lance.origem.indice(), lance.destino.indice()];
    CASAS_QUE_TIRAM_ROQUE
        .iter()
        .filter(|(indice, _, _)| tocadas.contains(indice))
        .fold(roques, |direitos, &(_, cor, lado)| direitos.sem(cor, lado))
}

/// O peão que avança duas casas deixa marcada a casa que pulou, onde pode ser capturado en passant.
fn en_passant_depois(lance: Lance, peca: Peca) -> Option<Casa> {
    let pulou_duas = peca.tipo == TipoDePeca::Peao
        && lance.origem.fileira().abs_diff(lance.destino.fileira()) == 2;
    let meio = u8::midpoint(lance.origem.fileira(), lance.destino.fileira());
    pulou_duas
        .then(|| Casa::de_coordenadas(lance.origem.coluna(), meio).ok())
        .flatten()
}

#[cfg(test)]
mod testes {
    use crate::regras::lance::Lance;
    use crate::regras::posicao::Posicao;

    type Resultado = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn passar_a_vez_so_muda_a_vez_e_tira_o_en_passant() -> Resultado {
        let posicao = Posicao::de_fen("4k3/8/8/8/4Pp2/8/8/4K3 b - e3 3 9")?;

        let passada = posicao.com_a_vez_passada();

        assert_eq!(passada.para_fen(), "4k3/8/8/8/4Pp2/8/8/4K3 w - - 3 9");
        Ok(())
    }

    /// O FEN depois de jogar os lances, um depois do outro, a partir do FEN dado.
    fn depois(fen: &str, lances: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
        let mut posicao = Posicao::de_fen(fen)?;
        for texto in lances {
            posicao = posicao.com_lance(Lance::de_texto(texto)?);
        }
        Ok(posicao.para_fen())
    }

    const INICIAL: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    const ROQUES: &str = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";

    #[test]
    fn o_peao_que_avanca_duas_casas_marca_o_en_passant_e_passa_a_vez() -> Resultado {
        assert_eq!(
            depois(INICIAL, &["e2e4"])?,
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
        );
        Ok(())
    }

    #[test]
    fn o_numero_do_lance_sobe_depois_das_pretas() -> Resultado {
        assert_eq!(
            depois(INICIAL, &["e2e4", "e7e5"])?,
            "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6 0 2"
        );
        Ok(())
    }

    #[test]
    fn lance_sem_captura_nem_peao_soma_no_contador_dos_50_lances() -> Resultado {
        assert_eq!(
            depois(INICIAL, &["g1f3"])?,
            "rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R b KQkq - 1 1"
        );
        Ok(())
    }

    #[test]
    fn a_captura_zera_o_contador_dos_50_lances() -> Resultado {
        assert_eq!(
            depois("4k3/8/8/3p4/4B3/8/8/4K3 w - - 7 10", &["e4d5"])?,
            "4k3/8/8/3B4/8/8/8/4K3 b - - 0 10"
        );
        Ok(())
    }

    #[test]
    fn a_captura_en_passant_tira_o_peao_que_passou() -> Resultado {
        assert_eq!(
            depois("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", &["e5d6"])?,
            "4k3/8/3P4/8/8/8/8/4K3 b - - 0 1"
        );
        Ok(())
    }

    #[test]
    fn o_peao_que_chega_ao_fim_vira_a_peca_escolhida() -> Resultado {
        assert_eq!(
            depois("4k3/P7/8/8/8/8/8/4K3 w - - 0 1", &["a7a8q"])?,
            "Q3k3/8/8/8/8/8/8/4K3 b - - 0 1"
        );
        assert_eq!(
            depois("4k3/P7/8/8/8/8/8/4K3 w - - 0 1", &["a7a8n"])?,
            "N3k3/8/8/8/8/8/8/4K3 b - - 0 1"
        );
        Ok(())
    }

    #[test]
    fn no_roque_a_torre_pula_para_o_outro_lado_do_rei() -> Resultado {
        assert_eq!(
            depois(ROQUES, &["e1g1"])?,
            "r3k2r/8/8/8/8/8/8/R4RK1 b kq - 1 1"
        );
        assert_eq!(
            depois(ROQUES, &["e1g1", "e8c8"])?,
            "2kr3r/8/8/8/8/8/8/R4RK1 w - - 2 2"
        );
        Ok(())
    }

    #[test]
    fn mover_o_rei_tira_os_dois_roques_da_cor() -> Resultado {
        assert_eq!(
            depois(ROQUES, &["e1e2"])?,
            "r3k2r/8/8/8/8/8/4K3/R6R b kq - 1 1"
        );
        Ok(())
    }

    #[test]
    fn mover_a_torre_tira_o_roque_daquele_lado() -> Resultado {
        assert_eq!(
            depois(ROQUES, &["a1a2"])?,
            "r3k2r/8/8/8/8/8/R7/4K2R b Kkq - 1 1"
        );
        assert_eq!(
            depois(ROQUES, &["h1h2"])?,
            "r3k2r/8/8/8/8/8/7R/R3K3 b Qkq - 1 1"
        );
        Ok(())
    }

    #[test]
    fn capturar_a_torre_no_canto_tira_o_roque_do_adversario() -> Resultado {
        assert_eq!(
            depois(ROQUES, &["a1a8"])?,
            "R3k2r/8/8/8/8/8/8/4K2R b Kk - 0 1"
        );
        Ok(())
    }

    #[test]
    fn lance_sem_peca_na_origem_nao_muda_nada() -> Resultado {
        assert_eq!(depois(INICIAL, &["e4e5"])?, INICIAL);
        Ok(())
    }
}
