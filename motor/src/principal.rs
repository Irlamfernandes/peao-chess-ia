//! As escolhas do ponto de entrada, testadas aqui para o `main.rs` só ligar as peças.
//!
//! O mesmo programa tem dois modos: `peao` conversa com o jogo (UCI) e
//! `peao painel` abre a tela que conta a partida.

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::PathBuf;

use crate::acontecimento::{Ninguem, Observador};
use crate::painel::EscritorDoPainel;

/// O que o programa faz, conforme o argumento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modo {
    /// Conversar com o jogo pelo protocolo UCI (é assim que o jogo chama a IA).
    Uci,
    /// Mostrar o painel com o que a IA conta.
    Painel,
}

/// A variável de ambiente que muda onde fica o arquivo do painel.
pub const VARIAVEL_DO_PAINEL: &str = "PEAO_PAINEL";

/// O nome do arquivo do painel, na pasta temporária, quando a variável não diz outro.
pub const ARQUIVO_DO_PAINEL: &str = "peao-painel.txt";

/// O que o painel mostra ao abrir.
pub const CABECALHO_DO_PAINEL: &str = "Painel do Peão: esperando a partida...";

/// O modo pelo primeiro argumento: `painel` abre o painel; qualquer outra coisa é UCI.
#[must_use]
pub fn modo(argumentos: &[String]) -> Modo {
    let painel = argumentos
        .first()
        .is_some_and(|argumento| argumento == "painel");
    [Modo::Uci, Modo::Painel][usize::from(painel)]
}

/// Onde fica o arquivo que liga o motor ao painel.
#[must_use]
pub fn caminho_do_painel(variavel: Option<OsString>) -> PathBuf {
    variavel.map_or_else(
        || std::env::temp_dir().join(ARQUIVO_DO_PAINEL),
        PathBuf::from,
    )
}

/// Quem acompanha a partida: o escritor do painel ou, se o arquivo não abriu, ninguém.
pub fn observador_do_painel<W: Write + 'static>(destino: io::Result<W>) -> Box<dyn Observador> {
    destino.map_or_else(
        |_| Box::new(Ninguem) as Box<dyn Observador>,
        |destino| Box::new(EscritorDoPainel::novo(destino)),
    )
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::acontecimento::Acontecimento;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn sem_argumento_conversa_com_o_jogo() {
        assert_eq!(modo(&[]), Modo::Uci);
        assert_eq!(modo(&["outro".to_owned()]), Modo::Uci);
    }

    #[test]
    fn com_o_argumento_painel_abre_o_painel() {
        assert_eq!(modo(&["painel".to_owned()]), Modo::Painel);
    }

    #[test]
    fn o_arquivo_do_painel_fica_na_pasta_temporaria() {
        assert_eq!(
            caminho_do_painel(None),
            std::env::temp_dir().join(ARQUIVO_DO_PAINEL)
        );
    }

    #[test]
    fn a_variavel_de_ambiente_muda_o_arquivo_do_painel() {
        assert_eq!(
            caminho_do_painel(Some("/outro/lugar.txt".into())),
            PathBuf::from("/outro/lugar.txt")
        );
    }

    /// Um destino em memória que continua acessível depois de entregue ao observador.
    #[derive(Clone, Default)]
    struct Compartilhado(Rc<RefCell<Vec<u8>>>);

    impl Write for Compartilhado {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.borrow_mut().write(bytes)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn com_o_arquivo_aberto_o_painel_recebe_os_acontecimentos() {
        let destino = Compartilhado::default();
        let mut observador = observador_do_painel(Ok(destino.clone()));

        observador.notificar(&Acontecimento::NovaPartida);

        assert!(!destino.0.borrow().is_empty());
    }

    #[test]
    fn sem_o_arquivo_a_ia_joga_sem_painel() {
        let destino: io::Result<Vec<u8>> = Err(io::Error::other("sem permissão"));
        let mut observador = observador_do_painel(destino);

        observador.notificar(&Acontecimento::NovaPartida);
    }
}
