use std::fmt;

use crate::types::{CastleSide, Piece, Square};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    Normal,
    Double,
    EnPassant,
    Castle(CastleSide),
    Promotion(Piece),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub from: Square,
    pub to: Square,
    pub kind: MoveKind,
}
impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let promo = match self.kind {
            MoveKind::Promotion(p) => p.to_char().to_string(),
            _ => String::new(),
        };
        write!(f, "{}{}{promo}", self.from.name(), self.to.name())
    }
}
