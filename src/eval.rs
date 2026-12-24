use crate::position::Position;
use crate::types::{Color, Piece};

const PAWN_WEIGHT: i32 = 100;
const KNIGHT_WEIGHT: i32 = 320;
const BISHOP_WEIGHT: i32 = 330;
const ROOK_WEIGHT: i32 = 500;
const QUEEN_WEIGHT: i32 = 900;
const KING_WEIGHT: i32 = 0;

fn piece_value(piece: Piece) -> i32 {
    match piece {
        Piece::Pawn => PAWN_WEIGHT,
        Piece::Knight => KNIGHT_WEIGHT,
        Piece::Bishop => BISHOP_WEIGHT,
        Piece::Rook => ROOK_WEIGHT,
        Piece::Queen => QUEEN_WEIGHT,
        Piece::King => KING_WEIGHT,
    }
}

fn material(pos: &Position, color: Color) -> i32 {
    let mut res = 0;
    for piece in Piece::ALL {
        res += piece_value(piece) * pos.pieces(color, piece).count().cast_signed();
    }
    res
}

#[must_use]
pub fn evaluate(pos: &Position) -> i32 {
    material(pos, pos.side_to_move()) - material(pos, pos.side_to_move().opposite())
}
