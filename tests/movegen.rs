//! Tests for `generate_moves`.
//!
//! Most look at the moves leaving one square; the last ones count every move
//! of a whole position.

use octarine::movegen::generate_moves;
use octarine::moves::{Move, MoveKind};
use octarine::position::Position;
use octarine::types::{CastleSide, Piece, Square};

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const START_BLACK: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1";

fn sq(name: &str) -> Square {
    Square::from_square_name(name).expect("valid square name")
}

/// Checks that the moves leaving `from` are exactly `expected`, in any order.
fn check_moves_from(fen: &str, from: &str, expected: &[(&str, MoveKind)]) {
    let pos = Position::from_fen(fen).expect("valid FEN");
    let from = sq(from);
    let found: Vec<Move> = generate_moves(&pos)
        .into_iter()
        .filter(|m| m.from == from)
        .collect();

    assert_eq!(found.len(), expected.len(), "found {found:?}");
    for &(to, kind) in expected {
        let to = sq(to);
        let wanted = Move { from, to, kind };
        assert!(found.contains(&wanted), "missing {wanted:?} in {found:?}");
    }
}

#[test]
fn white_pawn_pushes_one_or_two_squares() {
    let expected = [("e3", MoveKind::Normal), ("e4", MoveKind::Double)];
    check_moves_from(START, "e2", &expected);
}

#[test]
fn black_pawn_pushes_one_or_two_squares() {
    let expected = [("e6", MoveKind::Normal), ("e5", MoveKind::Double)];
    check_moves_from(START_BLACK, "e7", &expected);
}

#[test]
fn pawn_off_its_starting_rank_pushes_one_square() {
    let fen = "4k3/8/8/8/8/4P3/8/4K3 w - - 0 1";
    check_moves_from(fen, "e3", &[("e4", MoveKind::Normal)]);
}

#[test]
fn blocked_pawn_does_not_push() {
    let fen = "4k3/8/8/8/8/4n3/4P3/4K3 w - - 0 1";
    check_moves_from(fen, "e2", &[]);
}

#[test]
fn piece_on_the_fourth_rank_only_blocks_the_double_push() {
    let fen = "4k3/8/8/8/4n3/8/4P3/4K3 w - - 0 1";
    check_moves_from(fen, "e2", &[("e3", MoveKind::Normal)]);
}

#[test]
fn only_the_side_to_move_plays() {
    check_moves_from(START, "e7", &[]);
    check_moves_from(START_BLACK, "e2", &[]);
}

// --- captures ----------------------------------------------------------------

#[test]
fn white_pawn_captures_on_both_sides() {
    let fen = "4k3/8/8/3n1n2/4P3/8/8/4K3 w - - 0 1";
    let expected = [
        ("e5", MoveKind::Normal),
        ("d5", MoveKind::Normal),
        ("f5", MoveKind::Normal),
    ];
    check_moves_from(fen, "e4", &expected);
}

#[test]
fn black_pawn_captures_on_both_sides() {
    let fen = "4k3/8/8/4p3/3N1N2/8/8/4K3 b - - 0 1";
    let expected = [
        ("e4", MoveKind::Normal),
        ("d4", MoveKind::Normal),
        ("f4", MoveKind::Normal),
    ];
    check_moves_from(fen, "e5", &expected);
}

#[test]
fn pawn_does_not_capture_its_own_pieces() {
    let fen = "4k3/8/8/3N1N2/4P3/8/8/4K3 w - - 0 1";
    check_moves_from(fen, "e4", &[("e5", MoveKind::Normal)]);
}

#[test]
fn blocked_pawn_still_captures() {
    let fen = "4k3/8/8/3nn3/4P3/8/8/4K3 w - - 0 1";
    check_moves_from(fen, "e4", &[("d5", MoveKind::Normal)]);
}

#[test]
fn edge_pawns_capture_on_one_side_without_wrapping() {
    let fen = "4k3/8/8/nn4nn/P6P/8/8/4K3 w - - 0 1";
    check_moves_from(fen, "a4", &[("b5", MoveKind::Normal)]);
    check_moves_from(fen, "h4", &[("g5", MoveKind::Normal)]);
}

// --- promotions --------------------------------------------------------------

/// The four promotion moves landing on `to`.
fn promotions(to: &str) -> [(&str, MoveKind); 4] {
    [Piece::Knight, Piece::Bishop, Piece::Rook, Piece::Queen]
        .map(|piece| (to, MoveKind::Promotion(piece)))
}

#[test]
fn white_pawn_promotes_on_the_last_rank() {
    let fen = "8/4P3/8/8/8/k7/8/4K3 w - - 0 1";
    check_moves_from(fen, "e7", &promotions("e8"));
}

#[test]
fn black_pawn_promotes_on_the_last_rank() {
    let fen = "4k3/8/K7/8/8/8/4p3/8 b - - 0 1";
    check_moves_from(fen, "e2", &promotions("e1"));
}

#[test]
fn pawn_promotes_by_pushing_and_by_capturing() {
    let fen = "3n1n2/4P3/8/8/8/k7/8/4K3 w - - 0 1";
    let expected = [promotions("d8"), promotions("e8"), promotions("f8")].concat();
    check_moves_from(fen, "e7", &expected);
}

#[test]
fn blocked_pawn_on_the_seventh_rank_does_not_promote() {
    let fen = "4n3/4P3/8/8/8/k7/8/4K3 w - - 0 1";
    check_moves_from(fen, "e7", &[]);
}

// --- en passant --------------------------------------------------------------

#[test]
fn white_pawn_captures_en_passant_to_the_west() {
    let fen = "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1";
    let expected = [("e6", MoveKind::Normal), ("d6", MoveKind::EnPassant)];
    check_moves_from(fen, "e5", &expected);
}

#[test]
fn white_pawn_captures_en_passant_to_the_east() {
    let fen = "4k3/8/8/4Pp2/8/8/8/4K3 w - f6 0 1";
    let expected = [("e6", MoveKind::Normal), ("f6", MoveKind::EnPassant)];
    check_moves_from(fen, "e5", &expected);
}

#[test]
fn black_pawn_captures_en_passant() {
    let fen = "4k3/8/8/8/3Pp3/8/8/4K3 b - d3 0 1";
    let expected = [("e3", MoveKind::Normal), ("d3", MoveKind::EnPassant)];
    check_moves_from(fen, "e4", &expected);
}

#[test]
fn two_pawns_can_capture_the_same_pawn_en_passant() {
    let fen = "4k3/8/8/2PpP3/8/8/8/4K3 w - d6 0 1";
    let west_pawn = [("c6", MoveKind::Normal), ("d6", MoveKind::EnPassant)];
    let east_pawn = [("e6", MoveKind::Normal), ("d6", MoveKind::EnPassant)];
    check_moves_from(fen, "c5", &west_pawn);
    check_moves_from(fen, "e5", &east_pawn);
}

#[test]
fn no_en_passant_without_a_target_square() {
    let fen = "4k3/8/8/3pP3/8/8/8/4K3 w - - 0 1";
    check_moves_from(fen, "e5", &[("e6", MoveKind::Normal)]);
}

// --- knights -----------------------------------------------------------------

/// Pairs every destination square with `MoveKind::Normal`.
fn normal<'a>(squares: &[&'a str]) -> Vec<(&'a str, MoveKind)> {
    squares.iter().map(|&to| (to, MoveKind::Normal)).collect()
}

#[test]
fn knights_in_the_start_position() {
    check_moves_from(START, "b1", &normal(&["a3", "c3"]));
    check_moves_from(START, "g1", &normal(&["f3", "h3"]));
    check_moves_from(START_BLACK, "b8", &normal(&["a6", "c6"]));
    check_moves_from(START_BLACK, "g8", &normal(&["f6", "h6"]));
}

#[test]
fn knight_in_the_center_reaches_eight_squares() {
    let fen = "4k3/8/8/8/4N3/8/8/K7 w - - 0 1";
    let expected = normal(&["f6", "g5", "g3", "f2", "d2", "c3", "c5", "d6"]);
    check_moves_from(fen, "e4", &expected);
}

#[test]
fn knight_captures_enemies_but_not_its_own_pieces() {
    let fen = "4k3/8/8/8/8/1p6/2P5/N3K3 w - - 0 1";
    check_moves_from(fen, "a1", &normal(&["b3"]));
}

// --- king --------------------------------------------------------------------

#[test]
fn king_in_the_center_reaches_eight_squares() {
    let fen = "k7/8/8/8/4K3/8/8/8 w - - 0 1";
    let expected = normal(&["e5", "f5", "f4", "f3", "e3", "d3", "d4", "d5"]);
    check_moves_from(fen, "e4", &expected);
}

#[test]
fn king_in_the_corner_does_not_wrap() {
    let fen = "k7/8/8/8/8/8/8/7K w - - 0 1";
    check_moves_from(fen, "h1", &normal(&["g1", "g2", "h2"]));
}

#[test]
fn king_captures_enemies_but_not_its_own_pieces() {
    let fen = "K7/8/8/8/8/8/6p1/6Nk b - - 0 1";
    check_moves_from(fen, "h1", &normal(&["g1", "h2"]));
}

// --- sliders -----------------------------------------------------------------

#[test]
fn rook_stops_before_its_own_piece_and_on_an_enemy() {
    let fen = "4k3/8/3P4/8/3R1n2/8/8/7K w - - 0 1";
    let expected = normal(&["d5", "e4", "f4", "d3", "d2", "d1", "c4", "b4", "a4"]);
    check_moves_from(fen, "d4", &expected);
}

#[test]
fn bishop_stops_before_its_own_piece_and_on_an_enemy() {
    let fen = "4k3/8/1n3P2/8/3B4/8/8/7K w - - 0 1";
    let expected = normal(&["e5", "c5", "b6", "e3", "f2", "g1", "c3", "b2", "a1"]);
    check_moves_from(fen, "d4", &expected);
}

#[test]
fn black_queen_moves_like_a_rook_and_a_bishop() {
    let fen = "4k3/8/1N1p1p2/8/3q1N2/8/8/7K b - - 0 1";
    let expected = normal(&[
        "d5", "e4", "f4", "d3", "d2", "d1", "c4", "b4", "a4", // rook part
        "e5", "c5", "b6", "e3", "f2", "g1", "c3", "b2", "a1", // bishop part
    ]);
    check_moves_from(fen, "d4", &expected);
}

// --- castling ----------------------------------------------------------------

/// Checks that the castling moves are exactly `expected`, as (from, to) pairs.
fn check_castles(fen: &str, expected: &[(&str, &str)]) {
    let pos = Position::from_fen(fen).expect("valid FEN");
    let found: Vec<(String, String)> = generate_moves(&pos)
        .into_iter()
        .filter_map(|m| {
            let MoveKind::Castle(side) = m.kind else {
                return None;
            };
            let expected_file = match side {
                CastleSide::King => 6,
                CastleSide::Queen => 2,
            };
            assert_eq!(m.to.file(), expected_file, "side and target disagree");
            Some((m.from.name(), m.to.name()))
        })
        .collect();

    assert_eq!(found.len(), expected.len(), "found {found:?} in {fen}");
    for &(from, to) in expected {
        let wanted = (from.to_string(), to.to_string());
        assert!(found.contains(&wanted), "missing {wanted:?} in {fen}");
    }
}

#[test]
fn white_castles_kingside() {
    check_castles("4k3/8/8/8/8/8/8/4K2R w K - 0 1", &[("e1", "g1")]);
}

#[test]
fn white_kingside_needs_the_right() {
    check_castles("4k3/8/8/8/8/8/8/4K2R w - - 0 1", &[]);
}

#[test]
fn white_kingside_needs_empty_squares() {
    // Own piece, then enemy piece, on f1 then g1. The enemy knights attack
    // none of e1, f1, g1.
    for rank in ["4KB1R", "4K1NR", "4Kn1R", "4K1nR"] {
        let fen = format!("4k3/8/8/8/8/8/8/{rank} w K - 0 1");
        check_castles(&fen, &[]);
    }
}

#[test]
fn white_kingside_needs_safe_king_squares() {
    // A black rook on the e, f or g file: in check, crossing, landing.
    for rank in ["4r3", "5r2", "6r1"] {
        let fen = format!("k7/8/8/{rank}/8/8/8/4K2R w K - 0 1");
        check_castles(&fen, &[]);
    }
}

#[test]
fn white_kingside_allows_an_attacked_rook() {
    check_castles("k7/8/8/7r/8/8/8/4K2R w K - 0 1", &[("e1", "g1")]);
}

#[test]
fn black_castles_kingside() {
    check_castles("4k2r/8/8/8/8/8/8/4K3 b k - 0 1", &[("e8", "g8")]);
}

#[test]
fn black_kingside_needs_the_right() {
    // White still has its right: it must not be used for Black.
    check_castles("4k2r/8/8/8/8/8/8/4K2R b K - 0 1", &[]);
}

#[test]
fn black_kingside_needs_empty_squares() {
    for rank in ["4kb1r", "4k1nr", "4kN1r", "4k1Nr"] {
        let fen = format!("{rank}/8/8/8/8/8/8/4K3 b k - 0 1");
        check_castles(&fen, &[]);
    }
}

#[test]
fn black_kingside_needs_safe_king_squares() {
    for rank in ["4R3", "5R2", "6R1"] {
        let fen = format!("4k2r/8/8/8/{rank}/8/8/K7 b k - 0 1");
        check_castles(&fen, &[]);
    }
}

#[test]
fn only_the_side_to_move_castles() {
    let board = "4k2r/8/8/8/8/8/8/4K2R";
    check_castles(&format!("{board} w Kk - 0 1"), &[("e1", "g1")]);
    check_castles(&format!("{board} b Kk - 0 1"), &[("e8", "g8")]);
}

#[test]
fn both_colors_castle_queenside() {
    check_castles("4k3/8/8/8/8/8/8/R3K3 w Q - 0 1", &[("e1", "c1")]);
    check_castles("r3k3/8/8/8/8/8/8/4K3 b q - 0 1", &[("e8", "c8")]);
}

#[test]
fn queenside_needs_the_right() {
    // Only the other rights are left.
    check_castles("4k3/8/8/8/8/8/8/R3K3 w kq - 0 1", &[]);
    check_castles("r3k3/8/8/8/8/8/8/4K3 b KQ - 0 1", &[]);
}

#[test]
fn queenside_needs_three_empty_squares() {
    for rank in ["RN2K3", "R1B1K3", "R2QK3"] {
        let fen = format!("4k3/8/8/8/8/8/8/{rank} w Q - 0 1");
        check_castles(&fen, &[]);
    }
}

#[test]
fn queenside_needs_safe_king_squares() {
    // A black rook on the c, d or e file: landing, crossing, in check.
    for rank in ["2r5", "3r4", "4r3"] {
        let fen = format!("7k/8/8/{rank}/8/8/8/R3K3 w Q - 0 1");
        check_castles(&fen, &[]);
    }
}

/// The king never steps on b1: an attack there does not matter.
#[test]
fn queenside_allows_an_attacked_b_file() {
    let fen = "7k/8/8/1r6/8/8/8/R3K3 w Q - 0 1";
    check_castles(fen, &[("e1", "c1")]);
}

/// One side being impossible must not prevent the other one.
#[test]
fn sides_are_independent() {
    let both = [("e1", "g1"), ("e1", "c1")];
    check_castles("4k3/8/8/8/8/8/8/R3K2R w KQ - 0 1", &both);
    check_castles("4k3/8/8/8/8/8/8/R3KB1R w KQ - 0 1", &[("e1", "c1")]);
    check_castles("4k3/8/8/8/8/8/8/RN2K2R w KQ - 0 1", &[("e1", "g1")]);
}

// --- whole position ----------------------------------------------------------

/// Sliders are all blocked here, so this already matches perft(1).
#[test]
fn start_position_has_twenty_moves() {
    for fen in [START, START_BLACK] {
        let pos = Position::from_fen(fen).expect("valid FEN");
        assert_eq!(generate_moves(&pos).len(), 20, "in {fen}");
    }
}

/// chessprogramming.org position 6: no castling, and no pseudo-legal move
/// leaves the king in check, so the total matches perft(1).
#[test]
fn position_6_has_forty_six_moves() {
    let fen = "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10";
    let pos = Position::from_fen(fen).expect("valid FEN");
    assert_eq!(generate_moves(&pos).len(), 46);
}

/// Kiwipete: both castles are possible, and every pseudo-legal move is legal,
/// so the total matches perft(1).
#[test]
fn kiwipete_has_forty_eight_moves() {
    let fen = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    let pos = Position::from_fen(fen).expect("valid FEN");
    assert_eq!(generate_moves(&pos).len(), 48);
}
