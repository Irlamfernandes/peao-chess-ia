//! Motor da IA de xadrez Peão.
//!
//! Organização (portas e adaptadores):
//! - `regras`: o domínio puro do xadrez (tabuleiro, peças, lances legais).
//! - `conhecimento`: o que a IA aprendeu dos livros, uma versão por vez (`docs/ENSINAMENTOS.md`).
//! - `jogador`: quem escolhe o lance; cada versão da IA é um jogador.
//! - `narracao`: o lance contado em português, para o painel.
//! - `acontecimento`: o que o motor publica e quem acompanha (Observer).
//! - `desenho`: o tabuleiro desenhado em texto, para o painel.
//! - `painel`: a tela à parte onde a IA conta a partida.
//! - `uci`: a conversa com o jogo (adaptador do protocolo UCI).
//! - `principal`: as escolhas do ponto de entrada (modo UCI ou painel).
//! - `regua`: mede a IA contra o Stockfish, nível por nível.
//! - `aprendizado`: o autojogo e o ajuste dos pesos da nota (v16).
//! - `versoes`: as versões da IA que podem ser medidas (v0, v1...).

pub mod acontecimento;
pub mod aprendizado;
pub mod conhecimento;
pub mod desenho;
pub mod jogador;
pub mod narracao;
pub mod painel;
pub mod principal;
pub mod regras;
pub mod regua;
pub mod uci;
pub mod versoes;
