//! octarine — a lightweight bitboard chess engine.
pub mod attacks;
pub mod movegen;
pub mod moves;
pub mod position;
pub mod types;
/// Counts leaf nodes of the legal move tree from `fen` down to `depth` plies.
///
/// This is the only entry point `tests/perft.rs` relies on; how it is built
/// (board layout, make/unmake, ...) is up to the engine.
#[must_use]
pub fn perft(fen: &str, depth: u32) -> u64 {
    let _ = (fen, depth);
    todo!("implement perft")
}
