//! A régua: mede a IA contra o Stockfish, nível por nível (`docs/REGUA.md`, decisão 0014).
//!
//! A régua não ensina nada à IA: só joga contra ela e conta os resultados.

pub mod andamento;
pub mod arbitro;
pub mod comando;
pub mod conferencia;
pub mod duelo;
pub mod erros;
pub mod historico;
pub mod medicao;
pub mod motor_externo;
pub mod nivel;
pub mod pgn;
pub mod placar;
