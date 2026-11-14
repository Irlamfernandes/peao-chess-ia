//! O que o motor publica durante a partida (padrão Observer), para o painel acompanhar.
//!
//! Quem acompanha só escuta: nada do que ele faz muda o lance escolhido.

use std::fmt;

use crate::regras::cor::Cor;
use crate::regras::tabuleiro::Tabuleiro;

/// Quem fez o lance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Autor {
    /// O outro lado: o jogo, o motor de medição ou uma pessoa.
    Adversario,
    /// A nossa IA.
    Eu,
}

/// O nome de cada autor, na ordem do enum.
const NOMES_DOS_AUTORES: [&str; 2] = ["Adversário", "Eu"];

/// O nome de cada cor, pelo índice da cor.
const NOMES_DAS_CORES: [&str; 2] = ["brancas", "pretas"];

/// Algo que aconteceu na partida.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "um acontecimento por lance, e o painel precisa do tabuleiro inteiro"
)]
pub enum Acontecimento {
    /// O jogo começou uma partida nova.
    NovaPartida,
    /// Um lance foi jogado.
    Lance {
        /// Quem jogou.
        autor: Autor,
        /// O número do lance na partida (o mesmo para as brancas e as pretas).
        numero: u32,
        /// A cor de quem jogou.
        cor: Cor,
        /// O lance contado em português.
        descricao: String,
        /// Como ficou o tabuleiro depois do lance.
        tabuleiro: Tabuleiro,
    },
    /// O que o jogador tem a dizer depois do lance dele (na v1, o saldo de material).
    Comentario(String),
    /// O jogo encerrou a conversa (o UCI não conta o resultado nem o último lance do adversário).
    FimDaPartida,
}

impl Acontecimento {
    /// Quem jogou, se for um lance.
    #[must_use]
    pub const fn autor(&self) -> Option<Autor> {
        match self {
            Self::Lance { autor, .. } => Some(*autor),
            _ => None,
        }
    }

    /// O tabuleiro depois do lance, se for um lance.
    #[must_use]
    pub const fn tabuleiro(&self) -> Option<&Tabuleiro> {
        match self {
            Self::Lance { tabuleiro, .. } => Some(tabuleiro),
            _ => None,
        }
    }
}

impl fmt::Display for Acontecimento {
    fn fmt(&self, formatador: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NovaPartida => write!(formatador, "══════════ Nova partida ══════════"),
            Self::FimDaPartida => write!(formatador, "══════════ Fim da partida ══════════"),
            Self::Comentario(texto) => write!(formatador, "  {texto}"),
            Self::Lance {
                autor,
                numero,
                cor,
                descricao,
                ..
            } => write!(
                formatador,
                "Lance {numero} · {} ({}): {descricao}",
                NOMES_DOS_AUTORES[*autor as usize],
                NOMES_DAS_CORES[cor.indice()]
            ),
        }
    }
}

/// Quem acompanha os acontecimentos da partida.
pub trait Observador {
    /// Recebe um acontecimento. Não devolve erro: um problema aqui nunca para a partida.
    fn notificar(&mut self, acontecimento: &Acontecimento);
}

/// Null Object: ninguém acompanhando.
#[derive(Debug, Clone, Copy, Default)]
pub struct Ninguem;

impl Observador for Ninguem {
    fn notificar(&mut self, _acontecimento: &Acontecimento) {}
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_nova_partida_aparece_como_um_titulo() {
        assert_eq!(
            Acontecimento::NovaPartida.to_string(),
            "══════════ Nova partida ══════════"
        );
    }

    #[test]
    fn o_lance_aparece_com_numero_autor_cor_e_descricao() {
        let do_adversario = Acontecimento::Lance {
            autor: Autor::Adversario,
            numero: 1,
            cor: Cor::Brancas,
            descricao: "Peão de e2 para e4".to_owned(),
            tabuleiro: Tabuleiro::inicial(),
        };
        let meu = Acontecimento::Lance {
            autor: Autor::Eu,
            numero: 1,
            cor: Cor::Pretas,
            descricao: "Cavalo de g8 para f6".to_owned(),
            tabuleiro: Tabuleiro::inicial(),
        };

        assert_eq!(
            do_adversario.to_string(),
            "Lance 1 · Adversário (brancas): Peão de e2 para e4"
        );
        assert_eq!(
            meu.to_string(),
            "Lance 1 · Eu (pretas): Cavalo de g8 para f6"
        );
    }

    #[test]
    fn o_fim_da_partida_aparece_como_um_titulo() {
        assert_eq!(
            Acontecimento::FimDaPartida.to_string(),
            "══════════ Fim da partida ══════════"
        );
    }

    #[test]
    fn o_comentario_aparece_recuado_abaixo_do_lance() {
        let comentario = Acontecimento::Comentario("Material: eu 39 × 39 adversário".to_owned());

        assert_eq!(comentario.to_string(), "  Material: eu 39 × 39 adversário");
        assert_eq!(comentario.autor(), None);
    }

    #[test]
    fn so_o_lance_tem_autor_e_tabuleiro() {
        let lance = um_lance(Autor::Eu);

        assert_eq!(lance.autor(), Some(Autor::Eu));
        assert_eq!(lance.tabuleiro(), Some(&Tabuleiro::inicial()));
        assert_eq!(Acontecimento::NovaPartida.autor(), None);
        assert_eq!(Acontecimento::FimDaPartida.tabuleiro(), None);
    }

    fn um_lance(autor: Autor) -> Acontecimento {
        Acontecimento::Lance {
            autor,
            numero: 1,
            cor: Cor::Brancas,
            descricao: "Peão de e2 para e4".to_owned(),
            tabuleiro: Tabuleiro::inicial(),
        }
    }

    #[test]
    fn ninguem_acompanhando_nao_faz_nada() {
        let mut ninguem = Ninguem;

        ninguem.notificar(&Acontecimento::NovaPartida);
    }
}
