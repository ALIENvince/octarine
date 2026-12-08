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
}
