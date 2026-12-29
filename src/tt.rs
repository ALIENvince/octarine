use crate::{eval::Score, moves::Move};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bound {
    Exact,
    Lower,
    Upper,
}
impl Bound {
    #[must_use]
    pub fn from_score(score: Score, alpha: Score, beta: Score) -> Bound {
        if score >= beta {
            Bound::Lower
        } else if score <= alpha {
            Bound::Upper
        } else {
            Bound::Exact
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub hash: u64,
    pub depth: u8,
    pub score: Score,
    pub bound: Bound,
    pub best_move: Move,
}
impl Entry {
    #[must_use]
    pub fn usable_score(&self, depth: u8, alpha: Score, beta: Score) -> Option<Score> {
        if self.depth < depth {
            return None;
        }
        match self.bound {
            Bound::Exact => Some(self.score),
            Bound::Lower if self.score >= beta => Some(self.score),
            Bound::Upper if self.score <= alpha => Some(self.score),
            _ => None,
        }
    }
}

pub struct TranspositionTable {
    entries: Vec<Option<Entry>>,
}
impl TranspositionTable {
    #[must_use]
    pub fn new(size: usize) -> Self {
        TranspositionTable {
            entries: vec![None; size],
        }
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "any bits of the hash give a valid slot"
    )]
    fn index(&self, hash: u64) -> usize {
        hash as usize % self.entries.len()
    }

    pub fn clear(&mut self) {
        self.entries.fill(None);
    }

    pub fn store(&mut self, entry: Entry) {
        let index = self.index(entry.hash);
        self.entries[index] = Some(entry);
    }

    #[must_use]
    pub fn get(&self, hash: u64) -> Option<Entry> {
        let index = self.index(hash);

        if let Some(entry) = self.entries[index]
            && entry.hash == hash
        {
            Some(entry)
        } else {
            None
        }
    }
}
