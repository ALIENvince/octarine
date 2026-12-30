//! Tests for repetition detection: a position already seen earlier in the game
//! or in the searched line is worth a draw.

mod common;

use octarine::eval::Score;
use octarine::game::Game;
use octarine::position::Position;
use octarine::search::{Searcher, best_move};
use octarine::uci::parse_position;
use octarine::zobrist::zobrist_hash;

use common::{no_history, table};

const INFINITY: Score = Score::MAX;
/// White is a rook down and to move.
const ROOK_DOWN: &str = "k7/1r6/8/8/8/8/8/7K w - - 0 1";

fn position(fen: &str) -> Position {
    Position::from_fen(fen).expect("valid FEN")
}

fn game(args: &str) -> Game {
    parse_position(args).expect("valid position")
}

fn score(pos: &Position, history: Vec<u64>, depth: u8) -> Score {
    Searcher::new(history, None, &mut table(), &mut no_history())
        .pvs(pos, depth, 1, -INFINITY, INFINITY, true)
        .expect("no hard limit, never interrupted")
}

#[test]
fn a_position_seen_before_is_a_draw_at_every_depth() {
    let pos = position(ROOK_DOWN);
    let hash = zobrist_hash(&pos);
    for depth in 0..=3 {
        // 1 and 2 stand for two other positions.
        assert_eq!(
            score(&pos, vec![hash, 1, 2, hash], depth),
            0,
            "depth {depth}"
        );
    }
}

#[test]
fn a_position_seen_for_the_first_time_is_not_a_draw() {
    let pos = position(ROOK_DOWN);
    let hash = zobrist_hash(&pos);
    for depth in 0..=3 {
        let got = score(&pos, vec![1, 2, hash], depth);
        assert!(got < -300, "depth {depth}: got {got}");
    }
}

#[test]
fn the_search_leaves_the_history_unchanged() {
    let pos = position("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
    let expected = vec![1, 2, zobrist_hash(&pos)];
    let mut table = table();
    let mut quiet_history = no_history();
    let mut searcher = Searcher::new(expected.clone(), None, &mut table, &mut quiet_history);
    // A narrow window forces cutoffs.
    let _ = searcher.pvs(&pos, 3, 0, -1, 1, true);
    assert_eq!(searcher.history(), expected);
}

#[test]
fn the_losing_side_repeats() {
    let game = game(&format!("fen {ROOK_DOWN} moves h1g1 b7b6 g1h1 b6b7"));
    for depth in 1..=4 {
        let mv = best_move(&game, depth, None, &mut table(), &mut no_history())
            .expect("a legal move exists");
        assert_eq!(mv.to_string(), "h1g1", "depth {depth}");
    }
}

#[test]
fn the_winning_side_does_not_repeat() {
    let game = game(&format!("fen {ROOK_DOWN} moves h1g1 b7b6 g1h1"));
    for depth in 1..=4 {
        let mv = best_move(&game, depth, None, &mut table(), &mut no_history())
            .expect("a legal move exists");
        assert_ne!(mv.to_string(), "b6b7", "depth {depth}");
    }
}
