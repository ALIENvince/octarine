use std::time::{Duration, Instant};

use crate::eval::{Score, evaluate, piece_value};
use crate::game::Game;
use crate::movegen::generate_moves;
use crate::moves::{Move, MoveKind};
use crate::position::Position;
use crate::zobrist::zobrist_hash;

const INFINITY: Score = Score::MAX;
const MATE: Score = 100_000;
const DRAW: Score = 0;
const VICTIM_FACTOR: Score = 10;

pub struct Limits {
    pub soft: Duration,
    pub hard: Duration,
}

#[must_use]
pub fn alpha_beta_negamax(
    pos: &Position,
    history: &mut Vec<u64>,
    depth: u8,
    ply: u8,
    mut alpha: Score,
    beta: Score,
    hard_limit: Option<Instant>,
) -> Option<Score> {
    if let Some(hard_limit) = hard_limit
        && Instant::now() >= hard_limit
    {
        return None;
    }

    if let Some((last, old_history)) = history.split_last()
        && old_history.contains(last)
    {
        return Some(DRAW);
    }

    if depth == 0 {
        return quiescence(pos, alpha, beta, hard_limit);
    }

    let mut best = -INFINITY;
    let mut moves = generate_moves(pos);
    moves.sort_by_key(|&mv| -move_score(pos, mv));
    for mv in moves {
        let next_pos = pos.make_move(mv);
        if next_pos.is_legal() {
            history.push(zobrist_hash(&next_pos));
            let score = alpha_beta_negamax(
                &next_pos,
                history,
                depth - 1,
                ply + 1,
                -beta,
                -alpha,
                hard_limit,
            );

            history.pop();
            best = best.max(-score?);
            alpha = alpha.max(best);
            if alpha >= beta {
                break;
            }
        }
    }
    if best == -INFINITY {
        if pos.is_in_check(pos.side_to_move()) {
            return Some(-MATE + Score::from(ply));
        }
        return Some(DRAW);
    }
    Some(best)
}

fn quiescence(
    pos: &Position,
    mut alpha: Score,
    beta: Score,
    hard_limit: Option<Instant>,
) -> Option<Score> {
    if let Some(hard_limit) = hard_limit
        && Instant::now() >= hard_limit
    {
        return None;
    }

    let mut best = evaluate(pos);
    if best >= beta {
        return Some(best);
    }

    alpha = alpha.max(best);
    let mut moves = generate_moves(pos);
    moves.sort_by_key(|&mv| -move_score(pos, mv));

    for mv in moves {
        if pos.piece_at(mv.to).is_none() {
            continue;
        }
        let next_pos = pos.make_move(mv);
        if next_pos.is_legal() {
            best = best.max(-quiescence(&next_pos, -beta, -alpha, hard_limit)?);
            alpha = alpha.max(best);
            if alpha >= beta {
                break;
            }
        }
    }
    Some(best)
}

#[must_use]
pub fn iterative_deepening(game: &Game, max_depth: u8, limits: &Limits) -> Option<Move> {
    let start = Instant::now();
    let hard_limit = Some(start + limits.hard);
    let mut best = best_move(game, 1, None);
    for depth in 2..=max_depth {
        if start.elapsed() <= limits.soft
            && let Some(res) = best_move(game, depth, hard_limit)
        {
            best = Some(res);
        }
    }
    best
}

#[must_use]
pub fn best_move(game: &Game, depth: u8, hard_limit: Option<Instant>) -> Option<Move> {
    let pos = game.position();
    let mut history = game.history().to_vec();
    let mut moves = generate_moves(pos);
    moves.sort_by_key(|&mv| -move_score(pos, mv));
    let mut best_score = -INFINITY;
    let mut best_move = None;
    for mv in moves {
        let next_pos = pos.make_move(mv);
        if !next_pos.is_legal() {
            continue;
        }
        history.push(zobrist_hash(&next_pos));
        let score = alpha_beta_negamax(
            &next_pos,
            &mut history,
            depth - 1,
            1,
            -INFINITY,
            -best_score,
            hard_limit,
        );

        history.pop();
        let score = -score?;
        if score > best_score {
            best_score = score;
            best_move = Some(mv);
        }
    }
    best_move
}

fn move_score(pos: &Position, mv: Move) -> Score {
    let capture_value = match pos.piece_at(mv.to) {
        Some((_, victim)) => {
            let (_, attacker) = pos
                .piece_at(mv.from)
                .expect("a move always starts from an occupied square");
            piece_value(victim) * VICTIM_FACTOR - piece_value(attacker)
        }
        _ => 0,
    };
    let promotion_value = match mv.kind {
        MoveKind::Promotion(p) => piece_value(p),
        _ => 0,
    };
    capture_value + promotion_value
}
