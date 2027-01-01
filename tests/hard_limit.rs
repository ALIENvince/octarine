//! Tests for the hard limit: the search must stop in the middle of a depth,
//! without losing the last good move or leaving the history dirty.

mod common;

use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use octarine::eval::Score;
use octarine::game::Game;
use octarine::position::Position;
use octarine::search::{Limits, Searcher, best_move, iterative_deepening};
use octarine::zobrist::zobrist_hash;

use common::{no_history, table};

const INFINITY: Score = Score::MAX;
const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
/// Far too deep to finish within any test.
const ENDLESS: u8 = 50;

fn position() -> Position {
    Position::from_fen(KIWIPETE).expect("valid FEN")
}

fn deadline() -> Instant {
    Instant::now() + Duration::from_millis(50)
}

#[test]
fn an_interrupted_search_has_no_result() {
    assert_eq!(
        best_move(
            &Game::new(position()),
            ENDLESS,
            Some(deadline()),
            &mut table(),
            &mut no_history()
        ),
        None
    );
}

#[test]
fn an_interrupted_search_leaves_the_history_unchanged() {
    let pos = position();
    let expected = vec![1, 2, zobrist_hash(&pos)];
    let mut table = table();
    let mut quiet_history = no_history();
    let mut searcher = Searcher::new(
        expected.clone(),
        Some(deadline()),
        &mut table,
        &mut quiet_history,
    );
    let score = searcher.pvs(&pos, ENDLESS, 0, -INFINITY, INFINITY, true);
    assert_eq!(score, None);
    assert_eq!(searcher.history(), expected);
}

#[test]
fn a_distant_hard_limit_does_not_change_the_move() {
    let game = Game::new(position());
    let distant = Some(Instant::now() + Duration::from_secs(600));
    assert_eq!(
        best_move(&game, 2, distant, &mut table(), &mut no_history()),
        best_move(&game, 2, None, &mut table(), &mut no_history())
    );
}

#[test]
fn the_hard_limit_interrupts_a_depth_and_keeps_a_move() {
    let limits = Limits {
        soft: Duration::from_secs(60),
        hard: Duration::from_millis(200),
    };
    let start = Instant::now();
    let found = iterative_deepening(
        &Game::new(position()),
        ENDLESS,
        Some(&limits),
        &mut table(),
        &mut no_history(),
        &AtomicBool::new(false),
        |_| {},
    );
    // Loose on purpose: test machines can be slow.
    assert!(start.elapsed() < Duration::from_secs(5));
    assert!(found.is_some());
}
