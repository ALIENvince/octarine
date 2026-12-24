//! Round-trip tests: FEN -> `Position` -> FEN must give back the same text.

use octarine::position::Position;
use octarine::types::Square;

/// Parses `fen`, encodes it again and checks that nothing changed.
fn assert_round_trip(fen: &str) {
    let pos = Position::from_fen(fen).unwrap_or_else(|| panic!("rejected {fen:?}"));
    assert_eq!(Position::to_fen(&pos), fen);
}

#[test]
fn round_trip_perft_positions() {
    // Same positions as tests/perft.rs.
    for fen in [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
        "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
    ] {
        assert_round_trip(fen);
    }
}

#[test]
fn round_trip_black_to_move_with_en_passant() {
    assert_round_trip("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1");
}

#[test]
fn round_trip_empty_squares_around_pieces() {
    // Leading, middle and trailing runs: the counter must restart after a piece.
    assert_round_trip("2P3k1/p7/7p/1p1p1p1p/8/8/8/K7 w - - 0 1");
}

#[test]
fn round_trip_every_castling_combination() {
    for rights in [
        "-", "K", "Q", "KQ", "k", "Kk", "Qk", "KQk", "q", "Kq", "Qq", "KQq", "kq", "Kkq", "Qkq",
        "KQkq",
    ] {
        assert_round_trip(&format!("r3k2r/8/8/8/8/8/8/R3K2R w {rights} - 0 1"));
    }
}

#[test]
fn round_trip_large_counters() {
    assert_round_trip("8/8/8/8/8/8/8/K1k5 b - - 99 250");
}

#[test]
fn square_name_is_the_inverse_of_from_square_name() {
    for index in 0..64 {
        let square = Square::from_index(index);
        assert_eq!(Square::from_square_name(&square.name()), Some(square));
    }
    assert_eq!(Square::from_index(20).name(), "e3");
}
