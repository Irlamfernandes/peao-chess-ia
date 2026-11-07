//! A medição: sobe a escada, jogando as partidas de cada nível, e relata o que acontece.

use std::io;
use std::sync::mpsc::{self, Sender};
use std::thread;

use crate::jogador::Jogador;
use crate::regua::andamento::JaJogadas;
use crate::regua::arbitro::{Adversario, Desfecho, arbitrar};
use crate::regua::nivel::Nivel;
use crate::regua::placar::{Placar, cor_da_ia, subir_a_escada};

/// Os nomes, pela ordem de [`Resultado`](crate::regua::arbitro::Resultado).
const NOMES_DOS_RESULTADOS: [&str; 3] = ["vitória", "empate", "derrota"];

/// Os nomes, pela ordem de [`Motivo`](crate::regua::arbitro::Motivo).
const NOMES_DOS_MOTIVOS: [&str; 8] = [
    "xeque-mate",
    "afogamento",
    "regra dos 50 lances",
    "material insuficiente",
    "repetição tripla",
    "limite de lances",
    "lance ilegal da IA",
    "lance ilegal do adversário",
];

/// Os nomes das cores, pelo índice da cor.
const NOMES_DAS_CORES: [&str; 2] = ["brancas", "pretas"];

/// Quantas sementes cada medição reserva para as suas partidas.
const SEMENTES_POR_MEDICAO: u64 = 1_000;

/// O adversário da régua por inteiro: além de jogar, ele ajusta a força e começa partidas.
pub trait AdversarioDaRegua: Adversario {
    /// Deixa o adversário com a força do nível e devolve o nome dele.
    ///
    /// # Errors
    /// O erro de comunicação com o adversário.
    fn preparar(&mut self, nivel: Nivel) -> io::Result<String>;

    /// Avisa que vai começar uma partida nova.
    ///
    /// # Errors
    /// O erro de comunicação com o adversário.
    fn nova_partida(&mut self) -> io::Result<()>;
}

/// Cria o jogador da versão medida, com a semente da partida.
pub type FabricaDeJogador<'a> = &'a (dyn Fn(u64) -> Box<dyn Jogador> + Sync);

/// Um adversário que pode jogar em paralelo com os outros (REGUA R14).
pub type AdversarioEmParalelo = Box<dyn AdversarioDaRegua + Send>;

/// O que já foi jogado e como guardar cada partida nova (REGUA R13).
pub struct Retomada<'a> {
    /// As partidas que não precisam ser jogadas de novo.
    pub jogadas: &'a JaJogadas,
    /// Guarda uma partida, pelo número do nível e o índice dela.
    pub guardar: &'a mut dyn FnMut(u8, usize, &Desfecho) -> io::Result<()>,
}

/// Uma partida terminada, ou o erro que a interrompeu.
type PartidaJogada = io::Result<(usize, Desfecho)>;

/// O que foi medido num nível: o placar e cada partida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NivelMedido {
    /// O nível.
    pub nivel: Nivel,
    /// Vitórias, empates, derrotas e duração.
    pub placar: Placar,
    /// As partidas, na ordem em que foram jogadas.
    pub desfechos: Vec<Desfecho>,
}

/// O resultado de uma medição: quem foi o adversário e o que aconteceu em cada nível.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Medicao {
    /// O nome que o adversário informou (ex.: `Stockfish 16`).
    pub adversario: String,
    /// Os níveis medidos, do 1 até o primeiro sem vitória.
    pub niveis: Vec<NivelMedido>,
}

/// As condições da medição (REGUA R4 e R9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Condicoes {
    /// Quantas partidas em cada nível.
    pub partidas_por_nivel: usize,
    /// A semente da IA; cada partida usa uma semente derivada dela.
    pub semente: u64,
}

/// Mede a versão: sobe a escada contra os adversários e relata cada partida e cada nível.
///
/// As partidas de um nível se dividem entre os adversários, que jogam ao mesmo tempo. O que
/// já está em `retomada` não é jogado de novo.
///
/// # Errors
/// O erro de comunicação com um adversário, que interrompe a medição.
pub fn medir(
    fabrica: FabricaDeJogador<'_>,
    adversarios: &mut [AdversarioEmParalelo],
    condicoes: Condicoes,
    mut retomada: Retomada<'_>,
    relatar: &mut dyn FnMut(&str),
) -> io::Result<Medicao> {
    let mut nome = String::new();
    let mut niveis = Vec::new();
    subir_a_escada(|nivel| {
        nome = preparar_todos(adversarios, nivel)?;
        let mesa = Mesa {
            fabrica,
            condicoes,
            nivel,
        };
        let medido = mesa.jogar_o_nivel(adversarios, &mut retomada, relatar)?;
        relatar(&relato_do_nivel(&medido));
        let placar = medido.placar;
        niveis.push(medido);
        Ok(placar)
    })?;
    Ok(Medicao {
        adversario: nome,
        niveis,
    })
}

/// Deixa todos os adversários com a força do nível e devolve o nome deles.
fn preparar_todos(adversarios: &mut [AdversarioEmParalelo], nivel: Nivel) -> io::Result<String> {
    adversarios
        .iter_mut()
        .try_fold(String::new(), |_, adversario| adversario.preparar(nivel))
}

/// O que é igual em todas as partidas de um nível.
struct Mesa<'a> {
    fabrica: FabricaDeJogador<'a>,
    condicoes: Condicoes,
    nivel: Nivel,
}

impl Mesa<'_> {
    fn jogar_o_nivel(
        &self,
        adversarios: &mut [AdversarioEmParalelo],
        retomada: &mut Retomada<'_>,
        relatar: &mut dyn FnMut(&str),
    ) -> io::Result<NivelMedido> {
        let (prontas, pendentes) = self.separar(retomada.jogadas);
        let novas = self.jogar_ao_mesmo_tempo(adversarios, &pendentes, retomada, relatar)?;
        let mut partidas: Vec<_> = prontas.into_iter().chain(novas).collect();
        partidas.sort_by_key(|&(indice, _)| indice);
        let desfechos: Vec<_> = partidas.into_iter().map(|(_, desfecho)| desfecho).collect();
        Ok(NivelMedido {
            nivel: self.nivel,
            placar: Placar::de(&desfechos),
            desfechos,
        })
    }

    /// As partidas do nível que já foram jogadas e os índices das que faltam.
    fn separar(&self, jogadas: &JaJogadas) -> (Vec<(usize, Desfecho)>, Vec<usize>) {
        let indices = 0..self.condicoes.partidas_por_nivel;
        let guardada = |indice| jogadas.get(&(self.nivel.numero(), indice));
        let prontas = indices
            .clone()
            .filter_map(|indice| guardada(indice).map(|desfecho| (indice, desfecho.clone())))
            .collect();
        let pendentes = indices
            .filter(|&indice| guardada(indice).is_none())
            .collect();
        (prontas, pendentes)
    }

    /// Cada adversário joga a sua parte das partidas numa linha de execução. Só esta linha
    /// guarda e relata, conforme as partidas terminam.
    fn jogar_ao_mesmo_tempo(
        &self,
        adversarios: &mut [AdversarioEmParalelo],
        pendentes: &[usize],
        retomada: &mut Retomada<'_>,
        relatar: &mut dyn FnMut(&str),
    ) -> io::Result<Vec<(usize, Desfecho)>> {
        let vagas = adversarios.len().max(1);
        let (envio, chegada) = mpsc::channel();
        thread::scope(|escopo| {
            for (vaga, adversario) in adversarios.iter_mut().enumerate() {
                let envio = envio.clone();
                let minhas: Vec<_> = pendentes
                    .iter()
                    .copied()
                    .skip(vaga)
                    .step_by(vagas)
                    .collect();
                escopo.spawn(move || self.jogar_as_partidas(adversario, &minhas, &envio));
            }
            drop(envio);
            chegada
                .into_iter()
                .map(|partida| self.registrar(partida?, retomada, relatar))
                .collect()
        })
    }

    /// Joga uma partida depois da outra, e para na primeira falha ou se ninguém mais escuta.
    fn jogar_as_partidas(
        &self,
        adversario: &mut AdversarioEmParalelo,
        minhas: &[usize],
        envio: &Sender<PartidaJogada>,
    ) {
        let _ = minhas.iter().try_for_each(|&indice| {
            let jogada = self.jogar_a_partida(adversario, indice);
            let falhou = jogada.is_err();
            envio
                .send(jogada.map(|desfecho| (indice, desfecho)))
                .ok()
                .filter(|()| !falhou)
        });
    }

    fn jogar_a_partida(
        &self,
        adversario: &mut AdversarioEmParalelo,
        indice: usize,
    ) -> io::Result<Desfecho> {
        adversario.nova_partida()?;
        let mut ia = (self.fabrica)(self.semente_da_partida(indice));
        arbitrar(ia.as_mut(), adversario.as_mut(), cor_da_ia(indice))
    }

    /// Guarda a partida antes de relatar: o que apareceu na tela já não se perde.
    fn registrar(
        &self,
        (indice, desfecho): (usize, Desfecho),
        retomada: &mut Retomada<'_>,
        relatar: &mut dyn FnMut(&str),
    ) -> io::Result<(usize, Desfecho)> {
        (retomada.guardar)(self.nivel.numero(), indice, &desfecho)?;
        relatar(&relato_da_partida(self.nivel, indice, &desfecho));
        Ok((indice, desfecho))
    }

    /// A semente da medição vezes mil, mais o número da partida na medição (1, 2, 3...).
    fn semente_da_partida(&self, indice: usize) -> u64 {
        let anteriores = usize::from(self.nivel.numero() - 1) * self.condicoes.partidas_por_nivel;
        let numero = u64::try_from(anteriores + indice + 1).unwrap_or_default();
        self.condicoes
            .semente
            .wrapping_mul(SEMENTES_POR_MEDICAO)
            .wrapping_add(numero)
    }
}

/// `Nível 1 · partida 2 (pretas): derrota (xeque-mate) em 23 lances`.
fn relato_da_partida(nivel: Nivel, indice: usize, desfecho: &Desfecho) -> String {
    let lances = u32::try_from(desfecho.lances.len().div_ceil(2)).unwrap_or(u32::MAX);
    format!(
        "Nível {} · partida {} ({}): {} ({}) em {}",
        nivel.numero(),
        indice + 1,
        NOMES_DAS_CORES[desfecho.cor_da_ia.indice()],
        NOMES_DOS_RESULTADOS[desfecho.resultado as usize],
        NOMES_DOS_MOTIVOS[desfecho.motivo as usize],
        quantidade(lances, "lance", "lances"),
    )
}

/// `Nível 1: 0 vitórias, 1 empate, 9 derrotas · média de 21,4 lances por partida`.
fn relato_do_nivel(medido: &NivelMedido) -> String {
    let placar = medido.placar;
    let media = placar.media_de_lances();
    let unidade = ["lances", "lance"][usize::from(media < 2.0)];
    format!(
        "Nível {}: {}, {}, {} · média de {} {unidade} por partida",
        medido.nivel.numero(),
        quantidade(placar.vitorias, "vitória", "vitórias"),
        quantidade(placar.empates, "empate", "empates"),
        quantidade(placar.derrotas, "derrota", "derrotas"),
        format!("{media:.1}").replace('.', ","),
    )
}

/// O número com a palavra no singular (só para 1) ou no plural.
fn quantidade(numero: u32, singular: &str, plural: &str) -> String {
    format!("{numero} {}", [plural, singular][usize::from(numero == 1)])
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::lance::Lance;
    use crate::regras::posicao::Posicao;
    use crate::regua::arbitro::Resultado;
    use std::sync::{Arc, Mutex};

    /// Mede do começo, sem nada guardado.
    fn medir_do_zero(
        fabrica: FabricaDeJogador<'_>,
        adversarios: &mut [AdversarioEmParalelo],
        relatar: &mut dyn FnMut(&str),
    ) -> io::Result<Medicao> {
        let retomada = Retomada {
            jogadas: &JaJogadas::new(),
            guardar: &mut |_, _, _| Ok(()),
        };
        medir(fabrica, adversarios, DUAS_POR_NIVEL, retomada, relatar)
    }

    /// Um adversário que leva o mate do louco quando joga de brancas e o dá quando joga de pretas.
    ///
    /// Com o jogador `Louco`, a IA vence com as pretas e perde com as brancas: 5 V e 5 D por nível.
    #[derive(Default, Clone)]
    struct AdversarioDoLouco {
        comandos: Arc<Mutex<Vec<String>>>,
    }

    impl AdversarioDoLouco {
        fn anotar(&self, comando: &str) {
            self.comandos
                .lock()
                .iter_mut()
                .for_each(|lista| lista.push(comando.to_owned()));
        }

        fn anotados(&self) -> Vec<String> {
            self.comandos
                .lock()
                .map(|lista| lista.clone())
                .unwrap_or_default()
        }
    }

    impl Adversario for AdversarioDoLouco {
        fn responder(&mut self, _posicao: &Posicao, lances: &[Lance]) -> io::Result<String> {
            let roteiro = ["f2f3", "e7e5", "g2g4", "d8h4"];
            Ok(roteiro[lances.len()].to_owned())
        }
    }

    impl AdversarioDaRegua for AdversarioDoLouco {
        fn preparar(&mut self, nivel: Nivel) -> io::Result<String> {
            self.anotar(&format!("preparar {}", nivel.numero()));
            Ok("Louco 1.0".to_owned())
        }

        fn nova_partida(&mut self) -> io::Result<()> {
            self.anotar("nova partida");
            Ok(())
        }
    }

    /// A IA que segue o mesmo roteiro do mate do louco.
    struct Louco;

    impl Jogador for Louco {
        fn escolher(&mut self, posicao: &Posicao) -> Option<Lance> {
            let roteiro = ["f2f3", "e7e5", "g2g4", "d8h4"];
            let meio_lance = usize::from(posicao.vez == crate::regras::cor::Cor::Pretas)
                + 2 * usize::try_from(posicao.numero_do_lance.get() - 1).unwrap_or_default();
            Lance::de_texto(roteiro[meio_lance]).ok()
        }
    }

    fn fabrica_do_louco(_semente: u64) -> Box<dyn Jogador> {
        Box::new(Louco)
    }

    fn medir_o_louco(adversario: &AdversarioDoLouco) -> io::Result<Medicao> {
        let mut adversarios: [AdversarioEmParalelo; 1] = [Box::new(adversario.clone())];
        medir_do_zero(&fabrica_do_louco, &mut adversarios, &mut |_| ())
    }

    const DUAS_POR_NIVEL: Condicoes = Condicoes {
        partidas_por_nivel: 2,
        semente: 7,
    };

    #[test]
    fn vencendo_alguma_em_todo_nivel_sobe_a_escada_inteira() -> io::Result<()> {
        let adversario = AdversarioDoLouco::default();

        let medicao = medir_o_louco(&adversario)?;

        assert_eq!(medicao.adversario, "Louco 1.0");
        assert_eq!(medicao.niveis.len(), 20);
        assert_eq!(medicao.niveis[0].placar.vitorias, 1);
        assert_eq!(medicao.niveis[0].placar.derrotas, 1);
        assert_eq!(medicao.niveis[0].desfechos[1].resultado, Resultado::Vitoria);
        Ok(())
    }

    #[test]
    fn prepara_o_nivel_e_avisa_cada_partida_nova() -> io::Result<()> {
        let adversario = AdversarioDoLouco::default();

        medir_o_louco(&adversario)?;

        assert_eq!(
            adversario.anotados()[..4],
            ["preparar 1", "nova partida", "nova partida", "preparar 2"]
        );
        Ok(())
    }

    /// Um adversário que sempre abre com e4 (e nunca chega a perder: a IA desiste antes).
    struct SoE4;

    impl Adversario for SoE4 {
        fn responder(&mut self, _posicao: &Posicao, _lances: &[Lance]) -> io::Result<String> {
            Ok("e2e4".to_owned())
        }
    }

    impl AdversarioDaRegua for SoE4 {
        fn preparar(&mut self, _nivel: Nivel) -> io::Result<String> {
            Ok("Só e4".to_owned())
        }

        fn nova_partida(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// Uma IA que nunca joga: perde toda partida na primeira vez que for a vez dela.
    struct Desistente;

    impl Jogador for Desistente {
        fn escolher(&mut self, _posicao: &Posicao) -> Option<Lance> {
            None
        }
    }

    // REGUA R6: sem vitória no nível 1, a medição para nele.
    #[test]
    fn sem_vitoria_para_no_nivel_1_e_relata_cada_partida() -> io::Result<()> {
        let fabrica = |_| Box::new(Desistente) as Box<dyn Jogador>;
        let mut relato = Vec::new();
        let mut guardar = |linha: &str| relato.push(linha.to_owned());

        let mut adversarios: [AdversarioEmParalelo; 1] = [Box::new(SoE4)];
        let medicao = medir_do_zero(&fabrica, &mut adversarios, &mut guardar)?;

        assert_eq!(medicao.niveis.len(), 1);
        assert_eq!(
            relato,
            [
                "Nível 1 · partida 1 (brancas): derrota (lance ilegal da IA) em 0 lances",
                "Nível 1 · partida 2 (pretas): derrota (lance ilegal da IA) em 1 lance",
                "Nível 1: 0 vitórias, 0 empates, 2 derrotas · média de 0,5 lance por partida",
            ]
        );
        Ok(())
    }

    // As sementes de cada partida são diferentes, mas sempre as mesmas para a mesma medição.
    #[test]
    fn cada_partida_tem_a_sua_semente() -> io::Result<()> {
        let sementes = Mutex::new(Vec::new());
        let fabrica = |semente| {
            sementes
                .lock()
                .iter_mut()
                .for_each(|lista| lista.push(semente));
            Box::new(Desistente) as Box<dyn Jogador>
        };
        let mut adversarios: [AdversarioEmParalelo; 1] = [Box::new(SoE4)];

        medir_do_zero(&fabrica, &mut adversarios, &mut |_| ())?;

        assert_eq!(sementes.lock().ok().as_deref(), Some(&vec![7_001, 7_002]));
        Ok(())
    }

    fn desistiu() -> Desfecho {
        Desfecho {
            resultado: Resultado::Derrota,
            motivo: crate::regua::arbitro::Motivo::LanceIlegalDaIa,
            cor_da_ia: crate::regras::cor::Cor::Brancas,
            lances: Vec::new(),
        }
    }

    // REGUA R13: a partida guardada entra no placar sem ser jogada, e a nova é guardada.
    #[test]
    fn nao_joga_de_novo_a_partida_ja_guardada() -> io::Result<()> {
        let fabrica = |_| Box::new(Desistente) as Box<dyn Jogador>;
        let adversario = AdversarioDoLouco::default();
        let mut adversarios: [AdversarioEmParalelo; 1] = [Box::new(adversario.clone())];
        let jogadas = JaJogadas::from([((1, 0), desistiu())]);
        let mut guardadas = Vec::new();
        let retomada = Retomada {
            jogadas: &jogadas,
            guardar: &mut |nivel, indice, _| {
                guardadas.push((nivel, indice));
                Ok(())
            },
        };

        let medido = medir(
            &fabrica,
            &mut adversarios,
            DUAS_POR_NIVEL,
            retomada,
            &mut |_| (),
        );

        let medicao = medido?;
        assert_eq!(medicao.niveis[0].placar.derrotas, 2);
        assert_eq!(guardadas, [(1, 1)]);
        assert_eq!(adversario.anotados(), ["preparar 1", "nova partida"]);
        Ok(())
    }

    // REGUA R13: sem conseguir guardar, a medição para: senão a retomada mentiria.
    #[test]
    fn a_falha_ao_guardar_interrompe_a_medicao() {
        let fabrica = |_| Box::new(Desistente) as Box<dyn Jogador>;
        let mut adversarios: [AdversarioEmParalelo; 1] = [Box::new(SoE4)];
        let retomada = Retomada {
            jogadas: &JaJogadas::new(),
            guardar: &mut |_, _, _| Err(io::Error::other("disco cheio")),
        };

        let medicao = medir(
            &fabrica,
            &mut adversarios,
            DUAS_POR_NIVEL,
            retomada,
            &mut |_| (),
        );

        assert!(medicao.is_err());
    }

    // REGUA R14: cada adversário joga a sua parte, e o placar sai na ordem das partidas.
    #[test]
    fn as_partidas_se_dividem_entre_os_adversarios() -> io::Result<()> {
        let fabrica = |_| Box::new(Desistente) as Box<dyn Jogador>;
        let [um, outro] = [AdversarioDoLouco::default(), AdversarioDoLouco::default()];
        let mut adversarios: [AdversarioEmParalelo; 2] =
            [Box::new(um.clone()), Box::new(outro.clone())];

        let medicao = medir_do_zero(&fabrica, &mut adversarios, &mut |_| ())?;

        assert_eq!(um.anotados(), ["preparar 1", "nova partida"]);
        assert_eq!(outro.anotados(), ["preparar 1", "nova partida"]);
        assert_eq!(medicao.niveis[0].desfechos[1].cor_da_ia, cor_da_ia(1));
        Ok(())
    }

    /// Um adversário que cai quando precisa responder.
    struct Caido;

    impl Adversario for Caido {
        fn responder(&mut self, _posicao: &Posicao, _lances: &[Lance]) -> io::Result<String> {
            Err(io::Error::other("caiu"))
        }
    }

    impl AdversarioDaRegua for Caido {
        fn preparar(&mut self, _nivel: Nivel) -> io::Result<String> {
            Ok("Caído".to_owned())
        }

        fn nova_partida(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    // REGUA R14: se um adversário cai, a medição para, em vez de contar a partida.
    #[test]
    fn a_falha_de_um_adversario_interrompe_a_medicao() {
        let fabrica = |_| Box::new(Desistente) as Box<dyn Jogador>;
        let mut adversarios: [AdversarioEmParalelo; 2] = [Box::new(SoE4), Box::new(Caido)];

        let medicao = medir_do_zero(&fabrica, &mut adversarios, &mut |_| ());

        assert!(medicao.is_err());
    }
}
