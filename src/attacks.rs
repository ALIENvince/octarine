use crate::types::{BitBoard, Color, Square};
use std::sync::LazyLock;

static KNIGHT_TABLE: LazyLock<[BitBoard; 64]> = LazyLock::new(|| leaper_table(KNIGHT_JUMPS));
static KING_TABLE: LazyLock<[BitBoard; 64]> = LazyLock::new(|| leaper_table(KING_JUMPS));
static PASSED_TABLE: LazyLock<[[BitBoard; 64]; 2]> =
    LazyLock::new(|| [passed_table(Color::White), passed_table(Color::Black)]);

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
pub fn ray_attacks(square: Square, direction: (i8, i8), occupied: BitBoard) -> BitBoard {
    let (file, rank) = direction;
    let mut res = BitBoard::EMPTY;
    let mut cur = square;
    while let Some(next) = cur.offset(file, rank) {
        res.set(next);
        if occupied.contains(next) {
            break;
        }
        cur = next;
    }
    res
}

#[must_use]
pub fn rook_attacks(square: Square, occupied: BitBoard) -> BitBoard {
    let east = ray_attacks(square, (1, 0), occupied);
    let west = ray_attacks(square, (-1, 0), occupied);
    let north = ray_attacks(square, (0, 1), occupied);
    let south = ray_attacks(square, (0, -1), occupied);
    east | west | north | south
}

#[must_use]
pub fn bishop_attacks(square: Square, occupied: BitBoard) -> BitBoard {
    let north_east = ray_attacks(square, (1, 1), occupied);
    let north_west = ray_attacks(square, (-1, 1), occupied);
    let south_east = ray_attacks(square, (1, -1), occupied);
    let south_west = ray_attacks(square, (-1, -1), occupied);
    north_east | north_west | south_east | south_west
}

#[must_use]
pub fn queen_attacks(square: Square, occupied: BitBoard) -> BitBoard {
    rook_attacks(square, occupied) | bishop_attacks(square, occupied)
}

#[must_use]
pub fn knight_attacks(square: Square) -> BitBoard {
    KNIGHT_TABLE[square.index()]
}

#[must_use]
pub fn king_attacks(square: Square) -> BitBoard {
    KING_TABLE[square.index()]
}

fn leaper_table(jumps: [(i8, i8); 8]) -> [BitBoard; 64] {
    let mut table: [BitBoard; 64] = [BitBoard::EMPTY; 64];
    for index in 0..64 {
        let square = Square::from_index(index);
        table[square.index()] = leaper_attacks(square, jumps);
    }
    table
}

#[must_use]
pub fn single_pushes(pawns: BitBoard, empty: BitBoard, color: Color) -> BitBoard {
    match color {
        Color::White => pawns.north() & empty,
        Color::Black => pawns.south() & empty,
    }
}

#[must_use]
pub fn double_pushes(pawns: BitBoard, empty: BitBoard, color: Color) -> BitBoard {
    match color {
        Color::White => {
            single_pushes(pawns & BitBoard::RANK_2, empty, Color::White).north() & empty
        }
        Color::Black => {
            single_pushes(pawns & BitBoard::RANK_7, empty, Color::Black).south() & empty
        }
    }
}

/// Pawn capture is return is (west, east)
#[must_use]
pub fn pawn_captures(pawns: BitBoard, targets: BitBoard, color: Color) -> (BitBoard, BitBoard) {
    match color {
        Color::White => (pawns.north_west() & targets, pawns.north_east() & targets),
        Color::Black => (pawns.south_west() & targets, pawns.south_east() & targets),
    }
}

#[must_use]
pub fn passed_mask(pawn: Square, color: Color) -> BitBoard {
    PASSED_TABLE[color as usize][pawn.index()]
}

fn passed_table(color: Color) -> [BitBoard; 64] {
    let mut table: [BitBoard; 64] = [BitBoard::EMPTY; 64];
    for index in 0..64 {
        let square = Square::from_index(index);
        table[square.index()] = passed_squares(square, color);
    }
    table
}

fn passed_squares(pawn: Square, color: Color) -> BitBoard {
    let mut mask = BitBoard::EMPTY;
    for index in 0..64 {
        let target = Square::from_index(index);
        let in_front = target.relative_rank(color) > pawn.relative_rank(color);
        let is_near = pawn.file().abs_diff(target.file()) <= 1;
        if in_front && is_near {
            mask.set(target);
        }
    }
    mask
}
