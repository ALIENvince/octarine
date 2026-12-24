//! Tests for `Position::make_move`.
//!
//! Each test plays one move and compares the FEN fields it is about.

use octarine::moves::{Move, MoveKind};
use octarine::position::Position;
use octarine::types::{BitBoard, CastleSide, Color, Piece, Square};

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

fn sq(name: &str) -> Square {
    Square::from_square_name(name).expect("valid square name")
}

fn play(fen: &str, from: &str, to: &str, kind: MoveKind) -> Position {
    let pos = Position::from_fen(fen).expect("valid FEN");
    pos.make_move(Move {
        from: sq(from),
        to: sq(to),
        kind,
    })
}

/// `expected` is "placement side en-passant", e.g. `"8/8/8/8/8/8/8/K1k5 b -"`.
fn check(pos: &Position, expected: &str) {
    let fen = Position::to_fen(pos);
    let fields: Vec<&str> = fen.split(' ').collect();
    let found = format!("{} {} {}", fields[0], fields[1], fields[3]);
    assert_eq!(found, expected);
}

#[test]
fn quiet_move_moves_the_piece_and_passes_the_turn() {
    let next = play(START, "g1", "f3", MoveKind::Normal);
    check(&next, "rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R b -");
}

#[test]
fn black_move_gives_the_turn_back_to_white() {
    let next = play(
        "4k3/8/8/8/8/8/8/4K3 b - - 0 1",
        "e8",
        "d7",
        MoveKind::Normal,
    );
    check(&next, "8/3k4/8/8/8/8/8/4K3 w -");
}

#[test]
fn capture_removes_the_enemy_piece() {
    let fen = "4k3/8/8/3b4/8/4N3/8/4K3 w - - 0 1";
    let next = play(fen, "e3", "d5", MoveKind::Normal);
    check(&next, "4k3/8/8/3N4/8/8/8/4K3 b -");
    // `piece_at` stops at the first match: check the whole side to catch a leftover.
    let mut king_only = BitBoard::EMPTY;
    king_only.set(sq("e8"));
    assert_eq!(next.occupied_by(Color::Black), king_only);
}

#[test]
fn capture_between_pieces_of_the_same_kind() {
    let fen = "4k3/8/8/3n4/8/4N3/8/4K3 b - - 0 1";
    let next = play(fen, "d5", "e3", MoveKind::Normal);
    check(&next, "4k3/8/8/8/8/4n3/8/4K3 w -");
}

#[test]
fn white_double_push_sets_the_en_passant_square() {
    let next = play(START, "e2", "e4", MoveKind::Double);
    check(&next, "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b e3");
}

#[test]
fn black_double_push_sets_the_en_passant_square() {
    let fen = "4k3/3p4/8/8/8/8/8/4K3 b - - 0 1";
    let next = play(fen, "d7", "d5", MoveKind::Double);
    check(&next, "4k3/8/8/3p4/8/8/8/4K3 w d6");
}

#[test]
fn any_other_move_clears_the_en_passant_square() {
    let fen = "4k3/8/8/8/4P3/8/8/4K3 b - e3 0 1";
    let next = play(fen, "e8", "e7", MoveKind::Normal);
    check(&next, "8/4k3/8/8/4P3/8/8/4K3 w -");
}

#[test]
fn original_position_is_untouched() {
    let pos = Position::from_fen(START).expect("valid FEN");
    let _ = pos.make_move(Move {
        from: sq("e2"),
        to: sq("e4"),
        kind: MoveKind::Double,
    });
    assert_eq!(Position::to_fen(&pos), START);
}

#[test]
#[should_panic(expected = "no piece")]
fn moving_from_an_empty_square_panics() {
    let _ = play(START, "e4", "e5", MoveKind::Normal);
}

#[test]
fn white_en_passant_removes_the_pawn_behind_the_target() {
    let fen = "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1";
    let next = play(fen, "e5", "d6", MoveKind::EnPassant);
    check(&next, "4k3/8/3P4/8/8/8/8/4K3 b -");
}

#[test]
fn black_en_passant_removes_the_pawn_behind_the_target() {
    let fen = "4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1";
    let next = play(fen, "d4", "e3", MoveKind::EnPassant);
    check(&next, "4k3/8/8/8/8/4p3/8/4K3 w -");
}

#[test]
fn en_passant_leaves_the_other_pawns_alone() {
    let fen = "4k3/3p4/8/2ppP3/8/8/3P4/4K3 w - d6 0 1";
    let next = play(fen, "e5", "d6", MoveKind::EnPassant);
    check(&next, "4k3/3p4/3P4/2p5/8/8/3P4/4K3 b -");
}

#[test]
fn promotion_replaces_the_pawn_with_the_chosen_piece() {
    for (piece, letter) in [
        (Piece::Knight, 'N'),
        (Piece::Bishop, 'B'),
        (Piece::Rook, 'R'),
        (Piece::Queen, 'Q'),
    ] {
        let fen = "8/P3k3/8/8/8/8/8/4K3 w - - 0 1";
        let next = play(fen, "a7", "a8", MoveKind::Promotion(piece));
        check(&next, &format!("{letter}7/4k3/8/8/8/8/8/4K3 b -"));
        assert_eq!(next.pieces(Color::White, Piece::Pawn), BitBoard::EMPTY);
    }
}

#[test]
fn black_promotion_with_capture_removes_the_enemy_piece() {
    let fen = "4k3/8/8/8/8/8/p7/1N2K3 b - - 0 1";
    let next = play(fen, "a2", "b1", MoveKind::Promotion(Piece::Queen));
    check(&next, "4k3/8/8/8/8/8/8/1q2K3 w -");
    assert_eq!(next.pieces(Color::Black, Piece::Pawn), BitBoard::EMPTY);
    assert_eq!(next.pieces(Color::White, Piece::Knight), BitBoard::EMPTY);
}

#[test]
fn white_castling_moves_the_king_and_the_right_rook() {
    let fen = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";
    let next = play(fen, "e1", "g1", MoveKind::Castle(CastleSide::King));
    check(&next, "r3k2r/8/8/8/8/8/8/R4RK1 b -");
    let next = play(fen, "e1", "c1", MoveKind::Castle(CastleSide::Queen));
    check(&next, "r3k2r/8/8/8/8/8/8/2KR3R b -");
}

#[test]
fn black_castling_moves_the_king_and_the_right_rook() {
    let fen = "r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1";
    let next = play(fen, "e8", "g8", MoveKind::Castle(CastleSide::King));
    check(&next, "r4rk1/8/8/8/8/8/8/R3K2R w -");
    let next = play(fen, "e8", "c8", MoveKind::Castle(CastleSide::Queen));
    check(&next, "2kr3r/8/8/8/8/8/8/R3K2R w -");
}

// --- castling rights ----------------------------------------------------------

/// Plays a `Normal` move and checks the castling field of the FEN.
fn check_rights(fen: &str, from: &str, to: &str, expected: &str) {
    let next = play(fen, from, to, MoveKind::Normal);
    let found = Position::to_fen(&next);
    let rights = found.split(' ').nth(2).expect("castling field");
    assert_eq!(rights, expected, "after {from}{to} in {fen}");
}

const WHITE_TO_PLAY: &str = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";
const BLACK_TO_PLAY: &str = "r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1";

#[test]
fn king_move_loses_both_rights() {
    check_rights(WHITE_TO_PLAY, "e1", "e2", "kq");
    check_rights(BLACK_TO_PLAY, "e8", "e7", "KQ");
}

#[test]
fn rook_move_loses_only_its_side() {
    check_rights(WHITE_TO_PLAY, "h1", "h2", "Qkq");
    check_rights(WHITE_TO_PLAY, "a1", "a2", "Kkq");
    check_rights(BLACK_TO_PLAY, "h8", "h7", "KQq");
    check_rights(BLACK_TO_PLAY, "a8", "a7", "KQk");
}

#[test]
fn captured_rook_loses_the_right_of_its_owner() {
    let fen = "r3k2r/8/8/8/3B4/8/8/R3K2R w KQkq - 0 1";
    check_rights(fen, "d4", "h8", "KQq");
    let fen = "r3k2r/8/8/8/3b4/8/8/R3K2R b KQkq - 0 1";
    check_rights(fen, "d4", "a1", "Kkq");
}

#[test]
fn rook_takes_rook_loses_a_right_on_each_side() {
    check_rights(WHITE_TO_PLAY, "h1", "h8", "Qq");
    check_rights(BLACK_TO_PLAY, "a8", "a1", "Kk");
}

#[test]
fn other_moves_keep_every_right() {
    check_rights(START, "g1", "f3", "KQkq");
}

#[test]
fn lost_rights_never_come_back() {
    // The rook goes back to h1: the right stays lost.
    let fen = "r3k2r/8/8/8/8/8/7R/R3K3 w Qkq - 0 1";
    check_rights(fen, "h2", "h1", "Qkq");
}

#[test]
fn castling_loses_both_rights() {
    let next = play(
        WHITE_TO_PLAY,
        "e1",
        "g1",
        MoveKind::Castle(CastleSide::King),
    );
    for side in [CastleSide::King, CastleSide::Queen] {
        assert!(!next.can_castle(Color::White, side));
        assert!(next.can_castle(Color::Black, side));
    }
}

#[test]
fn promotion_capturing_a_rook_loses_its_right() {
    let fen = "r3k2r/6P1/8/8/8/8/8/4K3 w kq - 0 1";
    let next = play(fen, "g7", "h8", MoveKind::Promotion(Piece::Queen));
    assert!(!next.can_castle(Color::Black, CastleSide::King));
    assert!(next.can_castle(Color::Black, CastleSide::Queen));
}

// --- move counters --------------------------------------------------------------

/// Plays a move and checks the last two FEN fields: "halfmove fullmove".
fn check_counters(fen: &str, from: &str, to: &str, kind: MoveKind, expected: &str) {
    let found = Position::to_fen(&play(fen, from, to, kind));
    let fields: Vec<&str> = found.split(' ').collect();
    let counters = format!("{} {}", fields[4], fields[5]);
    assert_eq!(counters, expected, "after {from}{to} in {fen}");
}

#[test]
fn quiet_move_increments_the_halfmove_clock() {
    let fen = "4k3/8/8/8/8/8/8/4K3 w - - 7 20";
    check_counters(fen, "e1", "e2", MoveKind::Normal, "8 20");
}

#[test]
fn capture_resets_the_halfmove_clock() {
    let fen = "4k3/8/8/3b4/8/4N3/8/4K3 w - - 7 20";
    check_counters(fen, "e3", "d5", MoveKind::Normal, "0 20");
}

#[test]
fn every_kind_of_pawn_move_resets_the_halfmove_clock() {
    let fen = "4k3/P7/8/2pP4/8/8/4P3/4K3 w - c6 7 20";
    check_counters(fen, "e2", "e3", MoveKind::Normal, "0 20");
    check_counters(fen, "e2", "e4", MoveKind::Double, "0 20");
    check_counters(fen, "d5", "c6", MoveKind::EnPassant, "0 20");
    let queen = MoveKind::Promotion(Piece::Queen);
    check_counters(fen, "a7", "a8", queen, "0 20");
}

#[test]
fn castling_increments_the_halfmove_clock() {
    let fen = "4k3/8/8/8/8/8/8/4K2R w K - 7 20";
    let castle = MoveKind::Castle(CastleSide::King);
    check_counters(fen, "e1", "g1", castle, "8 20");
}

#[test]
fn black_move_increments_the_fullmove_number() {
    let fen = "4k3/4p3/8/8/8/8/8/4K3 b - - 7 20";
    check_counters(fen, "e8", "d7", MoveKind::Normal, "8 21");
    check_counters(fen, "e7", "e6", MoveKind::Normal, "0 21");
}
