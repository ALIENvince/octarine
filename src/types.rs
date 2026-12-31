use std::fmt;
use std::ops::{BitAnd, BitOr, Not};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub const ALL: [Self; 2] = [Self::White, Self::Black];
    #[must_use]
    pub fn opposite(self) -> Self {
        match self {
            Self::Black => Self::White,
            Self::White => Self::Black,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CastleSide {
    King,
    Queen,
}
impl CastleSide {
    pub const ALL: [Self; 2] = [Self::King, Self::Queen];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}
impl Piece {
    pub const ALL: [Self; 6] = [
        Self::Pawn,
        Self::Knight,
        Self::Bishop,
        Self::Rook,
        Self::Queen,
        Self::King,
    ];

    #[must_use]
    pub fn to_char(&self) -> char {
        match self {
            Self::Pawn => 'p',
            Self::Knight => 'n',
            Self::Bishop => 'b',
            Self::Rook => 'r',
            Self::Queen => 'q',
            Self::King => 'k',
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Square(u8);
impl Square {
    #[must_use]
    pub fn new(file: u8, rank: u8) -> Self {
        debug_assert!(file < 8, "invalid file");
        debug_assert!(rank < 8, "invalid rank");

        let index: u8 = rank * 8 + file;
        Square(index)
    }

    #[must_use]
    pub fn from_square_name(name: &str) -> Option<Self> {
        match *name.as_bytes() {
            [first @ b'a'..=b'h', second @ b'1'..=b'8'] => {
                let file = first - b'a';
                let rank = second - b'1';
                Some(Square::new(file, rank))
            }
            _ => None,
        }
    }

    #[must_use]
    pub fn name(self) -> String {
        let f = self.file() + b'a';
        let r = self.rank() + b'1';
        format!("{}{}", f as char, r as char)
    }

    #[must_use]
    pub fn relative_rank(self, color: Color) -> u8 {
        match color {
            Color::White => self.rank(),
            Color::Black => 7 - self.rank(),
        }
    }

    #[must_use]
    pub fn from_index(index: u8) -> Self {
        debug_assert!(index < 64, "invalid index");
        Square(index)
    }

    #[must_use]
    pub fn file(self) -> u8 {
        self.0 % 8
    }

    #[must_use]
    pub fn rank(self) -> u8 {
        self.0 / 8
    }

    #[must_use]
    pub fn index(self) -> usize {
        usize::from(self.0)
    }

    #[must_use]
    pub fn offset(self, file: i8, rank: i8) -> Option<Self> {
        let offset_file = self.file().cast_signed() + file;
        let offset_rank = self.rank().cast_signed() + rank;
        if !(0..8).contains(&offset_file) || !(0..8).contains(&offset_rank) {
            return None;
        }
        Some(Square::new(
            offset_file.cast_unsigned(),
            offset_rank.cast_unsigned(),
        ))
    }

    #[must_use]
    pub fn north_east(self) -> Self {
        debug_assert!(
            self.rank() < 7 && self.file() < 7,
            "north_east() off the board from {}",
            self.name()
        );
        Square::from_index(self.0 + 9)
    }

    #[must_use]
    pub fn east(self) -> Self {
        debug_assert!(self.file() < 7, "east() off the board from {}", self.name());
        Square::from_index(self.0 + 1)
    }

    #[must_use]
    pub fn south_east(self) -> Self {
        debug_assert!(
            self.rank() > 0 && self.file() < 7,
            "south_east() off the board from {}",
            self.name()
        );
        Square::from_index(self.0 - 7)
    }

    #[must_use]
    pub fn south(self) -> Self {
        debug_assert!(
            self.rank() > 0,
            "south() off the board from {}",
            self.name()
        );
        Square::from_index(self.0 - 8)
    }

    #[must_use]
    pub fn south_west(self) -> Self {
        debug_assert!(
            self.rank() > 0 && self.file() > 0,
            "south_west() off the board from {}",
            self.name()
        );
        Square::from_index(self.0 - 9)
    }

    #[must_use]
    pub fn west(self) -> Self {
        debug_assert!(self.file() > 0, "west() off the board from {}", self.name());
        Square::from_index(self.0 - 1)
    }

    #[must_use]
    pub fn north_west(self) -> Self {
        debug_assert!(
            self.rank() < 7 && self.file() > 0,
            "north_west() off the board from {}",
            self.name()
        );
        Square::from_index(self.0 + 7)
    }

    #[must_use]
    pub fn north(self) -> Self {
        debug_assert!(
            self.rank() < 7,
            "north() off the board from {}",
            self.name()
        );
        Square::from_index(self.0 + 8)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitBoard(u64);
impl BitBoard {
    pub const EMPTY: Self = Self(0u64);
    pub const RANK_1: Self = Self(0xFF);
    pub const RANK_2: Self = Self(0xFF00);
    pub const RANK_7: Self = Self(0x00FF_0000_0000_0000);
    pub const FILE_A: Self = Self(0x0101_0101_0101_0101);
    pub const FILE_H: Self = Self(0x8080_8080_8080_8080);

    pub fn set(&mut self, square: Square) {
        let index = square.index();
        let mask = 1u64 << index;
        self.0 |= mask;
    }

    pub fn unset(&mut self, square: Square) {
        let index = square.index();
        let mask = 1u64 << index;
        self.0 &= !mask;
    }

    #[must_use]
    pub fn count(self) -> u32 {
        self.0.count_ones()
    }

    #[must_use]
    pub fn contains(self, square: Square) -> bool {
        let index = square.index();
        let mask = 1u64 << index;
        self.0 & mask != 0
    }

    #[must_use]
    pub fn north(self) -> Self {
        Self(self.0 << 8)
    }

    #[must_use]
    pub fn south(self) -> Self {
        Self(self.0 >> 8)
    }

    #[must_use]
    pub fn east(self) -> Self {
        Self((self & !BitBoard::FILE_H).0 << 1)
    }

    #[must_use]
    pub fn west(self) -> Self {
        Self((self & !BitBoard::FILE_A).0 >> 1)
    }

    #[must_use]
    pub fn north_east(self) -> Self {
        Self((self & !BitBoard::FILE_H).0 << 9)
    }

    #[must_use]
    pub fn north_west(self) -> Self {
        Self((self & !BitBoard::FILE_A).0 << 7)
    }

    #[must_use]
    pub fn south_east(self) -> Self {
        Self((self & !BitBoard::FILE_H).0 >> 7)
    }

    #[must_use]
    pub fn south_west(self) -> Self {
        Self((self & !BitBoard::FILE_A).0 >> 9)
    }
    /// Removes the lowest set bit and returns its square, or `None` if empty.
    pub fn pop_lowest(&mut self) -> Option<Square> {
        if self.0 == 0u64 {
            return None;
        }
        let save = self.0;
        self.0 &= self.0 - 1;
        Some(Square::from_index(
            u8::try_from(save.trailing_zeros()).ok()?,
        ))
    }

    #[must_use]
    pub fn file(file: u8) -> Self {
        Self(BitBoard::FILE_A.0 << file)
    }

    #[must_use]
    pub fn rank(rank: u8) -> Self {
        Self(BitBoard::RANK_1.0 << (8 * rank))
    }

    #[must_use]
    pub fn adjacent_files(file: u8) -> Self {
        let column = BitBoard::file(file);
        column.east() | column.west()
    }
}

impl BitAnd for BitBoard {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl BitOr for BitBoard {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl Not for BitBoard {
    type Output = Self;

    fn not(self) -> Self::Output {
        Self(!self.0)
    }
}

impl fmt::Display for BitBoard {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for rank in (0..8).rev() {
            for file in 0..8 {
                let index = Square::new(file, rank).index();
                if (self.0 >> index) & 1 == 1 {
                    write!(f, "X ")?;
                } else {
                    write!(f, ". ")?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opposite_swaps_colors() {
        assert_eq!(Color::White.opposite(), Color::Black);
        assert_eq!(Color::Black.opposite(), Color::White);
    }

    #[test]
    fn opposite_is_an_involution() {
        for color in [Color::White, Color::Black] {
            assert_eq!(color.opposite().opposite(), color);
        }
    }

    #[test]
    fn color_discriminants_follow_convention() {
        assert_eq!(Color::White as usize, 0);
        assert_eq!(Color::Black as usize, 1);
    }

    #[test]
    fn piece_discriminants_follow_value_order() {
        let pieces = [
            Piece::Pawn,
            Piece::Knight,
            Piece::Bishop,
            Piece::Rook,
            Piece::Queen,
            Piece::King,
        ];
        for (i, piece) in pieces.into_iter().enumerate() {
            assert_eq!(piece as usize, i);
        }
    }

    #[test]
    fn opposite_never_returns_same_color() {
        assert_ne!(Color::White.opposite(), Color::White);
        assert_ne!(Color::Black.opposite(), Color::Black);
    }

    #[test]
    fn square_new_uses_lerf_indexing() {
        assert_eq!(Square::new(0, 0).index(), 0); // a1
        assert_eq!(Square::new(7, 0).index(), 7); // h1
        assert_eq!(Square::new(0, 1).index(), 8); // a2
        assert_eq!(Square::new(4, 3).index(), 28); // e4
        assert_eq!(Square::new(7, 7).index(), 63); // h8
    }

    #[test]
    fn square_file_and_rank_from_index() {
        let c6 = Square::new(2, 5);
        assert_eq!(c6.index(), 42);
        assert_eq!(c6.file(), 2);
        assert_eq!(c6.rank(), 5);
    }

    #[test]
    fn square_file_rank_round_trip() {
        for rank in 0..8 {
            for file in 0..8 {
                let sq = Square::new(file, rank);
                assert_eq!((sq.file(), sq.rank()), (file, rank));
            }
        }
    }

    #[test]
    #[should_panic(expected = "invalid file")]
    fn square_new_rejects_out_of_range_file() {
        let _ = Square::new(8, 0);
    }

    #[test]
    fn from_square_name_parses_corners_and_center() {
        assert_eq!(Square::from_square_name("a1"), Some(Square::new(0, 0)));
        assert_eq!(Square::from_square_name("h1"), Some(Square::new(7, 0)));
        assert_eq!(Square::from_square_name("a8"), Some(Square::new(0, 7)));
        assert_eq!(Square::from_square_name("h8"), Some(Square::new(7, 7)));
        assert_eq!(Square::from_square_name("e3"), Some(Square::new(4, 2)));
    }

    #[test]
    fn from_square_name_accepts_all_64_squares() {
        for (rank, r) in (0u8..).zip('1'..='8') {
            for (file, f) in (0u8..).zip('a'..='h') {
                let name = format!("{f}{r}");
                let expected = Square::new(file, rank);
                assert_eq!(Square::from_square_name(&name), Some(expected), "{name}");
            }
        }
    }

    #[test]
    fn from_square_name_rejects_invalid_input() {
        let invalid = [
            "",    // empty
            "a",   // too short
            "a1b", // too long
            "i1",  // file out of range (just after 'h')
            "a0",  // rank out of range (just before '1')
            "a9",  // rank out of range (just after '8')
            "A1",  // uppercase file
            "1a",  // swapped order
            "é3",  // non-ASCII: 3 bytes in UTF-8
            "-",   // FEN "no en passant" marker is not a square
        ];
        for name in invalid {
            assert_eq!(Square::from_square_name(name), None, "{name:?}");
        }
    }

    // Rank 1 (a1..h1) and file A (a1..a8), as raw u64 masks.
    const RANK_1: u64 = 0x0000_0000_0000_00FF;
    const FILE_A: u64 = 0x0101_0101_0101_0101;

    #[test]
    fn bitboard_and_is_intersection() {
        let rank1 = BitBoard(RANK_1);
        let file_a = BitBoard(FILE_A);
        assert_eq!(rank1 & file_a, BitBoard(1)); // only a1
        assert_eq!(rank1 & BitBoard(0), BitBoard(0));
    }

    #[test]
    fn bitboard_or_is_union() {
        let rank1 = BitBoard(RANK_1);
        let file_a = BitBoard(FILE_A);
        assert_eq!(rank1 | file_a, BitBoard(RANK_1 | FILE_A));
        assert_eq!((rank1 | file_a).0.count_ones(), 15); // 8 + 8 - a1
        assert_eq!(rank1 | BitBoard(0), rank1);
    }

    #[test]
    fn bitboard_not_is_complement() {
        assert_eq!(!BitBoard(0), BitBoard(u64::MAX));
        assert_eq!(!BitBoard(RANK_1), BitBoard(0xFFFF_FFFF_FFFF_FF00));
    }

    #[test]
    fn bitboard_not_is_an_involution() {
        let bb = BitBoard(FILE_A);
        assert_eq!(!!bb, bb);
    }

    #[test]
    fn bitboard_and_with_complement_is_empty() {
        let bb = BitBoard(RANK_1 | FILE_A);
        assert_eq!(bb & !bb, BitBoard(0));
        assert_eq!(bb | !bb, BitBoard(u64::MAX));
    }

    #[test]
    fn bitboard_display_puts_rank_8_on_top() {
        // a1 (bit 0) and h8 (bit 63): a1 must be bottom-left, h8 top-right.
        let bb = BitBoard(1 | (1 << 63));
        let text = bb.to_string();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 8);
        assert_eq!(lines[0].trim_end(), ". . . . . . . X"); // rank 8
        assert_eq!(lines[7].trim_end(), "X . . . . . . ."); // rank 1
    }

    #[test]
    fn bitboard_display_empty_board() {
        let text = BitBoard(0).to_string();
        assert!(!text.contains('X'));
        assert_eq!(text.matches('.').count(), 64);
    }

    #[test]
    fn bitboard_set_turns_on_a_single_bit() {
        for rank in 0..8 {
            for file in 0..8 {
                let square = Square::new(file, rank);
                let mut bb = BitBoard(0);
                bb.set(square);
                assert_eq!(bb.0.count_ones(), 1);
                assert_eq!(bb.0.trailing_zeros() as usize, square.index());
            }
        }
    }

    #[test]
    fn bitboard_set_keeps_other_bits() {
        let mut bb = BitBoard(RANK_1);
        bb.set(Square::new(4, 3)); // e4
        assert_eq!(bb, BitBoard(RANK_1 | 1 << 28));
    }

    #[test]
    fn bitboard_set_is_idempotent() {
        let mut bb = BitBoard(RANK_1);
        bb.set(Square::new(0, 0)); // a1, already on
        assert_eq!(bb, BitBoard(RANK_1));
    }
    #[test]
    fn bitboard_contains_finds_every_square() {
        for rank in 0..8 {
            for file in 0..8 {
                let square = Square::new(file, rank);
                let mut bb = BitBoard::EMPTY;
                bb.set(square);
                assert!(bb.contains(square), "file {file}, rank {rank}");
            }
        }
    }

    #[test]
    fn bitboard_contains_is_false_on_other_squares() {
        let bb = BitBoard(RANK_1);
        assert!(bb.contains(Square::new(7, 0))); // h1
        assert!(!bb.contains(Square::new(0, 1))); // a2
        assert!(!bb.contains(Square::new(4, 3))); // e4
        assert!(!BitBoard::EMPTY.contains(Square::new(0, 0))); // a1
    }
}
