//! Núcleo da engine de xadrez Engine_Xadrez.
//!
//! Fase 1: tabuleiro, lances legais, hash de Zobrist e perft.

pub mod attacks;
pub mod board;
pub mod eval;
pub mod game;
pub mod movegen;
pub mod perft;
pub mod play;
pub mod san;
pub mod search;
pub mod selfplay;
pub mod tt;
pub mod types;
pub mod uci;
pub mod zobrist;

pub use board::{Board, START_FEN};
pub use game::{DrawReason, Game};
pub use perft::{perft, perft_divide};
pub use types::{Color, Move, MoveList, Piece, PieceType};
