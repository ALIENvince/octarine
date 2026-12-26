use crate::position::Position;
use crate::psqt;
use crate::types::{Color, Piece, Square};

pub type Score = i32;

const PAWN_WEIGHT: Score = 100;
const KNIGHT_WEIGHT: Score = 320;
const BISHOP_WEIGHT: Score = 330;
const ROOK_WEIGHT: Score = 500;
const QUEEN_WEIGHT: Score = 900;
const KING_WEIGHT: Score = 0;

pub(crate) fn piece_value(piece: Piece) -> Score {
    match piece {
        Piece::Pawn => PAWN_WEIGHT,
        Piece::Knight => KNIGHT_WEIGHT,
        Piece::Bishop => BISHOP_WEIGHT,
        Piece::Rook => ROOK_WEIGHT,
        Piece::Queen => QUEEN_WEIGHT,
        Piece::King => KING_WEIGHT,
    }
}

fn material(pos: &Position, color: Color) -> Score {
    let mut res = 0;
    for piece in Piece::ALL {
        let mut bb = pos.pieces(color, piece);
        while let Some(square) = bb.pop_lowest() {
            res += piece_value(piece) + square_bonus(piece, square, color);
        }
    }
    res
}

#[must_use]
pub fn evaluate(pos: &Position) -> Score {
    material(pos, pos.side_to_move()) - material(pos, pos.side_to_move().opposite())
}

fn square_bonus(piece: Piece, square: Square, color: Color) -> Score {
    let rank = match color {
        Color::White => 7 - square.rank(),
        Color::Black => square.rank(),
    };

    let index = usize::from(rank * 8 + square.file());

    match piece {
        Piece::Pawn => psqt::PAWN_TABLE[index],
        Piece::Knight => psqt::KNIGHT_TABLE[index],
        Piece::Bishop => psqt::BISHOP_TABLE[index],
        Piece::Rook => psqt::ROOK_TABLE[index],
        Piece::Queen => psqt::QUEEN_TABLE[index],
        Piece::King => psqt::KING_TABLE[index],
    }
}
