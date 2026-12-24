//! Tests for `Display` on `Move`: UCI long algebraic notation.

use octarine::movegen::generate_moves;
use octarine::moves::{Move, MoveKind};
use octarine::position::Position;
use octarine::types::{CastleSide, Piece, Square};

fn uci(from: &str, to: &str, kind: MoveKind) -> String {
    let sq = |name| Square::from_square_name(name).expect("valid square name");
    Move {
        from: sq(from),
        to: sq(to),
        kind,
    }
    .to_string()
}

#[test]
fn most_moves_are_just_two_squares() {
    assert_eq!(uci("g1", "f3", MoveKind::Normal), "g1f3");
    assert_eq!(uci("e2", "e4", MoveKind::Double), "e2e4");
    assert_eq!(uci("e5", "d6", MoveKind::EnPassant), "e5d6");
}

#[test]
fn castling_is_the_king_move() {
    let king = MoveKind::Castle(CastleSide::King);
    let queen = MoveKind::Castle(CastleSide::Queen);
    assert_eq!(uci("e1", "g1", king), "e1g1");
    assert_eq!(uci("e8", "c8", queen), "e8c8");
}

#[test]
fn promotions_end_with_a_lowercase_letter_for_both_colors() {
    for (piece, letter) in [
        (Piece::Queen, 'q'),
        (Piece::Rook, 'r'),
        (Piece::Bishop, 'b'),
        (Piece::Knight, 'n'),
    ] {
        let kind = MoveKind::Promotion(piece);
        assert_eq!(uci("e7", "e8", kind), format!("e7e8{letter}"));
        assert_eq!(uci("a2", "b1", kind), format!("a2b1{letter}"));
    }
}

#[test]
fn every_move_of_a_position_has_a_different_name() {
    // Reading a move back relies on this.
    let fens = [
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
    ];
    for fen in fens {
        let pos = Position::from_fen(fen).expect("valid FEN");
        let mut names: Vec<String> = generate_moves(&pos).iter().map(Move::to_string).collect();
        let total = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), total, "{fen}");
    }
}
