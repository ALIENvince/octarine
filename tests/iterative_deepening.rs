//! Tests for `iterative_deepening`: it must go deeper while time remains, and stop once it is spent.

mod common;

use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use octarine::game::Game;
use octarine::moves::Move;
use octarine::position::Position;
use octarine::search::{Limits, best_move, iterative_deepening};

use common::{no_history, table};

const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
/// White mates in two moves (three plies): Ra7 or Rb7 first, then the other rook on the back rank.
/// The pawn on g2 is a bait: a shallow search takes it instead.
const MATE_IN_TWO: &str = "7k/8/8/8/8/8/R5p1/1R4K1 w - - 0 1";
const STALEMATE: &str = "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1";
const CHECKMATE: &str = "7k/6Q1/6K1/8/8/8/8/8 b - - 0 1";

fn game(fen: &str) -> Game {
    Game::new(Position::from_fen(fen).expect("valid FEN"))
}

fn limits(soft: Duration) -> Limits {
    Limits { soft, hard: soft }
}

#[test]
fn reaches_the_maximum_depth_when_there_is_time() {
    let game = game(MATE_IN_TWO);
    let shallow = best_move(&game, 1, None, &mut table(), &mut no_history());
    // Both moves mate in two: which one is played depends on the move order.
    let mates = ["a2a7", "b1b7"];
    let is_mate = |mv: Option<Move>| mv.is_some_and(|mv| mates.contains(&mv.to_string().as_str()));
    assert!(
        !is_mate(shallow),
        "the position must tell the depths apart, got {shallow:?}"
    );

    let found = iterative_deepening(
        &game,
        3,
        Some(&limits(Duration::from_secs(60))),
        &mut table(),
        &mut no_history(),
        &AtomicBool::new(false),
        |_| {},
    );
    assert!(is_mate(found), "got {found:?}");
}

#[test]
fn reaches_the_maximum_depth_without_any_limit() {
    let game = game(MATE_IN_TWO);
    let shallow = best_move(&game, 1, None, &mut table(), &mut no_history());
    // Both moves mate in two: which one is played depends on the move order.
    let mates = ["a2a7", "b1b7"];
    let is_mate = |mv: Option<Move>| mv.is_some_and(|mv| mates.contains(&mv.to_string().as_str()));
    assert!(
        !is_mate(shallow),
        "the position must tell the depths apart, got {shallow:?}"
    );

    let found = iterative_deepening(
        &game,
        3,
        None,
        &mut table(),
        &mut no_history(),
        &AtomicBool::new(false),
        |_| {},
    );
    assert!(is_mate(found), "got {found:?}");
}

#[test]
fn plays_the_depth_one_move_without_any_time() {
    let game = game(MATE_IN_TWO);
    let found = iterative_deepening(
        &game,
        3,
        Some(&limits(Duration::ZERO)),
        &mut table(),
        &mut no_history(),
        &AtomicBool::new(false),
        |_| {},
    );
    assert!(found.is_some());
    assert_eq!(
        found,
        best_move(&game, 1, None, &mut table(), &mut no_history())
    );
}

#[test]
fn stops_long_before_the_maximum_depth_when_time_is_spent() {
    let start = Instant::now();
    let found = iterative_deepening(
        &game(KIWIPETE),
        50,
        Some(&limits(Duration::from_millis(1))),
        &mut table(),
        &mut no_history(),
        &AtomicBool::new(false),
        |_| {},
    );
    assert!(found.is_some());
    // Loose on purpose: test machines can be slow.
    assert!(start.elapsed() < Duration::from_secs(10));
}

#[test]
fn finds_no_move_when_the_game_is_over() {
    for fen in [STALEMATE, CHECKMATE] {
        let found = iterative_deepening(
            &game(fen),
            5,
            Some(&limits(Duration::from_secs(1))),
            &mut table(),
            &mut no_history(),
            &AtomicBool::new(false),
            |_| {},
        );
        assert_eq!(found, None, "{fen}");
    }
}
