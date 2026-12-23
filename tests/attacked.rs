//! Tests for `Position::is_square_attacked`.
//!
//! The boards hold no king unless it matters, so that the attacked squares
//! come only from the piece under test.

use octarine::position::Position;
use octarine::types::{Color, Square};

/// Checks all 64 squares: `by` attacks exactly the `expected` ones.
fn check_attacked(fen: &str, by: Color, expected: &[&str]) {
    let pos = Position::from_fen(fen).expect("valid FEN");
    for index in 0..64 {
        let square = Square::from_index(index);
        let name = square.name();
        assert_eq!(
            pos.is_square_attacked(square, by),
            expected.contains(&name.as_str()),
            "{name} attacked by {by:?} in {fen}"
        );
    }
}

// --- knights -----------------------------------------------------------------

#[test]
fn knight_attacks_its_jumps_only() {
    let fen = "8/8/8/8/8/6n1/8/8 w - - 0 1";
    let expected = ["f1", "h1", "e2", "e4", "f5", "h5"];
    check_attacked(fen, Color::Black, &expected);
}

#[test]
fn attacker_color_is_respected() {
    let fen = "8/8/8/8/8/6n1/8/8 w - - 0 1";
    check_attacked(fen, Color::White, &[]);
}

/// The attacker is `by`, whoever is to move.
#[test]
fn side_to_move_does_not_matter() {
    let expected = ["f1", "h1", "e2", "e4", "f5", "h5"];
    for side in ["w", "b"] {
        let fen = format!("8/8/8/8/8/6n1/8/8 {side} - - 0 1");
        check_attacked(&fen, Color::Black, &expected);
        check_attacked(&fen, Color::White, &[]);
    }
}

#[test]
fn two_knights_add_their_attacks() {
    let fen = "N7/8/8/8/8/8/8/7N b - - 0 1";
    check_attacked(fen, Color::White, &["b6", "c7", "f2", "g3"]);
}

// --- king --------------------------------------------------------------------

#[test]
fn king_attacks_its_neighbours_only() {
    let fen = "8/8/8/8/8/8/8/k7 w - - 0 1";
    check_attacked(fen, Color::Black, &["a2", "b1", "b2"]);
}

// --- sliders -----------------------------------------------------------------

#[test]
fn bishop_attacks_its_diagonals_only() {
    let fen = "8/8/8/8/8/8/1b6/8 w - - 0 1";
    let expected = ["a1", "a3", "c1", "c3", "d4", "e5", "f6", "g7", "h8"];
    check_attacked(fen, Color::Black, &expected);
}

#[test]
fn rook_attacks_its_lines_only() {
    let fen = "8/8/8/8/8/8/8/r7 w - - 0 1";
    let expected = [
        "a2", "a3", "a4", "a5", "a6", "a7", "a8", // file
        "b1", "c1", "d1", "e1", "f1", "g1", "h1", // rank
    ];
    check_attacked(fen, Color::Black, &expected);
}

#[test]
fn queen_attacks_lines_and_diagonals() {
    let fen = "8/8/8/8/8/8/8/q7 w - - 0 1";
    let expected = [
        "a2", "a3", "a4", "a5", "a6", "a7", "a8", // file
        "b1", "c1", "d1", "e1", "f1", "g1", "h1", // rank
        "b2", "c3", "d4", "e5", "f6", "g7", "h8", // diagonal
    ];
    check_attacked(fen, Color::Black, &expected);
}

/// A white pawn on d3 shields f1 from the bishop on a6. The pawn itself is
/// attacked.
#[test]
fn enemy_piece_blocks_a_bishop() {
    let fen = "8/8/b7/8/8/3P4/8/8 w - - 0 1";
    check_attacked(fen, Color::Black, &["b7", "c8", "b5", "c4", "d3"]);
}

/// Pieces of both colors stop a ray; the blocker's square is attacked, which
/// means "defended" when it holds a friendly piece.
#[test]
fn both_colors_block_rooks_and_queens() {
    for piece in ["r", "q"] {
        let fen = format!("8/8/8/8/8/N7/PP6/{piece}1n5 w - - 0 1");
        let pos = Position::from_fen(&fen).expect("valid FEN");
        for (name, expected) in [("a2", true), ("a3", false), ("c1", true), ("d1", false)] {
            let square = Square::from_square_name(name).expect("valid square name");
            assert_eq!(
                pos.is_square_attacked(square, Color::Black),
                expected,
                "{name} in {fen}"
            );
        }
    }
}

// --- pawns -------------------------------------------------------------------

/// Each case runs with both sides to move: only `by` may matter.
fn check_pawns(board: &str, by: Color, expected: &[&str]) {
    for side in ["w", "b"] {
        check_attacked(&format!("{board} {side} - - 0 1"), by, expected);
    }
}

#[test]
fn white_pawn_attacks_upwards() {
    check_pawns("8/8/8/8/4P3/8/8/8", Color::White, &["d5", "f5"]);
}

#[test]
fn black_pawn_attacks_downwards() {
    check_pawns("8/8/8/8/4p3/8/8/8", Color::Black, &["d3", "f3"]);
}

#[test]
fn edge_pawns_do_not_wrap() {
    check_pawns("8/8/8/8/P6P/8/8/8", Color::White, &["b5", "g5"]);
    check_pawns("8/8/8/8/p6p/8/8/8", Color::Black, &["b3", "g3"]);
}

#[test]
fn pawns_of_the_other_color_do_not_count() {
    check_pawns("8/8/8/8/4P3/8/8/8", Color::Black, &[]);
    check_pawns("8/8/8/8/4p3/8/8/8", Color::White, &[]);
}
