use std::time::{Duration, Instant};

use crate::eval::{Score, evaluate, piece_value};
use crate::game::Game;
use crate::movegen::generate_moves;
use crate::moves::{Move, MoveKind};
use crate::position::Position;
use crate::tt::{Bound, Entry, TranspositionTable};
use crate::zobrist::zobrist_hash;

const DRAW: Score = 0;
const INFINITY: Score = Score::MAX;
const MATE: Score = 100_000;
const MATE_THRESHOLD: Score = MATE - 255;
const MAX_PLY: usize = 256;
const VICTIM_FACTOR: Score = 10;

pub struct Limits {
    pub soft: Duration,
    pub hard: Duration,
}

pub struct Searcher<'table> {
    history: Vec<u64>,
    hard_limit: Option<Instant>,
    table: &'table mut TranspositionTable,
    killers: [[Option<Move>; 2]; MAX_PLY],
}
impl<'table> Searcher<'table> {
    #[must_use]
    pub fn new(
        history: Vec<u64>,
        hard_limit: Option<Instant>,
        table: &'table mut TranspositionTable,
    ) -> Searcher<'table> {
        Searcher {
            history,
            hard_limit,
            table,
            killers: [[None; 2]; MAX_PLY],
        }
    }

    #[must_use]
    pub fn history(&self) -> &[u64] {
        &self.history
    }

    fn store_killer(&mut self, ply: u8, mv: Move) {
        let row = &mut self.killers[usize::from(ply)];
        if row[0] != Some(mv) {
            row[1] = row[0];
            row[0] = Some(mv);
        }
    }

    fn quiescence(&self, pos: &Position, mut alpha: Score, beta: Score) -> Option<Score> {
        if let Some(hard_limit) = self.hard_limit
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
                best = best.max(-self.quiescence(&next_pos, -beta, -alpha)?);
                alpha = alpha.max(best);
                if alpha >= beta {
                    break;
                }
            }
        }
        Some(best)
    }

    #[must_use]
    pub fn alpha_beta_negamax(
        &mut self,
        pos: &Position,
        depth: u8,
        ply: u8,
        mut alpha: Score,
        beta: Score,
    ) -> Option<Score> {
        if let Some(hard_limit) = self.hard_limit
            && Instant::now() >= hard_limit
        {
            return None;
        }
        let old_alpha = alpha;

        if let Some((last, old_history)) = self.history.split_last()
            && old_history.contains(last)
        {
            return Some(DRAW);
        }

        if depth == 0 {
            return self.quiescence(pos, alpha, beta);
        }

        let mut tt_move: Option<Move> = None;

        if let Some(&hash) = self.history.last()
            && let Some(mut entry) = self.table.get(hash)
        {
            entry.score = score_from_tt(entry.score, ply);
            if let Some(score) = entry.usable_score(depth, alpha, beta) {
                return Some(score);
            }
            tt_move = Some(entry.best_move);
        }

        let mut best = -INFINITY;
        let mut moves = generate_moves(pos);
        let mut best_move = None;

        moves.sort_by_key(|&mv| {
            (
                Some(mv) != tt_move,
                -move_score(pos, mv),
                !self.killers[usize::from(ply)].contains(&Some(mv)),
            )
        });

        for mv in moves {
            let next_pos = pos.make_move(mv);
            if next_pos.is_legal() {
                self.history.push(zobrist_hash(&next_pos));
                let score = self.alpha_beta_negamax(&next_pos, depth - 1, ply + 1, -beta, -alpha);

                self.history.pop();
                let score = -score?;
                if score > best {
                    best = score;
                    best_move = Some(mv);
                }
                alpha = alpha.max(best);
                if alpha >= beta {
                    if is_quiet(pos, mv) {
                        self.store_killer(ply, mv);
                    }
                    break;
                }
            }
        }

        let Some(best_move) = best_move else {
            if pos.is_in_check(pos.side_to_move()) {
                return Some(-MATE + Score::from(ply));
            }
            return Some(DRAW);
        };

        let bound = Bound::from_score(best, old_alpha, beta);

        if let Some(&hash) = self.history.last() {
            self.table.store(Entry {
                hash,
                depth,
                score: score_to_tt(best, ply),
                bound,
                best_move,
            });
        }

        Some(best)
    }

    #[must_use]
    pub fn best_move(&mut self, pos: &Position, depth: u8) -> Option<Move> {
        let mut tt_move: Option<Move> = None;
        if let Some(&hash) = self.history.last()
            && let Some(entry) = self.table.get(hash)
        {
            tt_move = Some(entry.best_move);
        }
        let mut moves = generate_moves(pos);
        moves.sort_by_key(|&mv| (Some(mv) != tt_move, -move_score(pos, mv)));
        let mut best_score = -INFINITY;
        let mut best_move = None;
        for mv in moves {
            let next_pos = pos.make_move(mv);
            if !next_pos.is_legal() {
                continue;
            }
            self.history.push(zobrist_hash(&next_pos));
            let score = self.alpha_beta_negamax(&next_pos, depth - 1, 1, -INFINITY, -best_score);

            self.history.pop();
            let score = -score?;
            if score > best_score {
                best_score = score;
                best_move = Some(mv);
            }
        }

        if let Some(&hash) = self.history.last()
            && let Some(mv) = best_move
        {
            self.table.store(Entry {
                hash,
                depth,
                score: best_score,
                bound: Bound::Exact,
                best_move: mv,
            });
        }
        best_move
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
    limits: &Limits,
    table: &mut TranspositionTable,
) -> Option<Move> {
    let start = Instant::now();
    let hard_limit = Some(start + limits.hard);
    let mut searcher = Searcher::new(game.history().to_vec(), None, table);
    let mut best = searcher.best_move(game.position(), 1);
    searcher.hard_limit = hard_limit;
    for depth in 2..=max_depth {
        if start.elapsed() <= limits.soft
            && let Some(res) = searcher.best_move(game.position(), depth)
        {
            best = Some(res);
        }
    }
    best
}

#[must_use]
pub fn best_move(
    game: &Game,
    depth: u8,
    hard_limit: Option<Instant>,
    table: &mut TranspositionTable,
) -> Option<Move> {
    let mut searcher = Searcher::new(game.history().to_vec(), hard_limit, table);
    searcher.best_move(game.position(), depth)
}

fn is_quiet(pos: &Position, mv: Move) -> bool {
    matches!(
        mv.kind,
        MoveKind::Normal | MoveKind::Double | MoveKind::Castle(_)
    ) && pos.piece_at(mv.to).is_none()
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
mod tests {
    use super::*;

    /// Finds the move written `uci` in the position, and tells whether it is quiet.
    fn quiet(fen: &str, uci: &str) -> bool {
        let pos = Position::from_fen(fen).expect("valid FEN");
        let mv = generate_moves(&pos)
            .into_iter()
            .find(|mv| mv.to_string() == uci)
            .unwrap_or_else(|| panic!("{uci} not generated"));
        is_quiet(&pos, mv)
    }

    #[test]
    fn moves_that_keep_the_material_are_quiet() {
        let fen = "4k3/8/8/8/8/8/4P3/R3K2R w KQ - 0 1";
        for uci in ["a1a5", "e2e3", "e2e4", "e1g1", "e1c1"] {
            assert!(quiet(fen, uci), "{uci} should be quiet");
        }
    }

    #[test]
    fn captures_are_not_quiet() {
        assert!(!quiet("4k3/8/8/3p4/8/4N3/8/4K3 w - - 0 1", "e3d5"));
    }

    #[test]
    fn en_passant_is_not_quiet() {
        assert!(!quiet("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", "e5d6"));
    }

    #[test]
    fn promotions_are_not_quiet() {
        let fen = "1n2k3/P7/8/8/8/8/8/4K3 w - - 0 1";
        for uci in ["a7a8q", "a7a8n", "a7b8q"] {
            assert!(!quiet(fen, uci), "{uci} should not be quiet");
        }
    }

    const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    /// Three distinct quiet moves from the starting position.
    fn three_moves() -> [Move; 3] {
        let pos = Position::from_fen(START_FEN).expect("valid FEN");
        let moves = generate_moves(&pos);
        [moves[0], moves[1], moves[2]]
    }

    #[test]
    fn a_new_killer_pushes_the_previous_one_back() {
        let [a, b, c] = three_moves();
        let mut table = TranspositionTable::new(1);
        let mut searcher = Searcher::new(Vec::new(), None, &mut table);
        searcher.store_killer(3, a);
        assert_eq!(searcher.killers[3], [Some(a), None]);
        searcher.store_killer(3, b);
        assert_eq!(searcher.killers[3], [Some(b), Some(a)]);
        searcher.store_killer(3, c);
        assert_eq!(searcher.killers[3], [Some(c), Some(b)]);
        assert_eq!(
            searcher.killers[2],
            [None, None],
            "other plies are untouched"
        );
    }

    #[test]
    fn storing_the_same_killer_twice_keeps_the_other_one() {
        let [a, b, _] = three_moves();
        let mut table = TranspositionTable::new(1);
        let mut searcher = Searcher::new(Vec::new(), None, &mut table);
        searcher.store_killer(3, a);
        searcher.store_killer(3, b);
        searcher.store_killer(3, b);
        assert_eq!(searcher.killers[3], [Some(b), Some(a)]);
    }

    #[test]
    fn a_search_records_killers() {
        let pos = Position::from_fen(START_FEN).expect("valid FEN");
        let mut table = TranspositionTable::new(1 << 16);
        let mut searcher = Searcher::new(vec![zobrist_hash(&pos)], None, &mut table);
        let _ = searcher.best_move(&pos, 4);
        assert!(searcher.killers.iter().flatten().any(Option::is_some));
    }
}
