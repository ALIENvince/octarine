//! Tests for `Position::is_legal`, always called on the position after a move.

use octarine::movegen::generate_moves;
use octarine::moves::{Move, MoveKind};
use octarine::position::Position;
use octarine::types::Square;

fn sq(name: &str) -> Square {
    Square::from_square_name(name).expect("valid square name")
}

/// Plays one move from `fen` and asks whether it was legal.
fn legal(fen: &str, from: &str, to: &str, kind: MoveKind) -> bool {
    let pos = Position::from_fen(fen).expect("valid FEN");
    pos.make_move(Move {
        from: sq(from),
        to: sq(to),
        kind,
    })
    .is_legal()
}

fn count_legal_moves(fen: &str) -> usize {
    let pos = Position::from_fen(fen).expect("valid FEN");
    generate_moves(&pos)
        .into_iter()
        .filter(|&mv| pos.make_move(mv).is_legal())
        .count()
}

#[test]
fn pinned_bishop_cannot_leave_the_file() {
    let fen = "k3r3/8/8/8/8/8/4B3/4K3 w - - 0 1";
    assert!(!legal(fen, "e2", "d3", MoveKind::Normal));
}

#[test]
fn pinned_rook_can_slide_along_the_pin() {
    let fen = "k3r3/8/8/8/8/8/4R3/4K3 w - - 0 1";
    assert!(legal(fen, "e2", "e5", MoveKind::Normal));
    assert!(legal(fen, "e2", "e8", MoveKind::Normal), "takes the pinner");
    assert!(!legal(fen, "e2", "d2", MoveKind::Normal));
}

#[test]
fn black_pieces_can_be_pinned_too() {
    let fen = "4k3/4b3/8/8/8/8/8/K3R3 b - - 0 1";
    assert!(!legal(fen, "e7", "d6", MoveKind::Normal));
    assert!(legal(fen, "e8", "d7", MoveKind::Normal));
}

#[test]
fn king_cannot_step_onto_an_attacked_square() {
    let fen = "k2r4/8/8/8/8/8/8/4K3 w - - 0 1";
    assert!(!legal(fen, "e1", "d1", MoveKind::Normal));
    assert!(!legal(fen, "e1", "d2", MoveKind::Normal));
    assert!(legal(fen, "e1", "e2", MoveKind::Normal));
}

#[test]
fn king_cannot_flee_along_the_checking_ray() {
    let fen = "k3r3/8/8/8/8/8/4K3/8 w - - 0 1";
    assert!(!legal(fen, "e2", "e1", MoveKind::Normal));
    assert!(legal(fen, "e2", "d2", MoveKind::Normal));
}

#[test]
fn king_can_only_take_undefended_pieces() {
    let defended = "k2r4/8/8/8/8/8/3n4/4K3 w - - 0 1";
    let undefended = "k7/8/8/8/8/8/3n4/4K3 w - - 0 1";
    assert!(!legal(defended, "e1", "d2", MoveKind::Normal));
    assert!(legal(undefended, "e1", "d2", MoveKind::Normal));
}

#[test]
fn check_must_be_answered() {
    let fen = "k3r3/8/8/8/8/8/P7/2B1K3 w - - 0 1";
    assert!(!legal(fen, "a2", "a3", MoveKind::Normal), "ignores check");
    assert!(legal(fen, "c1", "e3", MoveKind::Normal), "blocks check");
}

#[test]
fn giving_check_is_legal() {
    let fen = "k7/8/8/8/8/8/8/1R2K3 w - - 0 1";
    assert!(legal(fen, "b1", "a1", MoveKind::Normal));
}

#[test]
fn en_passant_cannot_open_the_rank_onto_the_king() {
    // Both pawns leave the fifth rank at once: the rook on h5 now sees a5.
    let fen = "8/8/8/K2pP2r/8/8/8/7k w - d6 0 1";
    assert!(!legal(fen, "e5", "d6", MoveKind::EnPassant));
}

#[test]
fn checkmate_and_stalemate_leave_no_legal_move() {
    let checkmate = "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3";
    let stalemate = "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1";
    assert_eq!(count_legal_moves(checkmate), 0);
    assert_eq!(count_legal_moves(stalemate), 0);
}

#[test]
fn legal_move_counts_match_the_perft_positions() {
    // Depth 1 reference values, same positions as tests/perft.rs.
    let positions = [
        (
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            20,
        ),
        (
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            48,
        ),
        ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 14),
        (
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
            6,
        ),
        (
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
            44,
        ),
        (
            "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
            46,
        ),
    ];
    for (fen, expected) in positions {
        assert_eq!(count_legal_moves(fen), expected, "{fen}");
    }
}

#[test]
#[should_panic(expected = "no king")]
fn missing_king_panics() {
    // White to move: the king to check is Black's, and there is none.
    let pos = Position::from_fen("8/8/8/8/8/8/8/K7 w - - 0 1").expect("valid FEN");
    let _ = pos.is_legal();
}
