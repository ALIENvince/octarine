//! Tests for the UCI module.

use octarine::moves::{Move, MoveKind};
use octarine::position::Position;
use octarine::types::{CastleSide, Piece, Square};
use octarine::uci::{parse_move, parse_position};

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

/// Runs `parse_position` and returns the FEN of the result, easier to compare.
fn position_fen(args: &str) -> Option<String> {
    parse_position(args).map(|pos| Position::to_fen(&pos))
}

#[test]
fn parse_position_reads_the_starting_position() {
    assert_eq!(position_fen("startpos").as_deref(), Some(START));
}

#[test]
fn parse_position_plays_the_moves_in_order() {
    let expected = "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6 0 2";
    let actual = position_fen("startpos moves e2e4 e7e5");
    assert_eq!(actual.as_deref(), Some(expected));
}

#[test]
fn parse_position_reads_a_fen() {
    let fen = "4k3/8/8/8/8/8/8/4K2R w K - 0 1";
    let actual = position_fen(&format!("fen {fen}"));
    assert_eq!(actual.as_deref(), Some(fen));
}

#[test]
fn parse_position_plays_moves_after_a_fen() {
    let actual = position_fen("fen 4k3/8/8/8/8/8/8/4K2R w K - 0 1 moves e1g1");
    assert_eq!(actual.as_deref(), Some("4k3/8/8/8/8/8/8/5RK1 b - - 1 1"));
}

#[test]
fn parse_position_accepts_an_empty_move_list() {
    assert_eq!(position_fen("startpos moves").as_deref(), Some(START));
}

#[test]
fn parse_position_rejects_the_whole_list_if_one_move_is_illegal() {
    for args in [
        "startpos moves e2e5",
        "startpos moves e2e4 e2e4",
        "startpos moves e2e4 blabla e7e5",
    ] {
        assert_eq!(position_fen(args), None, "accepted {args:?}");
    }
}

#[test]
fn parse_position_rejects_an_invalid_start() {
    for args in ["", "blabla", "fen", "fen blabla", "moves e2e4"] {
        assert_eq!(position_fen(args), None, "accepted {args:?}");
    }
}
