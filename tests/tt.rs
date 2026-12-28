//! Tests of the transposition table.

use octarine::tt::{Bound, Entry, TranspositionTable};

const SIZE: usize = 10;

fn entry(hash: u64, depth: u8) -> Entry {
    Entry {
        hash,
        depth,
        score: 50,
        bound: Bound::Exact,
    }
}

#[test]
fn new_table_is_empty() {
    let table = TranspositionTable::new(SIZE);
    assert_eq!(table.get(1237), None);
}

#[test]
fn stored_entry_is_found() {
    let mut table = TranspositionTable::new(SIZE);
    table.store(entry(1237, 3));
    assert_eq!(table.get(1237), Some(entry(1237, 3)));
}

#[test]
fn another_position_in_the_same_slot_is_not_returned() {
    let mut table = TranspositionTable::new(SIZE);
    table.store(entry(1237, 3));
    assert_eq!(table.get(587), None);
}

#[test]
fn a_new_entry_replaces_the_old_one_in_the_same_slot() {
    let mut table = TranspositionTable::new(SIZE);
    table.store(entry(1237, 3));
    table.store(entry(587, 1));
    assert_eq!(table.get(587), Some(entry(587, 1)));
    assert_eq!(table.get(1237), None);
}

#[test]
fn different_slots_do_not_interfere() {
    let mut table = TranspositionTable::new(SIZE);
    table.store(entry(1237, 3));
    table.store(entry(1238, 4));
    assert_eq!(table.get(1237), Some(entry(1237, 3)));
    assert_eq!(table.get(1238), Some(entry(1238, 4)));
}

#[test]
fn the_largest_hash_has_a_slot() {
    let mut table = TranspositionTable::new(SIZE);
    table.store(entry(u64::MAX, 3));
    assert_eq!(table.get(u64::MAX), Some(entry(u64::MAX, 3)));
}
