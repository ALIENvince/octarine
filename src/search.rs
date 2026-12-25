use crate::eval::{Score, evaluate};
use crate::movegen::generate_moves;
use crate::moves::Move;
use crate::position::Position;

const INFINITY: Score = Score::MAX;
const MATE: Score = 100_000;
const DRAW: Score = 0;

#[must_use]
pub fn alpha_beta_negamax(
    pos: &Position,
    depth: u8,
    ply: u8,
    mut alpha: Score,
    beta: Score,
) -> Score {
    if depth == 0 {
        return evaluate(pos);
    }
    let mut best = -INFINITY;
    for mv in generate_moves(pos) {
        let next_pos = pos.make_move(mv);
        if next_pos.is_legal() {
            best = best.max(-alpha_beta_negamax(
                &next_pos,
                depth - 1,
                ply + 1,
                -beta,
                -alpha,
            ));
            alpha = alpha.max(best);
            if alpha >= beta {
                break;
            }
        }
    }
    if best == -INFINITY {
        if pos.is_in_check(pos.side_to_move()) {
            return -MATE + Score::from(ply);
        }
        return DRAW;
    }
    best
}

#[must_use]
pub fn best_move(pos: &Position, depth: u8) -> Option<Move> {
    generate_moves(pos)
        .into_iter()
        .filter(|&mv| pos.make_move(mv).is_legal())
        .max_by_key(|&mv| {
            -alpha_beta_negamax(&pos.make_move(mv), depth - 1, 1, -INFINITY, INFINITY)
        })
}
