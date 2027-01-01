//! Tests for a transposition table that outlives a search: the engine keeps it from move to move.

mod common;

use std::sync::atomic::AtomicBool;
use std::time::Duration;

use octarine::game::Game;
use octarine::position::Position;
use octarine::search::{Limits, best_move, iterative_deepening};
use octarine::zobrist::zobrist_hash;

use common::{no_history, table};

const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
/// White mates in two moves (three plies).
const MATE_IN_TWO: &str = "7k/8/R7/1R6/8/8/8/K7 w - - 0 1";

fn position(fen: &str) -> Position {
    Position::from_fen(fen).expect("valid FEN")
}

fn limits() -> Limits {
    let long = Duration::from_secs(60);
    Limits {
        soft: long,
        hard: long,
    }
}

#[test]
fn best_move_leaves_its_result_in_the_table() {
    let pos = position(KIWIPETE);
    let mut table = table();
    let mut quiet_history = no_history();
    let found = best_move(&Game::new(pos), 3, None, &mut table, &mut quiet_history);
    let entry = table.get(zobrist_hash(&pos)).expect("the root is stored");
    assert_eq!(entry.depth, 3);
    assert_eq!(Some(entry.best_move), found);
}

#[test]
fn iterative_deepening_leaves_its_result_in_the_table() {
    let pos = position(KIWIPETE);
    let mut table = table();
    let mut quiet_history = no_history();
    let found = iterative_deepening(
        &Game::new(pos),
        3,
        Some(&limits()),
        &mut table,
        &mut quiet_history,
        &AtomicBool::new(false),
        |_| {},
    );
    let entry = table.get(zobrist_hash(&pos)).expect("the root is stored");
    assert_eq!(entry.depth, 3);
    assert_eq!(Some(entry.best_move), found);
}

#[test]
fn a_table_kept_during_the_game_does_not_delay_the_mate() {
    // Mate scores written on one move are read on the next ones, from another root.
    let mut game = Game::new(position(MATE_IN_TWO));
    let mut table = table();
    let mut quiet_history = no_history();
    let mut plies = 0;
    while let Some(mv) = iterative_deepening(
        &game,
        4,
        Some(&limits()),
        &mut table,
        &mut quiet_history,
        &AtomicBool::new(false),
        |_| {},
    ) {
        game.play(mv);
        plies += 1;
        assert!(plies <= 3, "the mate is delayed");
    }
    assert_eq!(plies, 3);
}

#[test]
fn iterative_deepening_leaves_its_scores_in_the_quiet_history() {
    let mut quiet_history = no_history();
    // Kiwipete would not do: at this depth, only captures cause cutoffs there.
    let game = Game::new(position(START));
    let _ = iterative_deepening(
        &game,
        4,
        Some(&limits()),
        &mut table(),
        &mut quiet_history,
        &AtomicBool::new(false),
        |_| {},
    );
    assert_ne!(quiet_history, no_history());
}
