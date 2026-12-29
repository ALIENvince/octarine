//! Tests for the null move: passing the turn, and when it is safe to try it.

use octarine::position::Position;
use octarine::types::Color;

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

/// Tells whether White, then Black, has a piece other than pawns and the king.
fn pieces_left(fen: &str) -> (bool, bool) {
    let pos = Position::from_fen(fen).expect("valid FEN");
    (
        pos.has_non_pawn_material(Color::White),
        pos.has_non_pawn_material(Color::Black),
    )
}

#[test]
fn kings_and_pawns_are_not_enough() {
    assert_eq!(
        pieces_left("4k3/pppp4/8/8/8/8/PPPP4/4K3 w - - 0 1"),
        (false, false)
    );
}

#[test]
fn any_single_piece_is_enough_for_its_own_side() {
    for piece in ['N', 'B', 'R', 'Q'] {
        let white = format!("4k3/pppp4/8/8/8/{piece}7/PPPP4/4K3 w - - 0 1");
        assert_eq!(pieces_left(&white), (true, false), "{white}");
        let lower = piece.to_ascii_lowercase();
        let black = format!("4k3/pppp4/{lower}7/8/8/8/PPPP4/4K3 w - - 0 1");
        assert_eq!(pieces_left(&black), (false, true), "{black}");
    }
}
