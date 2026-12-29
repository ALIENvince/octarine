//! octarine — a lightweight bitboard chess engine.
pub mod attacks;
pub mod engine;
pub mod eval;
pub mod game;
pub mod movegen;
pub mod moves;
mod perft;
pub use perft::perft;
pub mod position;
pub mod psqt;
pub mod search;
pub mod tt;
pub mod types;
pub mod uci;
pub mod zobrist;
