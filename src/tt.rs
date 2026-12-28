use crate::eval::Score;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bound {
    Exact,
    Lower,
    Upper,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub hash: u64,
    pub depth: u8,
    pub score: Score,
    pub bound: Bound,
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
