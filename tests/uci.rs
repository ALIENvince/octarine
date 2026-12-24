//! Tests for the UCI module.

use octarine::moves::{Move, MoveKind};
use octarine::position::Position;
use octarine::types::{CastleSide, Piece, Square};
use octarine::uci::parse_move;

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

fn parse(fen: &str, text: &str) -> Option<Move> {
    parse_move(&Position::from_fen(fen).expect("valid FEN"), text)
}

fn kind(fen: &str, text: &str) -> Option<MoveKind> {
    parse(fen, text).map(|mv| mv.kind)
}

#[test]
fn parse_move_finds_the_squares_and_the_kind() {
    let sq = |name| Square::from_square_name(name).expect("valid square name");
    let expected = Move {
        from: sq("e2"),
        to: sq("e4"),
        kind: MoveKind::Double,
    };
    assert_eq!(parse(START, "e2e4"), Some(expected));
    assert_eq!(kind(START, "g1f3"), Some(MoveKind::Normal));
}

#[test]
fn parse_move_depends_on_the_position() {
    // The same text is castling with a king on e1, a plain move with a rook.
    let king = "4k3/8/8/8/8/8/8/4K2R w K - 0 1";
    let rook = "4k3/8/8/8/8/8/K7/4R3 w - - 0 1";
    assert_eq!(kind(king, "e1g1"), Some(MoveKind::Castle(CastleSide::King)));
    assert_eq!(kind(rook, "e1g1"), Some(MoveKind::Normal));
}

#[test]
fn parse_move_reads_en_passant_and_promotions() {
    let en_passant = "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1";
    assert_eq!(kind(en_passant, "e5d6"), Some(MoveKind::EnPassant));

    let promotion = "8/P6k/8/8/8/8/8/K7 w - - 0 1";
    let queen = MoveKind::Promotion(Piece::Queen);
    let knight = MoveKind::Promotion(Piece::Knight);
    assert_eq!(kind(promotion, "a7a8q"), Some(queen));
    assert_eq!(kind(promotion, "a7a8n"), Some(knight));
    assert_eq!(parse(promotion, "a7a8"), None, "the piece is required");
}

#[test]
fn parse_move_rejects_anything_that_is_not_a_legal_move() {
    for text in [
        "e2d6", "e2e5", "e7e5", "", "e2", "E2E4", "e2e4q", "blabla", "é♞",
    ] {
        assert_eq!(parse(START, text), None, "accepted {text:?}");
    }
}

#[test]
fn parse_move_rejects_a_pinned_piece() {
    let fen = "k3r3/8/8/8/8/8/4B3/4K3 w - - 0 1";
    assert_eq!(parse(fen, "e2d3"), None);
}
