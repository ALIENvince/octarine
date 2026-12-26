use crate::eval::{Score, evaluate, piece_value};
use crate::movegen::generate_moves;
use crate::moves::Move;
use crate::position::Position;

const INFINITY: Score = Score::MAX;
const MATE: Score = 100_000;
const DRAW: Score = 0;
const VICTIM_FACTOR: Score = 10;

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
    let mut moves = generate_moves(pos);
    moves.sort_by_key(|&mv| -move_score(pos, mv));
    for mv in moves {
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
    let mut moves = generate_moves(pos);
    moves.sort_by_key(|&mv| -move_score(pos, mv));
    let mut best_score = -INFINITY;
    let mut best_move = None;
    for mv in moves {
        let next_move = pos.make_move(mv);
        if !next_move.is_legal() {
            continue;
        }
        let score = -alpha_beta_negamax(&next_move, depth - 1, 1, -INFINITY, -best_score);
        if score > best_score {
            best_score = score;
            best_move = Some(mv);
        }
    }
    best_move
}

fn move_score(pos: &Position, mv: Move) -> Score {
    let Some((_, victim)) = pos.piece_at(mv.to) else {
        return 0;
    };
    let (_, attacker) = pos
        .piece_at(mv.from)
        .expect("a move always starts from an occupied square");
    piece_value(victim) * VICTIM_FACTOR - piece_value(attacker)
}
