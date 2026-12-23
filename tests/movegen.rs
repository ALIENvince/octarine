//! Tests for `generate_moves`.
//!
//! They look at the moves leaving one square, never at the total count, so
//! they stay valid when other pieces get their own generator.

use octarine::movegen::generate_moves;
use octarine::moves::{Move, MoveKind};
use octarine::position::Position;
use octarine::types::Square;

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const START_BLACK: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1";

fn sq(name: &str) -> Square {
    Square::from_square_name(name).expect("valid square name")
}

/// Checks that the moves leaving `from` are exactly `expected`, in any order.
fn check_moves_from(fen: &str, from: &str, expected: &[(&str, MoveKind)]) {
    let pos = Position::from_fen(fen).expect("valid FEN");
    let from = sq(from);
    let found: Vec<Move> = generate_moves(&pos)
        .into_iter()
        .filter(|m| m.from == from)
        .collect();

    assert_eq!(found.len(), expected.len(), "found {found:?}");
    for &(to, kind) in expected {
        let to = sq(to);
        let wanted = Move { from, to, kind };
        assert!(found.contains(&wanted), "missing {wanted:?} in {found:?}");
    }
}

#[test]
fn white_pawn_pushes_one_or_two_squares() {
    let expected = [("e3", MoveKind::Normal), ("e4", MoveKind::Double)];
    check_moves_from(START, "e2", &expected);
}

#[test]
fn black_pawn_pushes_one_or_two_squares() {
    let expected = [("e6", MoveKind::Normal), ("e5", MoveKind::Double)];
    check_moves_from(START_BLACK, "e7", &expected);
}

#[test]
fn pawn_off_its_starting_rank_pushes_one_square() {
    let fen = "4k3/8/8/8/8/4P3/8/4K3 w - - 0 1";
    check_moves_from(fen, "e3", &[("e4", MoveKind::Normal)]);
}

#[test]
fn blocked_pawn_does_not_push() {
    let fen = "4k3/8/8/8/8/4n3/4P3/4K3 w - - 0 1";
    check_moves_from(fen, "e2", &[]);
}

#[test]
fn piece_on_the_fourth_rank_only_blocks_the_double_push() {
    let fen = "4k3/8/8/8/4n3/8/4P3/4K3 w - - 0 1";
    check_moves_from(fen, "e2", &[("e3", MoveKind::Normal)]);
}

#[test]
fn only_the_side_to_move_plays() {
    check_moves_from(START, "e7", &[]);
    check_moves_from(START_BLACK, "e2", &[]);
}
