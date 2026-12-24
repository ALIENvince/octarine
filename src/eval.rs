use crate::position::Position;
use crate::types::{Color, Piece};

pub type Score = i32;

const PAWN_WEIGHT: Score = 100;
const KNIGHT_WEIGHT: Score = 320;
const BISHOP_WEIGHT: Score = 330;
const ROOK_WEIGHT: Score = 500;
const QUEEN_WEIGHT: Score = 900;
const KING_WEIGHT: Score = 0;

fn piece_value(piece: Piece) -> Score {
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
        res += piece_value(piece) * pos.pieces(color, piece).count().cast_signed();
    }
    res
}

#[must_use]
pub fn evaluate(pos: &Position) -> Score {
    material(pos, pos.side_to_move()) - material(pos, pos.side_to_move().opposite())
}
