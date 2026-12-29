//! Helpers shared by several test files.

use octarine::tt::TranspositionTable;

/// An empty transposition table, smaller than the real one to keep the tests fast.
pub fn table() -> TranspositionTable {
    TranspositionTable::new(1 << 16)
}
