//! O árbitro: conduz uma partida da régua e decide o desfecho pelas nossas regras (REGUA R1 e R2).

use std::io;
use std::ops::ControlFlow;

use crate::jogador::Jogador;
use crate::regras::cor::Cor;
use crate::regras::lance::Lance;
use crate::regras::partida::Partida;
use crate::regras::posicao::Posicao;

/// O adversário da régua: recebe a partida e responde o lance em texto UCI.
pub trait Adversario {
    /// O lance na posição, como o adversário mandou (pode ser inválido: o árbitro confere).
    ///
    /// Recebe também os lances desde a posição inicial, para o adversário enxergar as repetições.
    ///
    /// # Errors
    /// O erro de comunicação com o adversário: a medição para, em vez de virar resultado.
    fn responder(&mut self, posicao: &Posicao, lances: &[Lance]) -> io::Result<String>;
}

/// Como a partida acabou para a IA.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resultado {
    /// A IA ganhou.
    Vitoria,
    /// Ninguém ganhou.
    Empate,
    /// A IA perdeu.
    Derrota,
}

/// Por que a partida acabou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    /// Um rei levou mate.
    XequeMate,
    /// Quem tinha a vez ficou sem lance legal, sem estar em xeque.
    Afogamento,
    /// 50 lances sem captura nem lance de peão.
    RegraDos50Lances,
    /// Ninguém tem peças para dar mate.
    MaterialInsuficiente,
    /// A mesma posição três vezes.
    RepeticaoTripla,
    /// A partida chegou ao limite de lances da régua (REGUA R2).
    LimiteDeLances,
    /// A IA jogou um lance ilegal (ou nenhum).
    LanceIlegalDaIa,
    /// O adversário mandou um lance ilegal (ou um texto que não é lance).
    LanceIlegalDoAdversario,
}

/// O fim de uma partida da régua.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Desfecho {
    /// Vitória, empate ou derrota da IA.
    pub resultado: Resultado,
    /// Por que acabou.
    pub motivo: Motivo,
    /// A cor com que a IA jogou.
    pub cor_da_ia: Cor,
    /// Os lances jogados, em ordem, a partir da posição inicial.
    pub lances: Vec<Lance>,
}

/// O limite da régua: 300 lances (600 meios-lances) e a partida acaba empatada (REGUA R2).
pub const LIMITE_DE_MEIOS_LANCES: usize = 600;

/// O resultado de cada lado: `[se a vez é do adversário, se a vez é da IA]`.
type ResultadoPorVez = [Resultado; 2];

/// Tabela de despacho, pela ordem de [`EstadoDaPartida`](crate::regras::estado::EstadoDaPartida):
/// o fim pelas regras, se houver. No mate, perde quem tem a vez.
const FINS_PELAS_REGRAS: [Option<(ResultadoPorVez, Motivo)>; 6] = [
    None,
    Some(([Resultado::Vitoria, Resultado::Derrota], Motivo::XequeMate)),
    Some(([Resultado::Empate; 2], Motivo::Afogamento)),
    Some(([Resultado::Empate; 2], Motivo::RegraDos50Lances)),
    Some(([Resultado::Empate; 2], Motivo::MaterialInsuficiente)),
    Some(([Resultado::Empate; 2], Motivo::RepeticaoTripla)),
];

/// Quem jogou o lance ilegal perde: `[o adversário, a IA]`.
const LANCES_ILEGAIS: [(Resultado, Motivo); 2] = [
    (Resultado::Vitoria, Motivo::LanceIlegalDoAdversario),
    (Resultado::Derrota, Motivo::LanceIlegalDaIa),
];

/// Um passo da partida: segue, ou acaba com um desfecho (ou com a falha do adversário).
type Passo = ControlFlow<io::Result<Desfecho>>;

/// Pede o lance a quem tem a vez (a IA ou o adversário).
type Pedido = fn(&mut Mesa<'_>) -> io::Result<Option<Lance>>;

/// Tabela de despacho: a vez é da IA? (0 = não, 1 = sim) → a quem pedir o lance.
const PEDIDOS: [Pedido; 2] = [lance_do_adversario, lance_da_ia];

/// A partida em curso: o tabuleiro, os lances feitos e quem joga de cada lado.
struct Mesa<'a> {
    partida: Partida,
    lances: Vec<Lance>,
    ia: &'a mut dyn Jogador,
    adversario: &'a mut dyn Adversario,
    cor_da_ia: Cor,
}

/// Joga uma partida da posição inicial até o fim, com a IA na cor dada.
///
/// # Errors
/// O erro de comunicação com o adversário.
pub fn arbitrar(
    ia: &mut dyn Jogador,
    adversario: &mut dyn Adversario,
    cor_da_ia: Cor,
) -> io::Result<Desfecho> {
    arbitrar_com_limite(ia, adversario, cor_da_ia, LIMITE_DE_MEIOS_LANCES)
}

/// Como [`arbitrar`], com outro limite de meios-lances (para os testes).
fn arbitrar_com_limite(
    ia: &mut dyn Jogador,
    adversario: &mut dyn Adversario,
    cor_da_ia: Cor,
    limite: usize,
) -> io::Result<Desfecho> {
    let mut mesa = Mesa {
        partida: Partida::nova(Posicao::inicial()),
        lances: Vec::new(),
        ia,
        adversario,
        cor_da_ia,
    };
    let andamento = (0..limite).try_for_each(|_| mesa.passo());
    andamento
        .break_value()
        .unwrap_or_else(|| Ok(mesa.fim_no_limite()))
}

impl Mesa<'_> {
    /// Acaba pelas regras, se for o caso; senão, quem tem a vez joga.
    fn passo(&mut self) -> Passo {
        self.fim_pelas_regras()
            .map_or_else(|| self.jogar_a_vez(), |desfecho| Passo::Break(Ok(desfecho)))
    }

    /// No limite de lances vale o fim pelas regras, se houver (o último lance pode ter dado mate).
    fn fim_no_limite(&self) -> Desfecho {
        self.fim_pelas_regras()
            .unwrap_or_else(|| self.desfecho(Resultado::Empate, Motivo::LimiteDeLances))
    }

    fn fim_pelas_regras(&self) -> Option<Desfecho> {
        let vez = usize::from(self.vez_da_ia());
        FINS_PELAS_REGRAS[self.partida.estado() as usize]
            .map(|(resultados, motivo)| self.desfecho(resultados[vez], motivo))
    }

    fn jogar_a_vez(&mut self) -> Passo {
        let vez_da_ia = self.vez_da_ia();
        match PEDIDOS[usize::from(vez_da_ia)](self) {
            Ok(lance) => self.aplicar(lance, vez_da_ia),
            Err(erro) => Passo::Break(Err(erro)),
        }
    }

    /// Joga o lance, se for legal; um lance ilegal (ou nenhum) é derrota de quem o fez.
    fn aplicar(&mut self, lance: Option<Lance>, vez_da_ia: bool) -> Passo {
        let Some(jogado) = lance.filter(|&lance| self.partida.jogar(lance).is_ok()) else {
            let (resultado, motivo) = LANCES_ILEGAIS[usize::from(vez_da_ia)];
            return Passo::Break(Ok(self.desfecho(resultado, motivo)));
        };
        self.lances.push(jogado);
        Passo::Continue(())
    }

    fn vez_da_ia(&self) -> bool {
        self.partida.posicao().vez == self.cor_da_ia
    }

    fn desfecho(&self, resultado: Resultado, motivo: Motivo) -> Desfecho {
        Desfecho {
            resultado,
            motivo,
            cor_da_ia: self.cor_da_ia,
            lances: self.lances.clone(),
        }
    }
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "mesma assinatura do pedido ao adversário, para caber na tabela PEDIDOS"
)]
fn lance_da_ia(mesa: &mut Mesa<'_>) -> io::Result<Option<Lance>> {
    mesa.ia.ver_a_partida(mesa.partida.anteriores());
    Ok(mesa.ia.escolher(mesa.partida.posicao()))
}

/// O texto do adversário, se for um lance; um texto estranho conta como lance ilegal.
fn lance_do_adversario(mesa: &mut Mesa<'_>) -> io::Result<Option<Lance>> {
    mesa.adversario
        .responder(mesa.partida.posicao(), &mesa.lances)
        .map(|texto| Lance::de_texto(&texto).ok())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::jogador::Aleatorio;
    use std::collections::VecDeque;

    type Erro = Box<dyn std::error::Error>;

    /// Um jogador que faz os lances de um roteiro, em ordem.
    struct Roteiro(VecDeque<Lance>);

    impl Roteiro {
        fn de(lances: &[&str]) -> Result<Self, Erro> {
            Ok(Self(
                lances
                    .iter()
                    .map(|texto| Lance::de_texto(texto))
                    .collect::<Result<_, _>>()?,
            ))
        }
    }

    impl Jogador for Roteiro {
        fn escolher(&mut self, _posicao: &Posicao) -> Option<Lance> {
            self.0.pop_front()
        }
    }

    /// Um adversário que responde os textos de um roteiro, em ordem.
    struct AdversarioRoteirizado(VecDeque<&'static str>);

    impl Adversario for AdversarioRoteirizado {
        fn responder(&mut self, _posicao: &Posicao, _lances: &[Lance]) -> io::Result<String> {
            Ok(self.0.pop_front().unwrap_or("(none)").to_owned())
        }
    }

    fn adversario(textos: &[&'static str]) -> AdversarioRoteirizado {
        AdversarioRoteirizado(textos.iter().copied().collect())
    }

    // REGUA R2: o mate do pastor ao contrário (mate do louco): a IA de brancas leva mate.
    #[test]
    fn a_ia_que_leva_mate_perde() -> Result<(), Erro> {
        let mut ia = Roteiro::de(&["f2f3", "g2g4"])?;
        let mut contra = adversario(&["e7e5", "d8h4"]);

        let desfecho = arbitrar(&mut ia, &mut contra, Cor::Brancas)?;

        assert_eq!(desfecho.resultado, Resultado::Derrota);
        assert_eq!(desfecho.motivo, Motivo::XequeMate);
        assert_eq!(desfecho.lances.len(), 4);
        Ok(())
    }

    // REGUA R2: a IA de pretas dá o mate do louco.
    #[test]
    fn a_ia_que_da_mate_vence() -> Result<(), Erro> {
        let mut ia = Roteiro::de(&["e7e5", "d8h4"])?;
        let mut contra = adversario(&["f2f3", "g2g4"]);

        let desfecho = arbitrar(&mut ia, &mut contra, Cor::Pretas)?;

        assert_eq!(desfecho.resultado, Resultado::Vitoria);
        assert_eq!(desfecho.cor_da_ia, Cor::Pretas);
        Ok(())
    }

    // REGUA R1: o exemplo da ficha (e2e5 na posição inicial).
    #[test]
    fn o_lance_ilegal_do_adversario_e_derrota_dele() -> Result<(), Erro> {
        let mut ia = Roteiro::de(&[])?;
        let mut contra = adversario(&["e2e5"]);

        let desfecho = arbitrar(&mut ia, &mut contra, Cor::Pretas)?;

        assert_eq!(desfecho.resultado, Resultado::Vitoria);
        assert_eq!(desfecho.motivo, Motivo::LanceIlegalDoAdversario);
        assert_eq!(desfecho.lances.len(), 0);
        Ok(())
    }

    // REGUA R1: um texto que nem é lance também é lance ilegal.
    #[test]
    fn um_texto_que_nao_e_lance_e_derrota_do_adversario() -> Result<(), Erro> {
        let mut ia = Roteiro::de(&["e2e4"])?;
        let mut contra = adversario(&["(none)"]);

        let desfecho = arbitrar(&mut ia, &mut contra, Cor::Brancas)?;

        assert_eq!(desfecho.motivo, Motivo::LanceIlegalDoAdversario);
        assert_eq!(desfecho.lances.len(), 1);
        Ok(())
    }

    // REGUA R1: a IA também perde se jogar um lance ilegal (ou nenhum).
    #[test]
    fn o_lance_ilegal_da_ia_e_derrota_dela() -> Result<(), Erro> {
        let mut ilegal = Roteiro::de(&["e2e5"])?;
        let mut nenhum = Roteiro::de(&[])?;

        let com_ilegal = arbitrar(&mut ilegal, &mut adversario(&[]), Cor::Brancas)?;
        let sem_lance = arbitrar(&mut nenhum, &mut adversario(&[]), Cor::Brancas)?;

        assert_eq!(com_ilegal.resultado, Resultado::Derrota);
        assert_eq!(com_ilegal.motivo, Motivo::LanceIlegalDaIa);
        assert_eq!(sem_lance.motivo, Motivo::LanceIlegalDaIa);
        Ok(())
    }

    // REGUA R2: os cavalos vão e voltam até a mesma posição aparecer três vezes.
    #[test]
    fn a_repeticao_tripla_e_empate() -> Result<(), Erro> {
        let mut ia = Roteiro::de(&["g1f3", "f3g1", "g1f3", "f3g1"])?;
        let mut contra = adversario(&["g8f6", "f6g8", "g8f6", "f6g8"]);

        let desfecho = arbitrar(&mut ia, &mut contra, Cor::Brancas)?;

        assert_eq!(desfecho.resultado, Resultado::Empate);
        assert_eq!(desfecho.motivo, Motivo::RepeticaoTripla);
        Ok(())
    }

    /// Um adversário que sorteia lances legais, como a v0.
    struct AdversarioAleatorio(Aleatorio);

    impl Adversario for AdversarioAleatorio {
        fn responder(&mut self, posicao: &Posicao, _lances: &[Lance]) -> io::Result<String> {
            Ok(self
                .0
                .escolher(posicao)
                .map_or_else(String::new, |lance| lance.to_string()))
        }
    }

    /// Um jogador que anota quantas posições anteriores viu e sorteia o lance.
    struct Atento {
        vistas: Vec<usize>,
        sorteio: Aleatorio,
    }

    impl Jogador for Atento {
        fn ver_a_partida(&mut self, anteriores: &[Posicao]) {
            self.vistas.push(anteriores.len());
        }

        fn escolher(&mut self, posicao: &Posicao) -> Option<Lance> {
            self.sorteio.escolher(posicao)
        }
    }

    // v9 R3: antes de cada lance dela, a IA vê as posições anteriores da partida.
    #[test]
    fn o_arbitro_mostra_a_partida_ao_jogador() -> Result<(), Erro> {
        let mut ia = Atento {
            vistas: Vec::new(),
            sorteio: Aleatorio::com_semente(1),
        };
        let mut adversario = AdversarioRoteirizado(VecDeque::from(["e7e5", "a1a1"]));

        arbitrar(&mut ia, &mut adversario, Cor::Brancas)?;

        assert_eq!(ia.vistas, [0, 2]);
        Ok(())
    }

    // REGUA R2: duas v0 jogando entre si sempre terminam, pelas regras ou pelo limite.
    #[test]
    fn toda_partida_termina() -> Result<(), Erro> {
        let desfechos: Vec<Desfecho> = (0..5)
            .map(|semente| {
                arbitrar(
                    &mut Aleatorio::com_semente(semente),
                    &mut AdversarioAleatorio(Aleatorio::com_semente(semente + 100)),
                    Cor::Brancas,
                )
            })
            .collect::<io::Result<_>>()?;

        assert!(
            desfechos
                .iter()
                .all(|desfecho| desfecho.lances.len() <= LIMITE_DE_MEIOS_LANCES)
        );
        Ok(())
    }

    // REGUA R2: no limite de lances, a partida acaba empatada.
    #[test]
    fn no_limite_de_lances_e_empate() -> Result<(), Erro> {
        let mut ia = Roteiro::de(&["g1f3", "f3g1"])?;
        let mut contra = adversario(&["g8f6", "f6g8"]);

        let desfecho = arbitrar_com_limite(&mut ia, &mut contra, Cor::Brancas, 3)?;

        assert_eq!(desfecho.resultado, Resultado::Empate);
        assert_eq!(desfecho.motivo, Motivo::LimiteDeLances);
        assert_eq!(desfecho.lances.len(), 3);
        Ok(())
    }

    // REGUA R2: se o último lance antes do limite der mate, vale o mate.
    #[test]
    fn o_mate_no_ultimo_lance_vale_mais_que_o_limite() -> Result<(), Erro> {
        let mut ia = Roteiro::de(&["f2f3", "g2g4"])?;
        let mut contra = adversario(&["e7e5", "d8h4"]);

        let desfecho = arbitrar_com_limite(&mut ia, &mut contra, Cor::Brancas, 4)?;

        assert_eq!(desfecho.motivo, Motivo::XequeMate);
        Ok(())
    }

    /// Um adversário cuja comunicação falha.
    struct AdversarioQuebrado;

    impl Adversario for AdversarioQuebrado {
        fn responder(&mut self, _posicao: &Posicao, _lances: &[Lance]) -> io::Result<String> {
            Err(io::Error::other("o Stockfish fechou"))
        }
    }

    // A falha de comunicação para a medição: nunca vira vitória da IA.
    #[test]
    fn a_falha_do_adversario_nao_vira_resultado() -> Result<(), Erro> {
        let mut ia = Roteiro::de(&["e2e4"])?;

        let desfecho = arbitrar(&mut ia, &mut AdversarioQuebrado, Cor::Brancas);

        assert!(desfecho.is_err());
        Ok(())
    }
}
