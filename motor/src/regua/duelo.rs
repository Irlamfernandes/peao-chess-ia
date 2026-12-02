//! O duelo entre duas versões: muitas partidas, com aberturas sorteadas e cada abertura jogada
//! com as duas cores, para saber qual é mais forte com margem de erro (REGUA R15).
//!
//! O duelo só mede: nenhuma versão aprende com ele.

use std::io;
use std::sync::mpsc;
use std::thread;

use std::rc::Rc;

use crate::jogador::{Aleatorio, Jogador, Prazo, Relogio};
use crate::regras::cor::Cor;
use crate::regras::lance::Lance;
use crate::regras::posicao::Posicao;
use crate::regua::arbitro::{Adversario, Desfecho, arbitrar};
use crate::regua::placar::Placar;
use crate::versoes::Fabrica;

/// Quantos meios-lances sorteados abrem cada par de partidas.
pub const MEIOS_LANCES_DA_ABERTURA: usize = 4;

/// O lance nulo do UCI, para quando o rival não tem lance.
const SEM_LANCE: &str = "0000";

/// As cores da versão A em cada partida do par: `[primeira, segunda]`.
const CORES_DO_PAR: [Cor; 2] = [Cor::Brancas, Cor::Pretas];

/// Quantos desvios padrão cobrem 95% do acaso.
const DESVIOS_PARA_95: f64 = 1.96;

/// Quanto a pontuação pode chegar perto de 0 ou de 1 na conta da diferença de força.
const PONTUACAO_MINIMA: f64 = 0.001;

/// Quem duela, com que aberturas e quantas partidas ao mesmo tempo.
#[derive(Debug, Clone, Copy)]
pub struct Duelo {
    /// A versão A, de quem é o placar.
    pub versao_a: Fabrica,
    /// A versão B.
    pub versao_b: Fabrica,
    /// Quantos pares de partidas (cada abertura com as duas cores).
    pub pares: usize,
    /// A semente das aberturas e dos jogadores.
    pub semente: u64,
    /// Quantas partidas jogam ao mesmo tempo.
    pub simultaneas: usize,
    /// O tempo de cada lance e a hora de parar (REGUA R16).
    pub ritmo: Ritmo,
}

/// O tempo do duelo: quanto cada lance pode levar e quando não começa mais partida (REGUA R16).
#[derive(Debug, Clone, Copy)]
pub struct Ritmo {
    /// Os milissegundos de agora, no relógio do duelo.
    pub agora: fn() -> u64,
    /// Quantos milissegundos cada lance pode levar; `None` deixa cada versão com o seu orçamento.
    pub por_lance: Option<u64>,
    /// A hora, nesse relógio, a partir da qual nenhuma partida nova começa.
    pub parar_em: u64,
}

/// O duelo sem relógio: cada versão pensa pelo seu orçamento e todas as partidas são jogadas.
pub const SEM_PRESSA: Ritmo = Ritmo {
    agora: sem_relogio,
    por_lance: None,
    parar_em: u64::MAX,
};

/// O relógio parado do duelo sem pressa.
const fn sem_relogio() -> u64 {
    0
}

/// O relógio do duelo, como o jogador espera ver.
struct RelogioDoDuelo(fn() -> u64);

impl Relogio for RelogioDoDuelo {
    fn milissegundos(&self) -> u64 {
        (self.0)()
    }
}

/// Um jogador que, antes de cada lance, recebe o prazo de agora mais o tempo por lance
/// (REGUA R16).
pub struct ComPrazo {
    jogador: Box<dyn Jogador>,
    relogio: Rc<RelogioDoDuelo>,
    por_lance: u64,
}

impl ComPrazo {
    /// O jogador, o relógio e quantos milissegundos cada lance pode levar.
    #[must_use]
    pub fn novo(jogador: Box<dyn Jogador>, agora: fn() -> u64, por_lance: u64) -> Self {
        Self {
            jogador,
            relogio: Rc::new(RelogioDoDuelo(agora)),
            por_lance,
        }
    }
}

impl Jogador for ComPrazo {
    fn ver_a_partida(&mut self, anteriores: &[Posicao]) {
        self.jogador.ver_a_partida(anteriores);
    }

    fn escolher(&mut self, posicao: &Posicao) -> Option<Lance> {
        let ate = self.relogio.milissegundos() + self.por_lance;
        self.jogador.pensar_ate(Some(Prazo {
            relogio: self.relogio.clone(),
            ate,
        }));
        self.jogador.escolher(posicao)
    }

    fn nucleos(&self) -> usize {
        self.jogador.nucleos()
    }
}

/// Uma partida do duelo terminada, com o número dela.
type PartidaDoDuelo = io::Result<(usize, Desfecho)>;

/// Os primeiros meios-lances, sorteados entre os lances legais, a partir da semente.
#[must_use]
pub fn abertura(semente: u64, meios_lances: usize) -> Vec<Lance> {
    let mut sorteio = Aleatorio::com_semente(semente);
    (0..meios_lances)
        .scan(Posicao::inicial(), |posicao, _| {
            sorteio
                .escolher(posicao)
                .inspect(|&lance| *posicao = posicao.com_lance(lance))
        })
        .collect()
}

/// Um jogador que faz os lances da abertura e depois pensa sozinho.
pub struct Roteirizado {
    abertura: Vec<Lance>,
    jogador: Box<dyn Jogador>,
}

impl Roteirizado {
    /// O jogador com a abertura que ele precisa seguir.
    #[must_use]
    pub fn novo(abertura: Vec<Lance>, jogador: Box<dyn Jogador>) -> Self {
        Self { abertura, jogador }
    }
}

impl Jogador for Roteirizado {
    fn ver_a_partida(&mut self, anteriores: &[Posicao]) {
        self.jogador.ver_a_partida(anteriores);
    }

    fn escolher(&mut self, posicao: &Posicao) -> Option<Lance> {
        let meio_lance = 2 * (posicao.numero_do_lance.get() as usize - 1)
            + usize::from(posicao.vez == Cor::Pretas);
        self.abertura
            .get(meio_lance)
            .copied()
            .or_else(|| self.jogador.escolher(posicao))
    }
}

/// O rival do duelo, como adversário do árbitro: ele vê a partida e responde com o lance.
struct Rival(Roteirizado);

impl Adversario for Rival {
    fn responder(&mut self, posicao: &Posicao, lances: &[Lance]) -> io::Result<String> {
        let anteriores: Vec<Posicao> = lances
            .iter()
            .scan(Posicao::inicial(), |atual, &lance| {
                let antes = *atual;
                *atual = atual.com_lance(lance);
                Some(antes)
            })
            .collect();
        self.0.ver_a_partida(&anteriores);
        Ok(self
            .0
            .escolher(posicao)
            .map_or_else(|| SEM_LANCE.to_owned(), |lance| lance.to_string()))
    }
}

impl Duelo {
    /// Joga todas as partidas e devolve o placar da versão A, relatando cada uma ao terminar.
    ///
    /// # Errors
    /// Não há comunicação com processos de fora; o erro existe para o árbitro, que é comum à régua.
    pub fn jogar(&self, relatar: &mut dyn FnMut(&str)) -> io::Result<Placar> {
        self.jogar_e_guardar(relatar)
            .map(|desfechos| Placar::de(&desfechos))
    }

    /// Como [`Duelo::jogar`], devolvendo cada partida jogada, na ordem em que terminaram
    /// (REGUA R17).
    ///
    /// # Errors
    /// Não há comunicação com processos de fora; o erro existe para o árbitro, que é comum à régua.
    pub fn jogar_e_guardar(&self, relatar: &mut dyn FnMut(&str)) -> io::Result<Vec<Desfecho>> {
        let total = 2 * self.pares;
        let vagas = self.simultaneas.max(1);
        let (envio, chegada) = mpsc::channel::<PartidaDoDuelo>();
        thread::scope(|escopo| {
            (0..vagas).for_each(|vaga| {
                let envio = envio.clone();
                escopo.spawn(move || {
                    let _ = (vaga..total)
                        .step_by(vagas)
                        .take_while(|_| (self.ritmo.agora)() < self.ritmo.parar_em)
                        .try_for_each(|numero| {
                            envio.send(self.partida(numero).map(|d| (numero, d)))
                        });
                });
            });
            drop(envio);
            chegada
                .into_iter()
                .map(|partida| {
                    partida.map(|(numero, desfecho)| {
                        relatar(&relato(numero, total, &desfecho));
                        desfecho
                    })
                })
                .collect::<io::Result<Vec<_>>>()
        })
    }

    /// O jogador com o tempo por lance do ritmo, se houver.
    fn no_ritmo(&self, jogador: Box<dyn Jogador>) -> Box<dyn Jogador> {
        let agora = self.ritmo.agora;
        self.ritmo
            .por_lance
            .into_iter()
            .fold(jogador, |jogador, por_lance| {
                Box::new(ComPrazo::novo(jogador, agora, por_lance))
            })
    }

    /// A partida de número dado: a abertura do par, e A com a cor que lhe cabe.
    fn partida(&self, numero: usize) -> io::Result<Desfecho> {
        let par = (numero / 2) as u64;
        let semente = self.semente.wrapping_add(par);
        let abertura = abertura(semente, MEIOS_LANCES_DA_ABERTURA);
        let mut a = Roteirizado::novo(abertura.clone(), self.no_ritmo((self.versao_a)(semente)));
        let mut b = Rival(Roteirizado::novo(
            abertura,
            self.no_ritmo((self.versao_b)(semente)),
        ));
        arbitrar(&mut a, &mut b, CORES_DO_PAR[numero % 2])
    }
}

/// `Partida 3 de 40 · A de pretas: vitória em 41 lances`.
fn relato(numero: usize, total: usize, desfecho: &Desfecho) -> String {
    const CORES: [&str; 2] = ["brancas", "pretas"];
    const RESULTADOS: [&str; 3] = ["vitória", "empate", "derrota"];
    format!(
        "Partida {} de {total} · A de {}: {} em {} lances",
        numero + 1,
        CORES[desfecho.cor_da_ia.indice()],
        RESULTADOS[desfecho.resultado as usize],
        desfecho.lances.len().div_ceil(2)
    )
}

/// O que o placar diz sobre a força de A em relação a B.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Veredito {
    /// A fração dos pontos de A (vitória vale 1, empate meio).
    pub pontos: f64,
    /// A diferença de força estimada, em pontos Elo (positiva: A é mais forte).
    pub diferenca: f64,
    /// Até onde a diferença pode ir por acaso, para mais ou para menos (95%).
    pub margem: f64,
}

impl Veredito {
    /// O veredito de um placar.
    #[must_use]
    pub fn de(placar: Placar) -> Self {
        let partidas = f64::from(placar.partidas().max(1));
        let pontos = (f64::from(placar.vitorias) + f64::from(placar.empates) / 2.0) / partidas;
        let afastamento = |valor: f64, quantas: u32| f64::from(quantas) * (valor - pontos).powi(2);
        let variancia = (afastamento(1.0, placar.vitorias)
            + afastamento(0.5, placar.empates)
            + afastamento(0.0, placar.derrotas))
            / partidas;
        let erro = DESVIOS_PARA_95 * (variancia / partidas).sqrt();
        let diferenca = elo(pontos);
        Self {
            pontos,
            diferenca,
            margem: (elo(pontos + erro) - elo(pontos - erro)) / 2.0,
        }
    }

    /// A conclusão: só é "mais forte" ou "mais fraca" se o acaso não explica.
    #[must_use]
    pub fn conclusao(&self) -> &'static str {
        const CONCLUSOES: [&str; 3] = ["A é mais fraca", "pode ser sorte", "A é mais forte"];
        let acima = self.diferenca - self.margem > 0.0;
        let abaixo = self.diferenca + self.margem < 0.0;
        CONCLUSOES[1 + usize::from(acima) - usize::from(abaixo)]
    }
}

/// A diferença de força, em pontos Elo, que dá essa fração de pontos.
fn elo(pontos: f64) -> f64 {
    let limitada = pontos.clamp(PONTUACAO_MINIMA, 1.0 - PONTUACAO_MINIMA);
    -400.0 * (1.0 / limitada - 1.0).log10()
}

/// `v10 contra v9: 12 vitórias, 20 empates, 8 derrotas · 55,0% dos pontos · diferença: +35 ± 60
/// · pode ser sorte`.
#[must_use]
pub fn relato_do_duelo(nome_a: &str, nome_b: &str, placar: Placar) -> String {
    let veredito = Veredito::de(placar);
    let virgula = |texto: String| texto.replace('.', ",");
    format!(
        "{nome_a} contra {nome_b}: {} vitórias, {} empates, {} derrotas · {}% dos pontos · \
         diferença: {:+.0} ± {:.0} · {}",
        placar.vitorias,
        placar.empates,
        placar.derrotas,
        virgula(format!("{:.1}", 100.0 * veredito.pontos)),
        veredito.diferenca,
        veredito.margem,
        veredito.conclusao()
    )
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regua::arbitro::Resultado;
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::atomic::{AtomicU64, Ordering};

    // REGUA R15: a abertura é sorteada, legal e sempre a mesma para a mesma semente.
    #[test]
    fn a_abertura_e_sorteada_legal_e_repetivel() {
        let uma = abertura(7, MEIOS_LANCES_DA_ABERTURA);

        let legal = uma
            .iter()
            .try_fold(Posicao::inicial(), |posicao, &lance| {
                posicao
                    .lances_legais()
                    .contains(&lance)
                    .then(|| posicao.com_lance(lance))
            })
            .is_some();

        assert_eq!(uma.len(), MEIOS_LANCES_DA_ABERTURA);
        assert!(legal);
        assert_eq!(uma, abertura(7, MEIOS_LANCES_DA_ABERTURA));
        assert_ne!(uma, abertura(8, MEIOS_LANCES_DA_ABERTURA));
    }

    /// Um jogador que nunca joga: perde toda partida na primeira vez que for a vez dele.
    struct Desistente;

    impl Jogador for Desistente {
        fn escolher(&mut self, _posicao: &Posicao) -> Option<Lance> {
            None
        }
    }

    fn desistente(_semente: u64) -> Box<dyn Jogador> {
        Box::new(Desistente)
    }

    fn aleatorio(semente: u64) -> Box<dyn Jogador> {
        Box::new(Aleatorio::com_semente(semente))
    }

    // REGUA R15: os dois seguem a abertura; depois, cada um pensa sozinho.
    #[test]
    fn segue_a_abertura_e_depois_pensa() {
        let mut jogador = Roteirizado::novo(abertura(3, 2), desistente(0));
        let inicio = Posicao::inicial();
        let depois_da_abertura = abertura(3, 2)
            .iter()
            .fold(inicio, |posicao, &lance| posicao.com_lance(lance));

        jogador.ver_a_partida(&[]);

        assert_eq!(jogador.escolher(&inicio), abertura(3, 2).first().copied());
        assert_eq!(jogador.escolher(&depois_da_abertura), None);
    }

    // REGUA R15: o placar é o de A, com as duas cores, em todas as partidas.
    #[test]
    fn o_placar_e_da_versao_a() -> io::Result<()> {
        let duelo = Duelo {
            versao_a: desistente,
            versao_b: aleatorio,
            pares: 3,
            semente: 1,
            simultaneas: 2,
            ritmo: SEM_PRESSA,
        };
        let mut relatos = Vec::new();

        let placar = duelo.jogar(&mut |linha| relatos.push(linha.to_owned()))?;

        assert_eq!((placar.vitorias, placar.derrotas), (0, 6));
        assert_eq!(relatos.len(), 6);
        assert!(
            relatos
                .iter()
                .any(|linha| linha.contains("A de pretas: derrota"))
        );
        Ok(())
    }

    // REGUA R17: o duelo devolve cada partida jogada, com os lances e a cor de A.
    #[test]
    fn devolve_cada_partida_jogada() -> io::Result<()> {
        let duelo = Duelo {
            versao_a: aleatorio,
            versao_b: desistente,
            pares: 2,
            semente: 1,
            simultaneas: 2,
            ritmo: SEM_PRESSA,
        };

        let partidas = duelo.jogar_e_guardar(&mut |_| ())?;

        assert_eq!(partidas.len(), 4);
        assert!(
            partidas
                .iter()
                .any(|partida| partida.cor_da_ia == Cor::Pretas)
        );
        assert!(partidas.iter().all(|partida| !partida.lances.is_empty()));
        Ok(())
    }

    // REGUA R15: quando o rival fica sem lance, ele manda o lance nulo e perde.
    #[test]
    fn o_rival_sem_lance_perde() -> io::Result<()> {
        let duelo = Duelo {
            versao_a: aleatorio,
            versao_b: desistente,
            pares: 1,
            semente: 1,
            simultaneas: 1,
            ritmo: SEM_PRESSA,
        };

        let placar = duelo.jogar(&mut |_| ())?;

        assert_eq!(placar.vitorias, 2);
        Ok(())
    }

    /// Um jogador que anota os prazos e as vezes que viu a partida, e nunca joga.
    #[derive(Default)]
    struct Anotador {
        prazos: Rc<RefCell<Vec<u64>>>,
        vistas: Rc<RefCell<usize>>,
    }

    impl Jogador for Anotador {
        fn escolher(&mut self, _posicao: &Posicao) -> Option<Lance> {
            None
        }

        fn ver_a_partida(&mut self, _anteriores: &[Posicao]) {
            *self.vistas.borrow_mut() += 1;
        }

        fn pensar_ate(&mut self, prazo: Option<Prazo>) {
            self.prazos
                .borrow_mut()
                .extend(prazo.map(|prazo| prazo.ate));
        }

        fn nucleos(&self) -> usize {
            4
        }
    }

    fn mil_milissegundos() -> u64 {
        1_000
    }

    // REGUA R16: antes de cada lance, o jogador recebe o prazo de agora mais o tempo por lance;
    // o resto ele faz como faria sem prazo.
    #[test]
    fn com_prazo_cada_lance_tem_o_seu_tempo() {
        let anotador = Anotador::default();
        let (prazos, vistas) = (anotador.prazos.clone(), anotador.vistas.clone());
        let mut jogador = ComPrazo::novo(Box::new(anotador), mil_milissegundos, 100);

        jogador.ver_a_partida(&[]);
        let lance = jogador.escolher(&Posicao::inicial());
        jogador.escolher(&Posicao::inicial());

        assert_eq!(lance, None);
        assert_eq!(*prazos.borrow(), vec![1_100, 1_100]);
        assert_eq!(*vistas.borrow(), 1);
        assert_eq!(jogador.nucleos(), 4);
    }

    /// Um relógio que anda um milissegundo cada vez que é consultado.
    static RELOGIO_QUE_ANDA: AtomicU64 = AtomicU64::new(0);

    fn anda() -> u64 {
        RELOGIO_QUE_ANDA.fetch_add(1, Ordering::Relaxed)
    }

    // REGUA R16: na hora marcada, nenhuma partida nova começa.
    #[test]
    fn para_de_comecar_partidas_na_hora_marcada() -> io::Result<()> {
        let duelo = Duelo {
            versao_a: desistente,
            versao_b: aleatorio,
            pares: 5,
            semente: 1,
            simultaneas: 1,
            ritmo: Ritmo {
                agora: anda,
                por_lance: None,
                parar_em: 3,
            },
        };

        let placar = duelo.jogar(&mut |_| ())?;

        assert_eq!(placar.vitorias + placar.empates + placar.derrotas, 3);
        Ok(())
    }

    fn placar(vitorias: u32, empates: u32, derrotas: u32) -> Placar {
        Placar {
            vitorias,
            empates,
            derrotas,
            lances: 0,
        }
    }

    // REGUA R15: o veredito só afirma quando o acaso não explica a diferença.
    #[test]
    fn so_afirma_quando_o_acaso_nao_explica() {
        assert_eq!(
            Veredito::de(placar(30, 10, 10)).conclusao(),
            "A é mais forte"
        );
        assert_eq!(
            Veredito::de(placar(10, 10, 30)).conclusao(),
            "A é mais fraca"
        );
        assert_eq!(Veredito::de(placar(6, 0, 4)).conclusao(), "pode ser sorte");
    }

    // REGUA R15: metade dos pontos é força igual; mais pontos, diferença positiva.
    #[test]
    fn a_diferenca_segue_os_pontos() {
        let empate = Veredito::de(placar(10, 0, 10));
        let vantagem = Veredito::de(placar(30, 10, 10));

        assert!(empate.diferenca.abs() < 1e-9);
        assert!((vantagem.pontos - 0.7).abs() < 1e-9);
        assert!(vantagem.diferenca > 100.0);
        assert!(Veredito::de(placar(10, 0, 0)).diferenca.is_finite());
    }

    #[test]
    fn relata_o_duelo_inteiro() {
        let linha = relato_do_duelo("v10", "v9", placar(10, 0, 10));

        assert!(linha.starts_with("v10 contra v9: 10 vitórias, 0 empates, 10 derrotas · 50,0%"));
        assert!(linha.ends_with(" · pode ser sorte"));
    }

    #[test]
    fn relata_cada_partida() {
        let desfecho = Desfecho {
            resultado: Resultado::Vitoria,
            motivo: crate::regua::arbitro::Motivo::XequeMate,
            cor_da_ia: Cor::Pretas,
            lances: Vec::new(),
        };

        assert_eq!(
            relato(2, 40, &desfecho),
            "Partida 3 de 40 · A de pretas: vitória em 0 lances"
        );
    }
}
