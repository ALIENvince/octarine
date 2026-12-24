use crate::eval::{Score, evaluate};
use crate::movegen::generate_moves;
use crate::position::Position;

const INFINITY: Score = 1_000_000;

#[must_use]
pub fn negamax(pos: &Position, depth: u8) -> Score {
    if depth == 0 {
        return evaluate(pos);
    }
    let mut best = -INFINITY;
    for mv in generate_moves(pos) {
        let next_pos = pos.make_move(mv);
        if next_pos.is_legal() {
            best = best.max(-negamax(&next_pos, depth - 1));
        }
    }
    best
}
