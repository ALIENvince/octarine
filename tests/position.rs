//! Tests for the read-only accessors of `Position`: what `movegen` needs.

use octarine::position::Position;
use octarine::types::{BitBoard, CastleSide, Color, Piece, Square};

const STARTPOS: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
/// After 1. e4 Nf6 2. e5 d5: White may capture en passant on d6.
const EN_PASSANT: &str = "rnbqkb1r/ppp1pppp/5n2/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3";

fn pos(fen: &str) -> Position {
    Position::from_fen(fen).unwrap_or_else(|| panic!("rejected {fen:?}"))
}

fn sq(name: &str) -> Square {
    Square::from_square_name(name).expect("valid square name")
}

/// Builds a bitboard from square names, e.g. `bb(&["b1", "g1"])`.
fn bb(names: &[&str]) -> BitBoard {
    let mut board = BitBoard::EMPTY;
    for name in names {
        board.set(sq(name));
    }
    board
}

/// Builds a bitboard holding every square of the given ranks (1 to 8).
fn ranks(numbers: &[u8]) -> BitBoard {
    let mut board = BitBoard::EMPTY;
    for &rank in numbers {
        for file in 0..8 {
            board.set(Square::new(file, rank - 1));
        }
    }
    board
}

// --- side_to_move / en_passant -----------------------------------------------

#[test]
fn side_to_move_follows_the_fen() {
    assert_eq!(pos(STARTPOS).side_to_move(), Color::White);
    assert_eq!(
        pos("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1").side_to_move(),
        Color::Black
    );
}

#[test]
fn en_passant_is_none_without_a_double_push() {
    assert_eq!(pos(STARTPOS).en_passant(), None);
}

#[test]
fn en_passant_gives_the_target_square() {
    assert_eq!(pos(EN_PASSANT).en_passant(), Some(sq("d6")));
}

// --- pieces ------------------------------------------------------------------

#[test]
fn pieces_in_the_start_position() {
    let p = pos(STARTPOS);
    assert_eq!(p.pieces(Color::White, Piece::Pawn), BitBoard::RANK_2);
    assert_eq!(p.pieces(Color::Black, Piece::Pawn), BitBoard::RANK_7);
    assert_eq!(p.pieces(Color::White, Piece::Knight), bb(&["b1", "g1"]));
    assert_eq!(p.pieces(Color::Black, Piece::Bishop), bb(&["c8", "f8"]));
    assert_eq!(p.pieces(Color::White, Piece::Rook), bb(&["a1", "h1"]));
    assert_eq!(p.pieces(Color::Black, Piece::Queen), bb(&["d8"]));
    assert_eq!(p.pieces(Color::White, Piece::King), bb(&["e1"]));
}

/// Every square must tell the same story through `piece_at` and `pieces`.
#[test]
fn pieces_agree_with_piece_at() {
    for fen in [STARTPOS, KIWIPETE, EN_PASSANT] {
        let p = pos(fen);
        for index in 0..64 {
            let s = Square::from_index(index);
            for color in Color::ALL {
                for piece in Piece::ALL {
                    let expected = p.piece_at(s) == Some((color, piece));
                    assert_eq!(
                        p.pieces(color, piece).contains(s),
                        expected,
                        "{color:?} {piece:?} on {} in {fen}",
                        s.name()
                    );
                }
            }
        }
    }
}

// --- occupancy ---------------------------------------------------------------

#[test]
fn occupancy_in_the_start_position() {
    let p = pos(STARTPOS);
    assert_eq!(p.occupied_by(Color::White), ranks(&[1, 2]));
    assert_eq!(p.occupied_by(Color::Black), ranks(&[7, 8]));
    assert_eq!(p.occupied(), ranks(&[1, 2, 7, 8]));
    assert_eq!(p.empty_squares(), ranks(&[3, 4, 5, 6]));
}

/// The derived accessors must be consistent with the primitive one.
#[test]
fn occupancy_accessors_are_consistent() {
    for fen in [STARTPOS, KIWIPETE, EN_PASSANT] {
        let p = pos(fen);
        for color in Color::ALL {
            let mut union = BitBoard::EMPTY;
            for piece in Piece::ALL {
                union = union | p.pieces(color, piece);
            }
            assert_eq!(p.occupied_by(color), union, "{color:?} in {fen}");
        }
        assert_eq!(
            p.occupied(),
            p.occupied_by(Color::White) | p.occupied_by(Color::Black),
            "{fen}"
        );
        assert_eq!(p.empty_squares(), !p.occupied(), "{fen}");
        assert_eq!(
            p.occupied_by(Color::White) & p.occupied_by(Color::Black),
            BitBoard::EMPTY,
            "a square holds two colors in {fen}"
        );
    }
}

// --- can_castle --------------------------------------------------------------

/// All 16 combinations of rights: each letter turns on its own right only.
#[test]
fn can_castle_matches_the_fen_field() {
    let rights = [
        ('K', Color::White, CastleSide::King),
        ('Q', Color::White, CastleSide::Queen),
        ('k', Color::Black, CastleSide::King),
        ('q', Color::Black, CastleSide::Queen),
    ];
    for subset in 0..16 {
        let mut field: String = (0..4)
            .filter(|i| subset & (1 << i) != 0)
            .map(|i| rights[i].0)
            .collect();
        if field.is_empty() {
            field.push('-');
        }
        let p = pos(&format!("r3k2r/8/8/8/8/8/8/R3K2R w {field} - 0 1"));
        for (letter, color, side) in rights {
            assert_eq!(
                p.can_castle(color, side),
                field.contains(letter),
                "{color:?} {side:?} with rights {field}"
            );
        }
    }
}
