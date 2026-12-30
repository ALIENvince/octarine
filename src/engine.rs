use crate::{eval::Score, game::Game, position::Position, tt::TranspositionTable};

pub const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const TABLE_SIZE: usize = 1 << 20;
const HISTORY_DECAY_NUM: Score = 3;
const HISTORY_DECAY_DEN: Score = 4;

pub(crate) struct Engine {
    pub(crate) game: Game,
    pub(crate) table: TranspositionTable,
    pub(crate) quiet_history: Vec<[[Score; 64]; 64]>,
}
impl Engine {
    pub fn new() -> Engine {
        Engine {
            game: Game::new(Position::from_fen(START_FEN).expect("Valid FEN")),
            table: TranspositionTable::new(TABLE_SIZE),
            quiet_history: vec![[[0; 64]; 64]; 2],
        }
    }

    pub fn decay_history(&mut self) {
        for score in self.quiet_history.iter_mut().flatten().flatten() {
            *score = *score * HISTORY_DECAY_NUM / HISTORY_DECAY_DEN;
        }
    }
}

#[cfg(test)]
mod tests;
