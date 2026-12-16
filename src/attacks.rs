use crate::types::{BitBoard, Square};

// Knight jumps, clockwise: (file, rank)
const KNIGHT_JUMPS: [(i8, i8); 8] = [
    (1, 2),   // 1 o'clock
    (2, 1),   // 2 o'clock
    (2, -1),  // 4 o'clock
    (1, -2),  // 5 o'clock
    (-1, -2), // 7 o'clock
    (-2, -1), // 8 o'clock
    (-2, 1),  // 10 o'clock
    (-1, 2),  // 11 o'clock
];

// King jumps, clockwise: (file, rank)
const KING_JUMPS: [(i8, i8); 8] = [
    (1, 1),   // top right
    (1, 0),   // right
    (1, -1),  // bottom right
    (0, -1),  // bottom
    (-1, -1), // bottom left
    (-1, 0),  // left
    (-1, 1),  // top left
    (0, 1),   // top
];

#[must_use]
fn is_on_board(file: i8, rank: i8) -> bool {
    (0..8).contains(&file) && (0..8).contains(&rank)
}

#[must_use]
fn leaper_attacks(square: Square, jumps: [(i8, i8); 8]) -> BitBoard {
    let mut bb = BitBoard::EMPTY;
    for (file, rank) in jumps {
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
#[must_use]
pub fn knight_attacks(square: Square) -> BitBoard {
    leaper_attacks(square, KNIGHT_JUMPS)
}

#[must_use]
pub fn king_attacks(square: Square) -> BitBoard {
    leaper_attacks(square, KING_JUMPS)
}
