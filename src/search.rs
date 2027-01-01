use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::eval::{Score, evaluate, piece_value};
use crate::game::Game;
use crate::movegen::generate_moves;
use crate::moves::{Move, MoveKind};
use crate::position::Position;
use crate::tt::{Bound, Entry, TranspositionTable};
use crate::types::Color;
use crate::zobrist::zobrist_hash;

const DRAW: Score = 0;
const INFINITY: Score = Score::MAX;
const HISTORY_DIV: Score = 32;
const HISTORY_MAX: Score = 1024;
pub(crate) const MATE: Score = 100_000;
pub(crate) const MATE_THRESHOLD: Score = MATE - 255;
const MAX_PLY: usize = 256;
const VICTIM_FACTOR: Score = 10;

pub type QuietHistory = Vec<[[Score; 64]; 64]>;

pub struct Limits {
    pub soft: Duration,
    pub hard: Duration,
}

pub struct DepthReport {
    pub depth: u8,
    pub score: Score,
    pub elapsed: Duration,
}

pub struct Searcher<'engine> {
    history: Vec<u64>,
    hard_limit: Option<Instant>,
    table: &'engine mut TranspositionTable,
    killers: [[Option<Move>; 2]; MAX_PLY],
    quiet_history: &'engine mut QuietHistory,
    stop_flag: Option<&'engine AtomicBool>,
}
impl<'engine> Searcher<'engine> {
    #[must_use]
    pub fn new(
        history: Vec<u64>,
        hard_limit: Option<Instant>,
        table: &'engine mut TranspositionTable,
        quiet_history: &'engine mut QuietHistory,
    ) -> Searcher<'engine> {
        Searcher {
            history,
            hard_limit,
            table,
            killers: [[None; 2]; MAX_PLY],
            quiet_history,
            stop_flag: None,
        }
    }

    #[must_use]
    pub fn history(&self) -> &[u64] {
        &self.history
    }

    fn is_time_up(&self) -> bool {
        self.hard_limit.is_some_and(|limit| limit <= Instant::now())
            || self
                .stop_flag
                .is_some_and(|flag| flag.load(Ordering::Relaxed))
    }

    fn is_repetition(&self) -> bool {
        self.history
            .split_last()
            .is_some_and(|(last, old_history)| old_history.contains(last))
    }

    fn sort_moves(&self, moves: &mut [Move], tt_move: Option<Move>, pos: &Position, ply: u8) {
        moves.sort_by_cached_key(|&mv| {
            (
                Some(mv) != tt_move,
                -move_score(pos, mv),
                !self.killers[usize::from(ply)].contains(&Some(mv)),
                -self.quiet_history[pos.side_to_move() as usize][mv.from.index()][mv.to.index()],
            )
        });
    }

    fn store_killer(&mut self, ply: u8, mv: Move) {
        let row = &mut self.killers[usize::from(ply)];
        if row[0] != Some(mv) {
            row[1] = row[0];
            row[0] = Some(mv);
        }
    }

    fn store_quiet_history(&mut self, side: Color, mv: Move, bonus: Score) {
        let bonus = bonus.clamp(-HISTORY_MAX, HISTORY_MAX);
        let entry = &mut self.quiet_history[side as usize][mv.from.index()][mv.to.index()];
        *entry += bonus - *entry * bonus.abs() / HISTORY_MAX;
    }

    fn reward_quiet(&mut self, pos: &Position, depth: u8, ply: u8, mv: Move, failed: &[Move]) {
        if !is_quiet(pos, mv) {
            return;
        }
        let bonus = Score::from(depth).pow(2);
        self.store_killer(ply, mv);
        self.store_quiet_history(pos.side_to_move(), mv, bonus);
        for &failed_move in failed {
            self.store_quiet_history(pos.side_to_move(), failed_move, -bonus);
        }
    }

    fn store_entry(&mut self, depth: u8, score: Score, ply: u8, bound: Bound, best_move: Move) {
        if let Some(&hash) = self.history.last() {
            self.table.store(Entry {
                hash,
                depth,
                score: score_to_tt(score, ply),
                bound,
                best_move,
            });
        }
    }

    fn quiescence(&self, pos: &Position, ply: u8, mut alpha: Score, beta: Score) -> Option<Score> {
        if self.is_time_up() {
            return None;
        }
        let in_check = !cfg!(feature = "no-qs-evasions") && pos.is_in_check(pos.side_to_move());

        let mut best = if in_check { -INFINITY } else { evaluate(pos) };
        if best >= beta {
            return Some(best);
        }

        alpha = alpha.max(best);
        let mut moves = generate_moves(pos);
        moves.sort_by_key(|&mv| -move_score(pos, mv));

        for mv in moves {
            let skip_quiets = if cfg!(feature = "qs-all-evasions") {
                !in_check
            } else {
                best > -MATE_THRESHOLD
            };
            if skip_quiets && pos.piece_at(mv.to).is_none() {
                continue;
            }
            let next_pos = pos.make_move(mv);
            if next_pos.is_legal() {
                best = best.max(-self.quiescence(&next_pos, ply + 1, -beta, -alpha)?);
                alpha = alpha.max(best);
                if alpha >= beta {
                    break;
                }
            }
        }
        if in_check && best == -INFINITY {
            return Some(no_move_score(pos, ply));
        }
        Some(best)
    }

    fn search_child(
        &mut self,
        next_pos: &Position,
        depth: u8,
        ply: u8,
        alpha: Score,
        beta: Score,
        can_null: bool,
    ) -> Option<Score> {
        self.history.push(zobrist_hash(next_pos));
        let score = self.pvs(next_pos, depth - 1, ply + 1, -beta, -alpha, can_null);
        self.history.pop();
        let score = -score?;
        Some(score)
    }

    fn probe(&self, ply: u8) -> Option<Entry> {
        let &hash = self.history.last()?;
        let mut entry = self.table.get(hash)?;
        entry.score = score_from_tt(entry.score, ply);
        Some(entry)
    }

    fn search_move(
        &mut self,
        next_pos: &Position,
        depth: u8,
        ply: u8,
        alpha: Score,
        beta: Score,
        best_move: Option<Move>,
    ) -> Option<Score> {
        let score = if best_move.is_none() {
            self.search_child(next_pos, depth, ply, alpha, beta, true)?
        } else {
            let null_score = self.search_child(next_pos, depth, ply, alpha, alpha + 1, true)?;
            if alpha < null_score && null_score < beta {
                self.search_child(next_pos, depth, ply, alpha, beta, true)?
            } else {
                null_score
            }
        };
        Some(score)
    }

    #[must_use]
    pub fn pvs(
        &mut self,
        pos: &Position,
        depth: u8,
        ply: u8,
        mut alpha: Score,
        beta: Score,
        can_null: bool,
    ) -> Option<Score> {
        if self.is_time_up() {
            return None;
        }
        let old_alpha = alpha;

        if self.is_repetition() {
            return Some(DRAW);
        }

        if depth == 0 {
            return self.quiescence(pos, ply, alpha, beta);
        }

        let mut tt_move: Option<Move> = None;

        if let Some(entry) = self.probe(ply) {
            if let Some(score) = entry.usable_score(depth, alpha, beta) {
                return Some(score);
            }
            tt_move = Some(entry.best_move);
        }

        let is_in_check = pos.is_in_check(pos.side_to_move());
        if can_null
            && depth >= 3
            && !is_in_check
            && pos.has_non_pawn_material(pos.side_to_move())
            && evaluate(pos) >= beta
        {
            let next = pos.make_null_move();
            let null_move_score =
                self.search_child(&next, depth - 2, ply, beta - 1, beta, false)?;
            if null_move_score >= beta {
                return Some(beta);
            }
        }

        let mut best = -INFINITY;
        let mut moves = generate_moves(pos);
        let mut best_move = None;
        let mut legal_move_count = 0;
        let mut failed_quiet_moves: Vec<Move> = Vec::new();

        self.sort_moves(&mut moves, tt_move, pos, ply);

        for mv in moves {
            let next_pos = pos.make_move(mv);
            if !next_pos.is_legal() {
                continue;
            }

            let score = if depth >= 3 && !is_in_check && legal_move_count >= 3 && is_quiet(pos, mv)
            {
                let history_score =
                    self.quiet_history[pos.side_to_move() as usize][mv.from.index()][mv.to.index()];
                let reduced = self.search_child(
                    &next_pos,
                    depth - reduction(depth, legal_move_count + 1, history_score),
                    ply,
                    alpha,
                    alpha + 1,
                    true,
                )?;
                if reduced > alpha {
                    self.search_move(&next_pos, depth, ply, alpha, beta, best_move)?
                } else {
                    reduced
                }
            } else {
                self.search_move(&next_pos, depth, ply, alpha, beta, best_move)?
            };
            legal_move_count += 1;

            if score > best {
                best = score;
                best_move = Some(mv);
            }
            alpha = alpha.max(best);
            if alpha >= beta {
                self.reward_quiet(pos, depth, ply, mv, &failed_quiet_moves);
                break;
            }
            if is_quiet(pos, mv) {
                failed_quiet_moves.push(mv);
            }
        }

        let Some(best_move) = best_move else {
            return Some(no_move_score(pos, ply));
        };

        let bound = Bound::from_score(best, old_alpha, beta);
        self.store_entry(depth, best, ply, bound, best_move);

        Some(best)
    }

    #[must_use]
    pub fn search_root(&mut self, pos: &Position, depth: u8) -> Option<(Move, Score)> {
        let mut tt_move: Option<Move> = None;
        if let Some(entry) = self.probe(0) {
            tt_move = Some(entry.best_move);
        }
        let mut moves = generate_moves(pos);

        self.sort_moves(&mut moves, tt_move, pos, 0);
        let mut best_score = -INFINITY;
        let mut best_move = None;
        for mv in moves {
            let next_pos = pos.make_move(mv);
            if !next_pos.is_legal() {
                continue;
            }
            let Some(score) =
                self.search_move(&next_pos, depth, 0, best_score, INFINITY, best_move)
            else {
                return best_move.map(|t| (t, best_score));
            };
            if score > best_score {
                best_score = score;
                best_move = Some(mv);
            }
        }

        if let Some(mv) = best_move {
            self.store_entry(depth, best_score, 0, Bound::Exact, mv);
        }
        best_move.map(|t| (t, best_score))
    }
}

fn score_to_tt(score: Score, ply: u8) -> Score {
    if score >= MATE_THRESHOLD {
        return score + Score::from(ply);
    }
    if score <= -MATE_THRESHOLD {
        return score - Score::from(ply);
    }
    score
}

fn score_from_tt(score: Score, ply: u8) -> Score {
    if score >= MATE_THRESHOLD {
        return score - Score::from(ply);
    }
    if score <= -MATE_THRESHOLD {
        return score + Score::from(ply);
    }
    score
}

#[must_use]
pub fn iterative_deepening(
    game: &Game,
    max_depth: u8,
    limits: Option<&Limits>,
    table: &mut TranspositionTable,
    quiet_history: &mut QuietHistory,
    stop_flag: &AtomicBool,
    mut on_depth: impl FnMut(DepthReport),
) -> Option<Move> {
    let start = Instant::now();
    let hard_limit = limits.map(|limits| start + limits.hard);
    let mut searcher = Searcher::new(game.history().to_vec(), None, table, quiet_history);
    let mut best = searcher.search_root(game.position(), 1);
    searcher.hard_limit = hard_limit;
    searcher.stop_flag = Some(stop_flag);
    if let Some((_, score)) = best {
        on_depth(DepthReport {
            depth: 1,
            score,
            elapsed: start.elapsed(),
        });
    }

    for depth in 2..=max_depth {
        if limits.is_none_or(|l| start.elapsed() <= l.soft)
            && let Some(res) = searcher.search_root(game.position(), depth)
        {
            if !searcher.is_time_up() {
                on_depth(DepthReport {
                    depth,
                    score: res.1,
                    elapsed: start.elapsed(),
                });
            }
            best = Some(res);
        }
    }
    best.map(|(mv, _)| mv)
}

#[must_use]
pub fn best_move(
    game: &Game,
    depth: u8,
    hard_limit: Option<Instant>,
    table: &mut TranspositionTable,
    quiet_history: &mut QuietHistory,
) -> Option<Move> {
    let mut searcher = Searcher::new(game.history().to_vec(), hard_limit, table, quiet_history);
    searcher
        .search_root(game.position(), depth)
        .map(|(mv, _)| mv)
}

fn is_quiet(pos: &Position, mv: Move) -> bool {
    matches!(
        mv.kind,
        MoveKind::Normal | MoveKind::Double | MoveKind::Castle(_)
    ) && pos.piece_at(mv.to).is_none()
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the reduction is small and positive, only its integer part matters"
)]
fn reduction(depth: u8, rank: u8, history: Score) -> u8 {
    let res = (0.78 + f64::from(depth).ln() * f64::from(rank).ln() / 2.47) as Score;
    let correction = (history / HISTORY_DIV) as Score;
    (res - correction).clamp(1, Score::from(depth) - 1) as u8
}

fn no_move_score(pos: &Position, ply: u8) -> Score {
    if pos.is_in_check(pos.side_to_move()) {
        return -MATE + Score::from(ply);
    }
    DRAW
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

#[cfg(test)]
mod tests;
