//! Tests of the transposition table.

use octarine::moves::{Move, MoveKind};
use octarine::tt::{Bound, Entry, TranspositionTable};
use octarine::types::Square;

const SIZE: usize = 10;

/// Any move: the table stores it without looking at it.
fn some_move() -> Move {
    Move {
        from: Square::new(4, 1),
        to: Square::new(4, 2),
        kind: MoveKind::Normal,
    }
}

fn entry(hash: u64, depth: u8) -> Entry {
    Entry {
        hash,
        depth,
        score: 50,
        bound: Bound::Exact,
        best_move: some_move(),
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

#[test]
fn bound_depends_on_the_window() {
    let (alpha, beta) = (-20, 30);
    for (score, expected) in [
        (50, Bound::Lower),
        (30, Bound::Lower),
        (29, Bound::Exact),
        (0, Bound::Exact),
        (-19, Bound::Exact),
        (-20, Bound::Upper),
        (-80, Bound::Upper),
    ] {
        assert_eq!(
            Bound::from_score(score, alpha, beta),
            expected,
            "score {score}"
        );
    }
}

#[test]
fn a_score_is_usable_only_when_deep_enough_and_conclusive() {
    let (alpha, beta) = (0, 80);
    for (depth, score, bound, usable) in [
        // Not deep enough: never usable.
        (4, 50, Bound::Exact, false),
        (4, 90, Bound::Lower, false),
        (4, -10, Bound::Upper, false),
        // Exact: always usable, also when searched deeper than needed.
        (5, 50, Bound::Exact, true),
        (6, 50, Bound::Exact, true),
        // Lower: only when it reaches beta.
        (5, 79, Bound::Lower, false),
        (5, 80, Bound::Lower, true),
        (5, -10, Bound::Lower, false),
        // Upper: only when it does not beat alpha.
        (5, 1, Bound::Upper, false),
        (5, 0, Bound::Upper, true),
        (5, 90, Bound::Upper, false),
    ] {
        let entry = Entry {
            hash: 1237,
            depth,
            score,
            bound,
            best_move: some_move(),
        };
        assert_eq!(
            entry.usable_score(5, alpha, beta),
            usable.then_some(score),
            "{entry:?}"
        );
    }
}

#[test]
fn clear_removes_the_entries_but_keeps_the_table_usable() {
    let mut table = TranspositionTable::new(SIZE);
    table.store(entry(1237, 3));
    table.store(entry(4, 1));
    table.clear();
    assert_eq!(table.get(1237), None);
    assert_eq!(table.get(4), None);

    table.store(entry(1237, 2));
    assert_eq!(table.get(1237), Some(entry(1237, 2)));
}
