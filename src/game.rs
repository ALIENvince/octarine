use crate::zobrist::zobrist_hash;
use crate::{moves::Move, position::Position};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    position: Position,
    history: Vec<u64>,
}
impl Game {
    #[must_use]
    pub fn new(pos: Position) -> Self {
        Game {
            position: pos,
            history: vec![zobrist_hash(&pos)],
        }
    }

    pub fn play(&mut self, mv: Move) {
        self.position = self.position.make_move(mv);
        self.history.push(zobrist_hash(&self.position));
    }

    #[must_use]
    pub fn position(&self) -> &Position {
        &self.position
    }

    #[must_use]
    pub fn history(&self) -> &[u64] {
        &self.history
    }
}
