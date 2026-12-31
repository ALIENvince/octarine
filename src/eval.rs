use crate::attacks::passed_mask;
use crate::position::Position;
use crate::psqt;
use crate::types::{BitBoard, Color, Piece, Square};

pub type Score = i32;

const PAWN_WEIGHT: Score = 100;
const KNIGHT_WEIGHT: Score = 320;
const BISHOP_WEIGHT: Score = 330;
const ROOK_WEIGHT: Score = 500;
const QUEEN_WEIGHT: Score = 900;
const KING_WEIGHT: Score = 0;

// ALL ARBITRARY VALUES (HAND-PICKED) WILL BE TUNED IN THE FUTURE (TEXEL)

/// Bonus of a passed pawn, by relative rank (0 = first rank, 7 = promotion).
const MG_PASSED: [Score; 8] = [0, 0, 0, 5, 10, 20, 30, 0];
const EG_PASSED: [Score; 8] = [0, 5, 10, 15, 30, 50, 80, 0];

/// Bonus of a pawn defended by another pawn, by relative rank.
const MG_PROTECTED: [Score; 8] = [0, 0, 8, 10, 15, 25, 40, 0];
const EG_PROTECTED: [Score; 8] = [0, 0, 5, 8, 14, 25, 40, 0];

/// Bonus of a pawn with a friendly pawn next to it, by relative rank.
/// Both pawns get it, so a pair counts twice.
const MG_PHALANX: [Score; 8] = [0, 2, 3, 4, 8, 15, 25, 0];
const EG_PHALANX: [Score; 8] = [0, 2, 3, 5, 10, 18, 30, 0];

/// Penalty of each extra pawn on a file.
const MG_DOUBLED: Score = -10;
const EG_DOUBLED: Score = -20;

/// Penalty of a pawn without friendly pawns on the adjacent files.
const MG_ISOLATED: Score = -6;
const EG_ISOLATED: Score = -9;

const MAX_PHASE: i32 = 24;

struct TaperedScore {
    mg: Score,
    eg: Score,
}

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

/// How much material is left: 24 with all the pieces, 0 with kings and pawns only.
///
/// # Panics
///
/// Never in practice: the phase always fits in a `Score`.
#[must_use]
pub fn game_phase(pos: &Position) -> Score {
    let mut res = 0;
    for color in Color::ALL {
        res += 4 * pos.pieces(color, Piece::Queen).count();
        res += 2 * pos.pieces(color, Piece::Rook).count();
        res += pos.pieces(color, Piece::Bishop).count();
        res += pos.pieces(color, Piece::Knight).count();
    }
    let res = Score::try_from(res).expect("phase fits in a Score");
    res.min(MAX_PHASE)
}

fn material(pos: &Position, color: Color) -> TaperedScore {
    let mut mg = 0;
    let mut eg = 0;
    for piece in Piece::ALL {
        let mut bb = pos.pieces(color, piece);
        while let Some(square) = bb.pop_lowest() {
            let bonus = square_bonus(piece, square, color);
            mg += psqt::MG_VALUES[piece as usize] + bonus.mg;
            eg += psqt::EG_VALUES[piece as usize] + bonus.eg;
        }
    }
    TaperedScore { mg, eg }
}

fn passed_pawns(pos: &Position, color: Color) -> TaperedScore {
    let mut bb = pos.pieces(color, Piece::Pawn);
    let mut mg = 0;
    let mut eg = 0;
    while let Some(square) = bb.pop_lowest() {
        if passed_mask(square, color) & pos.pieces(color.opposite(), Piece::Pawn) == BitBoard::EMPTY
        {
            mg += MG_PASSED[square.relative_rank(color) as usize];
            eg += EG_PASSED[square.relative_rank(color) as usize];
        }
    }
    TaperedScore { mg, eg }
}

fn pawn_structure(pos: &Position, color: Color) -> TaperedScore {
    let pawns = pos.pieces(color, Piece::Pawn);
    let mut bb = pawns; // Copy the BitBoard, otherwise pop_lowest empties bb and pawn is
    // always considered isolated
    let mut mg = 0;
    let mut eg = 0;
    while let Some(square) = bb.pop_lowest() {
        let neighbors = BitBoard::adjacent_files(square.file()) & pawns;
        if neighbors == BitBoard::EMPTY {
            mg += MG_ISOLATED;
            eg += EG_ISOLATED;
        }
        let rank = square.relative_rank(color) as usize;
        if neighbors & BitBoard::rank(square.rank()) != BitBoard::EMPTY {
            mg += MG_PHALANX[rank];
            eg += EG_PHALANX[rank];
        }
        let behind = match color {
            Color::White => square.rank() - 1,
            Color::Black => square.rank() + 1,
        };

        if neighbors & BitBoard::rank(behind) != BitBoard::EMPTY {
            mg += MG_PROTECTED[rank];
            eg += EG_PROTECTED[rank];
        }

        let doubled =
            pawns & BitBoard::file(square.file()) & passed_mask(square, color) != BitBoard::EMPTY;
        if doubled {
            mg += MG_DOUBLED;
            eg += EG_DOUBLED;
        }
    }
    TaperedScore { mg, eg }
}

#[must_use]
pub fn evaluate(pos: &Position) -> Score {
    let (own_material, opp_material) = (
        material(pos, pos.side_to_move()),
        material(pos, pos.side_to_move().opposite()),
    );
    let own_passed = passed_pawns(pos, pos.side_to_move());
    let opp_passed = passed_pawns(pos, pos.side_to_move().opposite());

    let own_pawn_struct = pawn_structure(pos, pos.side_to_move());
    let opp_pawn_struct = pawn_structure(pos, pos.side_to_move().opposite());

    let mg = own_material.mg + own_passed.mg + own_pawn_struct.mg
        - opp_material.mg
        - opp_passed.mg
        - opp_pawn_struct.mg;
    let eg = own_material.eg + own_passed.eg + own_pawn_struct.eg
        - opp_material.eg
        - opp_passed.eg
        - opp_pawn_struct.eg;

    let phase = game_phase(pos);
    (mg * phase + eg * (MAX_PHASE - phase)) / MAX_PHASE
}

fn square_bonus(piece: Piece, square: Square, color: Color) -> TaperedScore {
    let rank = match color {
        Color::White => 7 - square.rank(),
        Color::Black => square.rank(),
    };

    let index = usize::from(rank * 8 + square.file());

    match piece {
        Piece::Pawn => TaperedScore {
            mg: psqt::MG_PAWN_TABLE[index],
            eg: psqt::EG_PAWN_TABLE[index],
        },
        Piece::Knight => TaperedScore {
            mg: psqt::MG_KNIGHT_TABLE[index],
            eg: psqt::EG_KNIGHT_TABLE[index],
        },
        Piece::Bishop => TaperedScore {
            mg: psqt::MG_BISHOP_TABLE[index],
            eg: psqt::EG_BISHOP_TABLE[index],
        },
        Piece::Rook => TaperedScore {
            mg: psqt::MG_ROOK_TABLE[index],
            eg: psqt::EG_ROOK_TABLE[index],
        },
        Piece::Queen => TaperedScore {
            mg: psqt::MG_QUEEN_TABLE[index],
            eg: psqt::EG_QUEEN_TABLE[index],
        },
        Piece::King => TaperedScore {
            mg: psqt::MG_KING_TABLE[index],
            eg: psqt::EG_KING_TABLE[index],
        },
    }
}
