//! Tests for `game_phase`: 24 with all the pieces on the board, 0 with kings and pawns only.

use octarine::eval::game_phase;
use octarine::position::Position;

fn phase(fen: &str) -> i32 {
    game_phase(&Position::from_fen(fen).expect("valid FEN"))
}

#[test]
fn starting_position_is_a_full_middlegame() {
    let start = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    assert_eq!(phase(start), 24);
}

#[test]
fn kings_and_pawns_are_a_full_endgame() {
    assert_eq!(phase("4k3/8/8/8/8/8/8/4K3 w - - 0 1"), 0);
    assert_eq!(phase("4k3/pppppppp/8/8/8/8/PPPPPPPP/4K3 w - - 0 1"), 0);
}

#[test]
fn each_piece_has_its_weight_for_both_colors() {
    for (piece, weight) in [('N', 1), ('B', 1), ('R', 2), ('Q', 4)] {
        let white = format!("4k3/8/8/8/3{piece}4/8/8/4K3 w - - 0 1");
        let black = format!(
            "4k3/8/8/8/3{}4/8/8/4K3 w - - 0 1",
            piece.to_ascii_lowercase()
        );
        assert_eq!(phase(&white), weight, "white {piece}");
        assert_eq!(phase(&black), weight, "black {piece}");
    }
}

#[test]
fn the_phase_does_not_depend_on_the_side_to_move() {
    assert_eq!(phase("r3k2r/8/8/8/8/8/8/R3K2R w - - 0 1"), 8);
    assert_eq!(phase("r3k2r/8/8/8/8/8/8/R3K2R b - - 0 1"), 8);
}

#[test]
fn early_promotions_do_not_exceed_the_maximum() {
    // Starting pieces plus a second white queen.
    let fen = "rnbqkbnr/ppppppp1/8/8/8/Q7/PPPPPPP1/RNBQKBNR w KQkq - 0 1";
    assert_eq!(phase(fen), 24);
}
