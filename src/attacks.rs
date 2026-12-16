use crate::types::{BitBoard, Square};
// Knight jumps
// tuple (file, rank)
const FIRST: (i8, i8) = (1, 2); // 1 o'clock
const SECOND: (i8, i8) = (2, 1); // 2 o'clock
const THIRD: (i8, i8) = (2, -1); // 4 o'clock
const FOURTH: (i8, i8) = (1, -2); // 5 o'clock
const FIFTH: (i8, i8) = (-1, -2); // 7 o'clock
const SIXTH: (i8, i8) = (-2, -1); // 8 o'clock
const SEVENTH: (i8, i8) = (-2, 1); // 10 o'clock
const EIGHTH: (i8, i8) = (-1, 2); // 11 o'clock

const KNIGHT_JUMPS: [(i8, i8); 8] = [FIRST, SECOND, THIRD, FOURTH, FIFTH, SIXTH, SEVENTH, EIGHTH];

#[must_use]
pub fn is_on_board(file: i8, rank: i8) -> bool {
    (0..8).contains(&file) && (0..8).contains(&rank)
}

#[must_use]
pub fn knight_attacks(square: Square) -> BitBoard {
    let mut bb = BitBoard::EMPTY;
    for (file, rank) in KNIGHT_JUMPS {
        let calc_file: i8 = square.file().cast_signed() + file;
        let calc_rank: i8 = square.rank().cast_signed() + rank;
        if is_on_board(calc_file, calc_rank) {
            bb.set(Square::new(
                calc_file.cast_unsigned(),
                calc_rank.cast_unsigned(),
            ));
        }
    }
    bb
}
