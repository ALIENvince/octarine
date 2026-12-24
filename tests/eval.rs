//! Tests for `evaluate`: material only, seen from the side to move.
//!
//! Exact scores use the piece values of step 8 (100, 320, 330, 500, 900).

use octarine::eval::evaluate;
use octarine::position::Position;

fn eval(fen: &str) -> i32 {
    evaluate(&Position::from_fen(fen).expect("valid FEN"))
}

#[test]
fn equal_material_is_zero_for_both_sides() {
    let board = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
    assert_eq!(eval(&format!("{board} w KQkq - 0 1")), 0);
    assert_eq!(eval(&format!("{board} b KQkq - 0 1")), 0);
}

#[test]
fn score_is_seen_from_the_side_to_move() {
    // Black is missing the queen.
    let board = "rnb1kbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
    assert_eq!(eval(&format!("{board} w KQkq - 0 1")), 900);
    assert_eq!(eval(&format!("{board} b KQkq - 0 1")), -900);
}

#[test]
fn each_piece_has_its_value() {
    for (piece, value) in [("P", 100), ("N", 320), ("B", 330), ("R", 500), ("Q", 900)] {
        let white = format!("4k3/8/8/8/3{piece}4/8/8/4K3 w - - 0 1");
        assert_eq!(eval(&white), value, "white {piece}");
        let black = format!("4k3/8/8/8/3{}4/8/8/4K3 b - - 0 1", piece.to_lowercase());
        assert_eq!(eval(&black), value, "black {piece}");
    }
}

#[test]
fn every_piece_is_counted() {
    // Three white pawns against a black rook.
    assert_eq!(eval("4k3/8/8/3r4/8/8/PPP5/4K3 w - - 0 1"), -200);
}

#[test]
fn placement_does_not_matter_yet() {
    let corner = eval("4k3/8/8/8/8/8/8/N3K3 w - - 0 1");
    let center = eval("4k3/8/8/8/4N3/8/8/4K3 w - - 0 1");
    assert_eq!(corner, center);
}
