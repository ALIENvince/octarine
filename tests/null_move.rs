//! Tests for `Position::make_null_move`: passing the turn.

use octarine::position::Position;

/// Passes the turn and returns the placement, side, castling and en passant fields.
fn pass(fen: &str) -> String {
    let next = Position::from_fen(fen).expect("valid FEN").make_null_move();
    let fen = Position::to_fen(&next);
    fen.split(' ').take(4).collect::<Vec<_>>().join(" ")
}

#[test]
fn passing_gives_the_turn_to_the_other_side() {
    let placement = "r3k2r/pppppppp/8/8/8/8/PPPPPPPP/R3K2R";
    assert_eq!(
        pass(&format!("{placement} w KQkq - 0 1")),
        format!("{placement} b KQkq -")
    );
    assert_eq!(
        pass(&format!("{placement} b KQkq - 0 1")),
        format!("{placement} w KQkq -")
    );
}

#[test]
fn passing_clears_the_en_passant_square() {
    assert_eq!(
        pass("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1"),
        "4k3/8/8/3pP3/8/8/8/4K3 b - -"
    );
}

#[test]
fn the_original_position_is_unchanged() {
    let fen = "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1";
    let pos = Position::from_fen(fen).expect("valid FEN");
    let _ = pos.make_null_move();
    assert_eq!(Position::to_fen(&pos), fen);
}
