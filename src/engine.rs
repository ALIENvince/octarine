use crate::{game::Game, position::Position, tt::TranspositionTable};

pub const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const TABLE_SIZE: usize = 1 << 20;

pub(crate) struct Engine {
    pub(crate) game: Game,
    pub(crate) table: TranspositionTable,
}
impl Engine {
    pub fn new() -> Engine {
        Engine {
            game: Game::new(Position::from_fen(START_FEN).expect("Valid FEN")),
            table: TranspositionTable::new(TABLE_SIZE),
        }
    }
}
