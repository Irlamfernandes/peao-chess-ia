//! Os lances legais: os que a peça pode fazer sem deixar o próprio rei em xeque, e os roques.

use crate::regras::casa::Casa;
use crate::regras::cor::Cor;
use crate::regras::lance::Lance;
use crate::regras::movimento::{FILEIRA_DE_PROMOCAO, casa_atacada, destinos};
use crate::regras::peca::{Peca, TipoDePeca};
use crate::regras::posicao::Posicao;
use crate::regras::roque::{COLUNA_DO_REI, FILEIRA_DO_REI, ROQUES, Roque};

/// Tabela de despacho: o peão está promovendo? (0 = não, 1 = sim) → promoções possíveis.
const OPCOES_DE_PROMOCAO: [&[Option<TipoDePeca>]; 2] = [
    &[None],
    &[
        Some(TipoDePeca::Dama),
        Some(TipoDePeca::Torre),
        Some(TipoDePeca::Bispo),
        Some(TipoDePeca::Cavalo),
    ],
];

/// Uma exigência para o roque ser permitido.
type CondicaoDoRoque = fn(&Posicao, &Roque) -> bool;

/// Todas precisam valer para o roque ser legal.
const CONDICOES_DO_ROQUE: [CondicaoDoRoque; 4] = [
    tem_o_direito,
    rei_e_torre_no_lugar,
    caminho_livre,
    caminho_seguro,
];

/// O rei que o lance não pode expor.
#[derive(Debug, Clone, Copy)]
struct ReiAProteger {
    casa: Option<Casa>,
    em_xeque: bool,
}

impl ReiAProteger {
    /// Fora do xeque, só o próprio rei ou uma peça na mesma linha que ele pode expô-lo: uma
    /// peça longe de qualquer linha do rei não abre caminho até ele.
    fn pode_ser_exposto_por(self, lance: Lance) -> bool {
        self.em_xeque | self.casa.is_some_and(|rei| alinhadas(rei, lance.origem))
    }
}

/// As casas são iguais ou estão na mesma coluna, fileira ou diagonal?
fn alinhadas(uma: Casa, outra: Casa) -> bool {
    let colunas = uma.coluna().abs_diff(outra.coluna());
    let fileiras = uma.fileira().abs_diff(outra.fileira());
    [colunas == 0, fileiras == 0, colunas == fileiras].contains(&true)
}

impl Posicao {
    /// Os lances legais de quem tem a vez.
    #[must_use]
    pub fn lances_legais(&self) -> Vec<Lance> {
        self.lances_legais_que(|_| true)
    }

    /// Os lances legais que passam no filtro. O filtro vem antes de conferir o xeque, então
    /// só os lances escolhidos pagam essa conferência (as capturas da busca, por exemplo).
    #[must_use]
    pub fn lances_legais_que(&self, filtro: impl Fn(Lance) -> bool) -> Vec<Lance> {
        let rei = self.rei_a_proteger();
        self.lances_pseudolegais()
            .filter(|&lance| filtro(lance))
            .filter(|&lance| self.nao_expoe(rei, lance))
            .collect()
    }

    /// Existe algum lance legal? Para no primeiro, sem gerar todos (mate e afogamento).
    #[must_use]
    pub fn tem_lance_legal(&self) -> bool {
        let rei = self.rei_a_proteger();
        self.lances_pseudolegais()
            .any(|lance| self.nao_expoe(rei, lance))
    }

    /// O rei de quem tem a vez, e se ele já está em xeque.
    fn rei_a_proteger(&self) -> ReiAProteger {
        ReiAProteger {
            casa: self.tabuleiro.casa_do_rei(self.vez),
            em_xeque: self.em_xeque(),
        }
    }

    /// O lance deixa o próprio rei a salvo? Só confere de verdade quando ele pode expor o rei.
    fn nao_expoe(&self, rei: ReiAProteger, lance: Lance) -> bool {
        !(rei.pode_ser_exposto_por(lance) | self.e_en_passant_do_lance(lance))
            || !self.com_lance(lance).rei_atacado(self.vez)
    }

    /// O en passant tira do tabuleiro um peão que não está na casa de destino: pode abrir linha.
    fn e_en_passant_do_lance(&self, lance: Lance) -> bool {
        self.en_passant == Some(lance.destino)
    }

    /// O rei de quem tem a vez está atacado?
    #[must_use]
    pub fn em_xeque(&self) -> bool {
        self.rei_atacado(self.vez)
    }

    pub(crate) fn rei_atacado(&self, cor: Cor) -> bool {
        self.tabuleiro
            .casa_do_rei(cor)
            .is_some_and(|casa| casa_atacada(&self.tabuleiro, casa, cor.oposta()))
    }

    /// Lances que seguem o movimento das peças, sem olhar se o próprio rei fica em xeque.
    fn lances_pseudolegais(&self) -> impl Iterator<Item = Lance> + '_ {
        self.tabuleiro
            .pecas()
            .filter(|(_, peca)| peca.cor == self.vez)
            .flat_map(|(origem, peca)| self.lances_da_peca(origem, peca))
            .chain(self.lances_de_roque())
    }

    fn lances_da_peca(&self, origem: Casa, peca: Peca) -> Vec<Lance> {
        destinos(self, origem, peca)
            .into_iter()
            .flat_map(|destino| lances_ate(origem, destino, promove(peca, destino)))
            .collect()
    }

    /// Os roques cujas condições valem todas: o rei anda duas colunas para o lado da torre.
    pub(crate) fn lances_de_roque(&self) -> Vec<Lance> {
        ROQUES
            .iter()
            .filter(|roque| {
                CONDICOES_DO_ROQUE
                    .iter()
                    .all(|condicao| condicao(self, roque))
            })
            .filter_map(|roque| {
                let rei = self.casa_na_fileira_do_rei(COLUNA_DO_REI)?;
                Some(Lance::novo(rei, rei.deslocada(roque.salto_do_rei, 0)?))
            })
            .collect()
    }

    /// A casa da coluna na fileira onde o rei de quem tem a vez começa.
    fn casa_na_fileira_do_rei(&self, coluna: u8) -> Option<Casa> {
        Casa::de_coordenadas(coluna, FILEIRA_DO_REI[self.vez.indice()]).ok()
    }
}

/// O peão chegou à última fileira?
fn promove(peca: Peca, destino: Casa) -> bool {
    peca.tipo == TipoDePeca::Peao && destino.fileira() == FILEIRA_DE_PROMOCAO[peca.cor.indice()]
}

/// Um lance para o destino, ou quatro (uma para cada peça) se o peão promove.
pub(crate) fn lances_ate(
    origem: Casa,
    destino: Casa,
    promove: bool,
) -> impl Iterator<Item = Lance> {
    OPCOES_DE_PROMOCAO[usize::from(promove)]
        .iter()
        .map(move |&promocao| Lance {
            origem,
            destino,
            promocao,
        })
}

fn tem_o_direito(posicao: &Posicao, roque: &Roque) -> bool {
    posicao.roques.tem(posicao.vez, roque.lado)
}

/// O rei e a torre precisam estar nas casas de origem (o FEN pode trazer o direito sem as peças).
fn rei_e_torre_no_lugar(posicao: &Posicao, roque: &Roque) -> bool {
    let tem_peca = |coluna: u8, tipo: TipoDePeca| {
        posicao.casa_na_fileira_do_rei(coluna).is_some_and(|casa| {
            posicao.tabuleiro.peca_em(casa) == Some(Peca::nova(tipo, posicao.vez))
        })
    };
    tem_peca(COLUNA_DO_REI, TipoDePeca::Rei) && tem_peca(roque.coluna_da_torre, TipoDePeca::Torre)
}

fn caminho_livre(posicao: &Posicao, roque: &Roque) -> bool {
    roque.colunas_livres.iter().all(|&coluna| {
        posicao
            .casa_na_fileira_do_rei(coluna)
            .is_some_and(|casa| posicao.tabuleiro.peca_em(casa).is_none())
    })
}

/// O rei não pode estar em xeque, nem passar ou chegar numa casa atacada.
fn caminho_seguro(posicao: &Posicao, roque: &Roque) -> bool {
    roque.colunas_seguras.iter().all(|&coluna| {
        posicao
            .casa_na_fileira_do_rei(coluna)
            .is_some_and(|casa| !casa_atacada(&posicao.tabuleiro, casa, posicao.vez.oposta()))
    })
}

#[cfg(test)]
mod testes {
    use crate::regras::posicao::{FEN_INICIAL, Posicao};

    type Resultado = Result<(), Box<dyn std::error::Error>>;

    /// Os lances legais da posição, como texto e em ordem alfabética.
    fn legais(fen: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let mut lances: Vec<String> = Posicao::de_fen(fen)?
            .lances_legais()
            .iter()
            .map(ToString::to_string)
            .collect();
        lances.sort();
        Ok(lances)
    }

    const ROQUES: &str = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";

    #[test]
    fn a_posicao_inicial_tem_vinte_lances() -> Resultado {
        assert_eq!(legais(FEN_INICIAL)?.len(), 20);
        Ok(())
    }

    #[test]
    fn a_peca_cravada_nao_pode_sair_da_frente_do_rei() -> Resultado {
        let lances = legais("4k3/4r3/8/8/8/8/4B3/4K3 w - - 0 1")?;

        assert!(lances.iter().all(|lance| !lance.starts_with("e2")));
        assert_eq!(lances, ["e1d1", "e1d2", "e1f1", "e1f2"]);
        Ok(())
    }

    #[test]
    fn em_xeque_so_valem_os_lances_que_tiram_do_xeque() -> Resultado {
        let fen = "4k3/8/8/8/8/8/3q4/4K3 w - - 0 1";

        assert!(Posicao::de_fen(fen)?.em_xeque());
        assert_eq!(legais(fen)?, ["e1d2", "e1f1"]);
        Ok(())
    }

    #[test]
    fn fora_de_xeque_o_rei_nao_esta_em_xeque() -> Resultado {
        assert!(!Posicao::de_fen(FEN_INICIAL)?.em_xeque());
        assert!(!Posicao::de_fen("8/8/8/8/8/8/8/8 w - - 0 1")?.em_xeque());
        Ok(())
    }

    #[test]
    fn com_o_caminho_livre_os_dois_roques_sao_legais() -> Resultado {
        let lances = legais(ROQUES)?;

        assert_eq!(lances.len(), 26);
        assert!(lances.contains(&"e1g1".to_owned()));
        assert!(lances.contains(&"e1c1".to_owned()));
        Ok(())
    }

    #[test]
    fn as_pretas_tambem_rocam() -> Resultado {
        let lances = legais("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1")?;

        assert!(lances.contains(&"e8g8".to_owned()));
        assert!(lances.contains(&"e8c8".to_owned()));
        Ok(())
    }

    fn tem_lance(fen: &str, lance: &str) -> Result<bool, Box<dyn std::error::Error>> {
        Ok(legais(fen)?.contains(&lance.to_owned()))
    }

    #[test]
    fn sem_o_direito_nao_ha_roque() -> Resultado {
        assert!(!tem_lance("r3k2r/8/8/8/8/8/8/R3K2R w Qkq - 0 1", "e1g1")?);
        assert!(tem_lance("r3k2r/8/8/8/8/8/8/R3K2R w Qkq - 0 1", "e1c1")?);
        Ok(())
    }

    #[test]
    fn com_peca_no_caminho_nao_ha_roque() -> Resultado {
        assert!(!tem_lance("r3k2r/8/8/8/8/8/8/RN2K2R w KQkq - 0 1", "e1c1")?);
        assert!(tem_lance("r3k2r/8/8/8/8/8/8/RN2K2R w KQkq - 0 1", "e1g1")?);
        Ok(())
    }

    #[test]
    fn o_rei_nao_roca_passando_por_casa_atacada_nem_estando_em_xeque() -> Resultado {
        let torre_atacando_f1 = legais("r3k2r/8/8/8/8/8/5r2/R3K2R w KQkq - 0 1")?;
        let rei_em_xeque = legais("r3k2r/8/8/8/8/8/4r3/R3K2R w KQkq - 0 1")?;

        assert!(!torre_atacando_f1.contains(&"e1g1".to_owned()));
        assert!(torre_atacando_f1.contains(&"e1c1".to_owned()));
        assert!(!rei_em_xeque.contains(&"e1c1".to_owned()));
        Ok(())
    }

    #[test]
    fn sem_a_torre_no_canto_nao_ha_roque_mesmo_com_o_direito_no_fen() -> Resultado {
        assert!(!tem_lance("r3k2r/8/8/8/8/8/8/R3K3 w KQkq - 0 1", "e1g1")?);
        assert!(!tem_lance("r3k2r/8/8/8/8/8/8/R2K3R w KQkq - 0 1", "d1f1")?);
        Ok(())
    }

    #[test]
    fn o_peao_que_promove_gera_um_lance_para_cada_peca() -> Resultado {
        let lances = legais("4k3/P7/8/8/8/8/8/4K3 w - - 0 1")?;

        for lance in ["a7a8q", "a7a8r", "a7a8b", "a7a8n"] {
            assert!(lances.contains(&lance.to_owned()), "faltou {lance}");
        }
        assert!(!lances.contains(&"a7a8".to_owned()));
        Ok(())
    }

    #[test]
    fn en_passant_que_deixa_o_rei_em_xeque_e_proibido() -> Resultado {
        assert!(!tem_lance("8/8/8/K2pP2r/8/8/8/7k w - d6 0 1", "e5d6")?);
        assert!(tem_lance("8/8/8/K2pP3/8/8/8/7k w - d6 0 1", "e5d6")?);
        Ok(())
    }

    #[test]
    fn sabe_se_ha_algum_lance_legal() -> Resultado {
        let mate = Posicao::de_fen("7k/6Q1/6K1/8/8/8/8/8 b - - 0 1")?;
        let afogado = Posicao::de_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1")?;

        assert!(Posicao::inicial().tem_lance_legal());
        assert!(!mate.tem_lance_legal());
        assert!(!afogado.tem_lance_legal());
        Ok(())
    }

    // O bispo de e2 está cravado pela torre de e7: não pode capturar a dama em d1, o rei pode.
    #[test]
    fn escolhe_entre_os_lances_legais_sem_gerar_todos() -> Resultado {
        let posicao = Posicao::de_fen("4k3/4r3/8/8/8/8/4B3/3qK3 w - - 0 1")?;
        let d1 = crate::regras::casa::Casa::de_texto("d1")?;

        let em_d1: Vec<String> = posicao
            .lances_legais_que(|lance| lance.destino == d1)
            .iter()
            .map(ToString::to_string)
            .collect();

        assert_eq!(em_d1, ["e1d1"]);
        Ok(())
    }
}
