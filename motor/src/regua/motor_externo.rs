//! O adversário de verdade: um motor externo (o Stockfish), conversando por UCI (REGUA R3).
//!
//! O mesmo protocolo que o `PyChess` usa com o Peão, agora com o Peão do lado do jogo:
//! a régua configura o nível, avisa cada partida nova e pede os lances.

use std::io::{self, BufRead, Write};

use crate::regras::lance::Lance;
use crate::regras::posicao::Posicao;
use crate::regua::arbitro::Adversario;
use crate::regua::conferencia::{Juiz, PROFUNDIDADE_DO_JUIZ, nota_da_resposta};
use crate::regua::erros::Analista;
use crate::regua::medicao::AdversarioDaRegua;
use crate::regua::nivel::Nivel;

/// O nome registrado quando o motor não diz o próprio nome.
const NOME_DESCONHECIDO: &str = "motor desconhecido";

/// Um motor UCI do outro lado da conversa: lê as respostas de `entrada` e escreve em `saida`.
#[derive(Debug)]
pub struct MotorExterno<R: BufRead, W: Write> {
    entrada: R,
    saida: W,
    pedido_de_lance: String,
}

impl<R: BufRead, W: Write> MotorExterno<R, W> {
    /// Conversa com o motor pelas duas pontas dadas (no programa, os canais do processo).
    pub const fn novo(entrada: R, saida: W) -> Self {
        Self {
            entrada,
            saida,
            pedido_de_lance: String::new(),
        }
    }

    fn esperar_ficar_pronto(&mut self) -> io::Result<()> {
        self.enviar(&["isready".to_owned()])?;
        self.ler_ate("readyok").map(|_| ())
    }

    fn enviar(&mut self, linhas: &[String]) -> io::Result<()> {
        linhas
            .iter()
            .try_for_each(|linha| writeln!(self.saida, "{linha}"))
            .and_then(|()| self.saida.flush())
    }

    /// Lê as linhas até a que começa com o prefixo (inclusive), sem ler nenhuma além dela.
    fn ler_ate(&mut self, prefixo: &str) -> io::Result<Vec<String>> {
        let mut lidas = Vec::new();
        let ultima = std::iter::from_fn(|| Some(self.ler_linha()))
            .inspect(|linha| lidas.extend(linha.as_ref().ok().cloned()))
            .find(|linha| {
                linha
                    .as_ref()
                    .map_or(true, |linha| linha.starts_with(prefixo))
            });
        ultima.transpose().map(|_| lidas)
    }

    /// Uma linha da conversa; o fim da entrada é um erro (o motor fechou).
    fn ler_linha(&mut self) -> io::Result<String> {
        let mut linha = String::new();
        let lidos = self.entrada.read_line(&mut linha)?;
        (lidos > 0)
            .then(|| linha.trim_end().to_owned())
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::UnexpectedEof, "o motor fechou a conversa")
            })
    }

    /// Apresenta-se ao motor (`uci`) e espera ficar pronto, com a força total: assim ele é juiz
    /// (REGUA R18).
    ///
    /// # Errors
    /// Quando o motor fecha a conversa.
    pub fn preparar_como_juiz(&mut self) -> io::Result<()> {
        self.enviar(&["uci".to_owned()])?;
        self.ler_ate("uciok")?;
        self.esperar_ficar_pronto()
    }

    /// Devolve a ponta de escrita, para conferir o que foi mandado.
    pub fn saida(self) -> W {
        self.saida
    }
}

impl<R: BufRead, W: Write> AdversarioDaRegua for MotorExterno<R, W> {
    /// Apresenta-se ao motor (`uci`), deixa-o com a força do nível e devolve o nome dele (`id name`).
    fn preparar(&mut self, nivel: Nivel) -> io::Result<String> {
        self.enviar(&["uci".to_owned()])?;
        let apresentacao = self.ler_ate("uciok")?;
        let nome = apresentacao
            .iter()
            .find_map(|linha| linha.strip_prefix("id name "))
            .map_or_else(|| NOME_DESCONHECIDO.to_owned(), ToOwned::to_owned);
        self.enviar(&nivel.configuracao())?;
        self.pedido_de_lance = nivel.pedido_de_lance();
        self.esperar_ficar_pronto()?;
        Ok(nome)
    }

    /// Avisa que vai começar uma partida nova (`ucinewgame`) e espera o motor ficar pronto.
    fn nova_partida(&mut self) -> io::Result<()> {
        self.enviar(&["ucinewgame".to_owned()])?;
        self.esperar_ficar_pronto()
    }
}

impl<R: BufRead, W: Write> Adversario for MotorExterno<R, W> {
    fn responder(&mut self, _posicao: &Posicao, lances: &[Lance]) -> io::Result<String> {
        let pedido = [posicao_uci(lances), self.pedido_de_lance.clone()];
        self.enviar(&pedido)?;
        let resposta = self.ler_ate("bestmove")?;
        Ok(resposta
            .last()
            .and_then(|linha| linha.split_whitespace().nth(1))
            .unwrap_or_default()
            .to_owned())
    }
}

impl<R: BufRead, W: Write> Juiz for MotorExterno<R, W> {
    /// A nota na profundidade do juiz, para quem tem a vez (REGUA R18).
    fn nota(&mut self, lances: &[Lance]) -> io::Result<i32> {
        let pedido = [
            posicao_uci(lances),
            format!("go depth {PROFUNDIDADE_DO_JUIZ}"),
        ];
        self.enviar(&pedido)?;
        self.ler_ate("bestmove")
            .map(|resposta| nota_da_resposta(&resposta))
    }
}

impl<R: BufRead, W: Write> Analista for MotorExterno<R, W> {
    /// O melhor lance na profundidade do juiz; `bestmove (none)` é nenhum (REGUA R19).
    fn melhor_lance(&mut self, lances: &[Lance]) -> io::Result<Option<Lance>> {
        let pedido = [
            posicao_uci(lances),
            format!("go depth {PROFUNDIDADE_DO_JUIZ}"),
        ];
        self.enviar(&pedido)?;
        let resposta = self.ler_ate("bestmove")?;
        Ok(resposta
            .last()
            .and_then(|linha| linha.split_whitespace().nth(1))
            .and_then(|texto| Lance::de_texto(texto).ok()))
    }
}

/// `position startpos`, com os lances da partida se houver algum.
fn posicao_uci(lances: &[Lance]) -> String {
    let textos: Vec<String> = lances.iter().map(ToString::to_string).collect();
    let formas = [
        "position startpos".to_owned(),
        format!("position startpos moves {}", textos.join(" ")),
    ];
    formas[usize::from(!lances.is_empty())].clone()
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Cursor;

    type Erro = Box<dyn std::error::Error>;

    fn nivel(numero: u8) -> Result<Nivel, Erro> {
        Ok(Nivel::novo(numero).ok().ok_or("nível fora da escada")?)
    }

    fn motor(respostas: &str) -> MotorExterno<Cursor<Vec<u8>>, Vec<u8>> {
        MotorExterno::novo(Cursor::new(respostas.as_bytes().to_vec()), Vec::new())
    }

    fn enviado(motor: MotorExterno<Cursor<Vec<u8>>, Vec<u8>>) -> Result<String, Erro> {
        Ok(String::from_utf8(motor.saida())?)
    }

    const APRESENTACAO: &str =
        "id name Stockfish 16\nid author os autores\noption name Hash\nuciok\nreadyok\n";

    // REGUA R3: os comandos do nível 2 chegam ao motor, e ele confirma que está pronto.
    #[test]
    fn prepara_o_motor_com_a_forca_do_nivel() -> Result<(), Erro> {
        let mut motor = motor(APRESENTACAO);

        let nome = motor.preparar(nivel(2)?)?;

        assert_eq!(nome, "Stockfish 16");
        assert_eq!(
            enviado(motor)?,
            "uci\n\
             setoption name Skill Level value 2\n\
             setoption name UCI_LimitStrength value true\n\
             setoption name UCI_Elo value 1507\n\
             isready\n"
        );
        Ok(())
    }

    #[test]
    fn um_motor_sem_nome_fica_como_desconhecido() -> Result<(), Erro> {
        let mut motor = motor("uciok\nreadyok\n");

        assert_eq!(motor.preparar(nivel(1)?)?, "motor desconhecido");
        Ok(())
    }

    #[test]
    fn avisa_a_partida_nova_e_espera_o_motor_ficar_pronto() -> Result<(), Erro> {
        let mut motor = motor("readyok\n");

        motor.nova_partida()?;

        assert_eq!(enviado(motor)?, "ucinewgame\nisready\n");
        Ok(())
    }

    // REGUA R3: o lance é pedido do jeito do nível, com os lances da partida.
    #[test]
    fn pede_o_lance_com_os_lances_da_partida_e_le_o_bestmove() -> Result<(), Erro> {
        let mut motor = motor(&format!(
            "{APRESENTACAO}info depth 1 score cp 20\nbestmove e7e5 ponder g1f3\n"
        ));
        motor.preparar(nivel(3)?)?;
        let lances = [Lance::de_texto("e2e4")?];

        let resposta = motor.responder(&Posicao::inicial(), &lances)?;

        assert_eq!(resposta, "e7e5");
        assert!(enviado(motor)?.ends_with("isready\nposition startpos moves e2e4\ngo depth 3\n"));
        Ok(())
    }

    // REGUA R18: como juiz, o motor joga com força total e dá a nota na profundidade 10.
    #[test]
    fn pede_a_nota_na_profundidade_dez() -> Result<(), Erro> {
        let mut motor = motor(&format!(
            "{APRESENTACAO}info depth 10 score cp -45 pv e7e5\nbestmove e7e5\n"
        ));
        motor.preparar_como_juiz()?;

        let nota = motor.nota(&[Lance::de_texto("e2e4")?])?;

        assert_eq!(nota, -45);
        assert_eq!(
            enviado(motor)?,
            "uci\nisready\nposition startpos moves e2e4\ngo depth 10\n"
        );
        Ok(())
    }

    // REGUA R19: como analista, o motor aponta o melhor lance na profundidade 10; sem lance,
    // nenhum.
    #[test]
    fn aponta_o_melhor_lance_na_profundidade_dez() -> Result<(), Erro> {
        let mut motor = motor(&format!(
            "{APRESENTACAO}info depth 10 score cp 30 pv g1f3\nbestmove g1f3 ponder d7d5\n\
             info depth 0 score mate 0\nbestmove (none)\n"
        ));
        motor.preparar_como_juiz()?;

        let melhor = motor.melhor_lance(&[])?;
        let sem_lance = motor.melhor_lance(&[Lance::de_texto("e2e4")?])?;

        assert_eq!(melhor, Some(Lance::de_texto("g1f3")?));
        assert_eq!(sem_lance, None);
        assert!(enviado(motor)?.ends_with("position startpos moves e2e4\ngo depth 10\n"));
        Ok(())
    }

    #[test]
    fn no_comeco_da_partida_manda_so_a_posicao_inicial() -> Result<(), Erro> {
        let mut motor = motor(&format!("{APRESENTACAO}bestmove e2e4\n"));
        motor.preparar(nivel(5)?)?;

        motor.responder(&Posicao::inicial(), &[])?;

        assert!(enviado(motor)?.ends_with("position startpos\ngo movetime 100\n"));
        Ok(())
    }

    #[test]
    fn o_motor_que_fecha_no_meio_da_conversa_e_um_erro() -> Result<(), Erro> {
        let mut sem_uciok = motor("id name Stockfish 16\n");
        let mut sem_bestmove = motor("info depth 1\n");

        assert!(sem_uciok.preparar(nivel(1)?).is_err());
        assert!(sem_bestmove.responder(&Posicao::inicial(), &[]).is_err());
        Ok(())
    }
}
