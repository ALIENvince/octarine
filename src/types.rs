use std::ops::{BitAnd, BitOr, Not};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    White,
    Black,
}

impl Color {
    #[must_use]
    pub fn opposite(self) -> Self {
        match self {
            Self::Black => Self::White,
            Self::White => Self::Black,
        }
    }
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitBoard(u64);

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
}
