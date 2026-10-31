//! Os níveis 1 a 20 do Stockfish, configurados como o `PyChess` faz (REGUA R3).
//!
//! Conferido em `pychess/Players/UCIEngine.py` (`setOptionStrength` e `_searchNow`):
//! o nível N vira Skill Level N; até o 18, a força é limitada a um Elo de
//! 1320 + N × (3190 − 1320) / 20, truncado; e até o 3, ele pensa só N lances.

use std::ops::RangeInclusive;

/// Os níveis que existem.
const ESCADA: RangeInclusive<u8> = 1..=20;

/// O último nível com a força limitada por Elo.
const ULTIMO_NIVEL_COM_ELO: u8 = 18;

/// O último nível que pensa por profundidade (N lances à frente) em vez de tempo.
const ULTIMO_NIVEL_POR_PROFUNDIDADE: u8 = 3;

/// O menor e o maior Elo que o Stockfish 16 aceita.
const ELO_MINIMO: u32 = 1320;
const ELO_MAXIMO: u32 = 3190;

/// Em quantas partes o `PyChess` divide a faixa de Elo.
const PARTES_DA_FAIXA_DE_ELO: u32 = 20;

/// O tempo por lance dos níveis que pensam por tempo, igual em toda medição.
pub const MILISSEGUNDOS_POR_LANCE: u32 = 100;

/// Um nível da escada, de 1 a 20.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Nivel(u8);

/// Um número fora da escada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroDeNivel(pub u8);

impl Nivel {
    /// O nível, se o número estiver entre 1 e 20.
    ///
    /// # Errors
    /// [`ErroDeNivel`] se o número estiver fora da escada.
    pub fn novo(numero: u8) -> Result<Self, ErroDeNivel> {
        ESCADA
            .contains(&numero)
            .then_some(Self(numero))
            .ok_or(ErroDeNivel(numero))
    }

    /// Todos os níveis, do 1 ao 20.
    pub fn todos() -> impl Iterator<Item = Self> {
        ESCADA.map(Self)
    }

    /// O número do nível.
    #[must_use]
    pub const fn numero(self) -> u8 {
        self.0
    }

    /// Os comandos UCI que deixam o Stockfish com a força deste nível.
    #[must_use]
    pub fn configuracao(self) -> Vec<String> {
        let numero = self.0;
        let limitada = numero <= ULTIMO_NIVEL_COM_ELO;
        let elo =
            ELO_MINIMO + u32::from(numero) * (ELO_MAXIMO - ELO_MINIMO) / PARTES_DA_FAIXA_DE_ELO;
        vec![
            format!("setoption name Skill Level value {numero}"),
            format!("setoption name UCI_LimitStrength value {limitada}"),
            format!("setoption name UCI_Elo value {elo}"),
        ]
    }

    /// O comando UCI que pede um lance neste nível.
    #[must_use]
    pub fn pedido_de_lance(self) -> String {
        let pedidos = [
            format!("go depth {}", self.0),
            format!("go movetime {MILISSEGUNDOS_POR_LANCE}"),
        ];
        pedidos[usize::from(self.0 > ULTIMO_NIVEL_POR_PROFUNDIDADE)].clone()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    type Resultado = Result<(), ErroDeNivel>;

    #[test]
    fn todos_os_niveis_em_ordem() {
        let numeros: Vec<u8> = Nivel::todos().map(Nivel::numero).collect();

        assert_eq!(numeros, (1..=20).collect::<Vec<u8>>());
    }

    #[test]
    fn a_escada_vai_do_nivel_1_ao_20() -> Resultado {
        assert_eq!(Nivel::novo(1)?.numero(), 1);
        assert_eq!(Nivel::novo(20)?.numero(), 20);
        assert_eq!(Nivel::novo(0), Err(ErroDeNivel(0)));
        assert_eq!(Nivel::novo(21), Err(ErroDeNivel(21)));
        Ok(())
    }

    // REGUA R3: o exemplo da ficha (nível 2).
    #[test]
    fn o_nivel_2_configura_o_stockfish_como_o_pychess() -> Resultado {
        let nivel = Nivel::novo(2)?;

        assert_eq!(
            nivel.configuracao(),
            [
                "setoption name Skill Level value 2",
                "setoption name UCI_LimitStrength value true",
                "setoption name UCI_Elo value 1507",
            ]
        );
        assert_eq!(nivel.pedido_de_lance(), "go depth 2");
        Ok(())
    }

    // REGUA R3: o Elo é 1320 + N × 93,5, truncado como no PyChess.
    #[test]
    fn o_elo_de_cada_nivel_segue_a_conta_do_pychess() -> Resultado {
        let elos: Vec<String> = [1, 3, 4, 18]
            .into_iter()
            .map(|numero| Nivel::novo(numero).map(|nivel| nivel.configuracao()[2].clone()))
            .collect::<Result<_, _>>()?;

        assert_eq!(
            elos,
            [
                "setoption name UCI_Elo value 1413",
                "setoption name UCI_Elo value 1600",
                "setoption name UCI_Elo value 1694",
                "setoption name UCI_Elo value 3003",
            ]
        );
        Ok(())
    }

    // REGUA R3: nos níveis 19 e 20 a força não é limitada.
    #[test]
    fn nos_niveis_19_e_20_a_forca_nao_e_limitada() -> Resultado {
        assert_eq!(
            Nivel::novo(19)?.configuracao()[1],
            "setoption name UCI_LimitStrength value false"
        );
        assert_eq!(
            Nivel::novo(20)?.configuracao()[0],
            "setoption name Skill Level value 20"
        );
        Ok(())
    }

    // REGUA R3: até o nível 3 ele pensa N lances; depois, um tempo fixo.
    #[test]
    fn a_partir_do_nivel_4_pensa_por_tempo_fixo() -> Resultado {
        assert_eq!(Nivel::novo(3)?.pedido_de_lance(), "go depth 3");
        assert_eq!(Nivel::novo(4)?.pedido_de_lance(), "go movetime 100");
        assert_eq!(Nivel::novo(20)?.pedido_de_lance(), "go movetime 100");
        Ok(())
    }
}
