//! O painel: a tela, numa janela à parte, onde a IA conta o que acontece na partida.
//!
//! O motor escreve os acontecimentos num arquivo ([`EscritorDoPainel`]) e o
//! painel, outro processo, acompanha o arquivo e mostra cada linha nova ([`acompanhar`]).

use std::io::{self, Read, Write};

use crate::acontecimento::{Acontecimento, Observador};

/// Observador que escreve cada acontecimento numa linha.
#[derive(Debug)]
pub struct EscritorDoPainel<W: Write> {
    destino: W,
}

impl<W: Write> EscritorDoPainel<W> {
    /// Escreve os acontecimentos no destino (no programa, o arquivo do painel).
    pub const fn novo(destino: W) -> Self {
        Self { destino }
    }

    /// Devolve o destino, para conferir o que foi escrito.
    pub fn destino(self) -> W {
        self.destino
    }
}

impl<W: Write> Observador for EscritorDoPainel<W> {
    fn notificar(&mut self, acontecimento: &Acontecimento) {
        // O painel só acompanha: se a escrita falhar, a partida segue sem ele.
        let _ = writeln!(self.destino, "{acontecimento}").and_then(|()| self.destino.flush());
    }
}

/// Copia para a saída tudo o que chegar na origem, enquanto `continuar` disser que sim.
///
/// `continuar` é chamado antes de cada leitura: no programa ele espera um pouco e
/// devolve sempre `true`; nos testes, conta as voltas.
///
/// Recebe `dyn` (e não genéricos) para existir uma única versão compilada: a que os testes cobrem.
///
/// # Errors
/// O erro de leitura ou de escrita, se houver.
pub fn acompanhar(
    origem: &mut dyn Read,
    saida: &mut dyn Write,
    continuar: &mut dyn FnMut() -> bool,
) -> io::Result<()> {
    std::iter::from_fn(|| continuar().then_some(()))
        .try_for_each(|()| io::copy(origem, saida).and_then(|_| saida.flush()))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::acontecimento::Autor;
    use crate::regras::cor::Cor;

    type Resultado = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn escreve_uma_linha_por_acontecimento() -> Resultado {
        let mut escritor = EscritorDoPainel::novo(Vec::new());

        escritor.notificar(&Acontecimento::NovaPartida);
        escritor.notificar(&Acontecimento::Lance {
            autor: Autor::Eu,
            numero: 1,
            cor: Cor::Brancas,
            descricao: "Peão de e2 para e4".to_owned(),
        });

        let escrito = String::from_utf8(escritor.destino())?;

        assert_eq!(
            escrito,
            "══════════ Nova partida ══════════\nLance 1 · Eu (brancas): Peão de e2 para e4\n"
        );
        Ok(())
    }

    /// Um destino que aceita os bytes, mas sempre falha ao descarregá-los (como um disco cheio).
    struct DestinoQuebrado;

    impl Write for DestinoQuebrado {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::other("disco cheio"))
        }
    }

    #[test]
    fn um_erro_ao_escrever_nao_para_a_partida() {
        let mut escritor = EscritorDoPainel::novo(DestinoQuebrado);

        escritor.notificar(&Acontecimento::NovaPartida);
    }

    /// Uma origem que entrega um pedaço de texto por leitura, como um arquivo que cresce:
    /// o pedaço vazio é o fim do arquivo, até o motor escrever mais.
    struct ArquivoQueCresce {
        pedacos: Vec<&'static str>,
    }

    impl Read for ArquivoQueCresce {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            let pedaco = self.pedacos.pop().unwrap_or_default().as_bytes();
            buffer[..pedaco.len()].copy_from_slice(pedaco);
            Ok(pedaco.len())
        }
    }

    #[test]
    fn mostra_o_que_chega_enquanto_continuar() -> Resultado {
        let mut origem = ArquivoQueCresce {
            pedacos: vec!["terceira\n", "", "segunda\n", "", "primeira\n"],
        };
        let mut saida = Vec::new();
        let mut voltas = 0;
        let mut mais_uma_volta = || {
            voltas += 1;
            voltas <= 2
        };

        acompanhar(&mut origem, &mut saida, &mut mais_uma_volta)?;

        assert_eq!(String::from_utf8(saida)?, "primeira\nsegunda\n");
        Ok(())
    }

    #[test]
    fn o_erro_de_escrita_na_tela_interrompe_o_acompanhamento() {
        let mut origem = ArquivoQueCresce {
            pedacos: vec!["linha\n"],
        };

        let resultado = acompanhar(&mut origem, &mut DestinoQuebrado, &mut || true);

        assert!(resultado.is_err());
    }
}
