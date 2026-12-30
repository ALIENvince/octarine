//! Helpers shared by several test files.

use octarine::search::QuietHistory;
use octarine::tt::TranspositionTable;

/// An empty transposition table, smaller than the real one to keep the tests fast.
pub fn table() -> TranspositionTable {
    TranspositionTable::new(1 << 16)
}

/// A quiet history without any score.
pub fn no_history() -> QuietHistory {
    vec![[[0; 64]; 64]; 2]
}
