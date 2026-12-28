//! octarine — a lightweight bitboard chess engine.

use crate::movegen::generate_moves;
use crate::position::Position;
pub mod attacks;
pub mod eval;
pub mod game;
pub mod movegen;
pub mod moves;
pub mod position;
pub mod psqt;
pub mod search;
pub mod tt;
pub mod types;
pub mod uci;
pub mod zobrist;
/// Counts leaf nodes of the legal move tree from `fen` down to `depth` plies.
///
/// This is the only entry point `tests/perft.rs` relies on; how it is built
/// (board layout, make/unmake, ...) is up to the engine.
///
/// # Panics
///
/// Panics if `fen` is invalid.
#[must_use]
pub fn perft(fen: &str, depth: u32) -> u64 {
    let position = Position::from_fen(fen).expect("Fen position is invalid");
    count_nodes(&position, depth)
}

fn count_nodes(pos: &Position, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    let mut count = 0;
    for mv in generate_moves(pos) {
        let next_pos = pos.make_move(mv);
        if next_pos.is_legal() {
            count += count_nodes(&next_pos, depth - 1);
        }
    }

    count
}
