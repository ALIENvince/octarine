//! Unit tests for the private parts of the search.

use super::*;

/// Finds the move written `uci` in the position, and tells whether it is quiet.
fn quiet(fen: &str, uci: &str) -> bool {
    let pos = Position::from_fen(fen).expect("valid FEN");
    let mv = generate_moves(&pos)
        .into_iter()
        .find(|mv| mv.to_string() == uci)
        .unwrap_or_else(|| panic!("{uci} not generated"));
    is_quiet(&pos, mv)
}

#[test]
fn moves_that_keep_the_material_are_quiet() {
    let fen = "4k3/8/8/8/8/8/4P3/R3K2R w KQ - 0 1";
    for uci in ["a1a5", "e2e3", "e2e4", "e1g1", "e1c1"] {
        assert!(quiet(fen, uci), "{uci} should be quiet");
    }
}

#[test]
fn captures_are_not_quiet() {
    assert!(!quiet("4k3/8/8/3p4/8/4N3/8/4K3 w - - 0 1", "e3d5"));
}

#[test]
fn en_passant_is_not_quiet() {
    assert!(!quiet("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", "e5d6"));
}

#[test]
fn promotions_are_not_quiet() {
    let fen = "1n2k3/P7/8/8/8/8/8/4K3 w - - 0 1";
    for uci in ["a7a8q", "a7a8n", "a7b8q"] {
        assert!(!quiet(fen, uci), "{uci} should not be quiet");
    }
}

const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

/// Three distinct quiet moves from the starting position.
fn three_moves() -> [Move; 3] {
    let pos = Position::from_fen(START_FEN).expect("valid FEN");
    let moves = generate_moves(&pos);
    [moves[0], moves[1], moves[2]]
}

#[test]
fn a_new_killer_pushes_the_previous_one_back() {
    let [a, b, c] = three_moves();
    let mut table = TranspositionTable::new(1);
    let mut searcher = Searcher::new(Vec::new(), None, &mut table);
    searcher.store_killer(3, a);
    assert_eq!(searcher.killers[3], [Some(a), None]);
    searcher.store_killer(3, b);
    assert_eq!(searcher.killers[3], [Some(b), Some(a)]);
    searcher.store_killer(3, c);
    assert_eq!(searcher.killers[3], [Some(c), Some(b)]);
    assert_eq!(
        searcher.killers[2],
        [None, None],
        "other plies are untouched"
    );
}

#[test]
fn storing_the_same_killer_twice_keeps_the_other_one() {
    let [a, b, _] = three_moves();
    let mut table = TranspositionTable::new(1);
    let mut searcher = Searcher::new(Vec::new(), None, &mut table);
    searcher.store_killer(3, a);
    searcher.store_killer(3, b);
    searcher.store_killer(3, b);
    assert_eq!(searcher.killers[3], [Some(b), Some(a)]);
}

#[test]
fn a_search_records_killers() {
    let pos = Position::from_fen(START_FEN).expect("valid FEN");
    let mut table = TranspositionTable::new(1 << 16);
    let mut searcher = Searcher::new(vec![zobrist_hash(&pos)], None, &mut table);
    let _ = searcher.best_move(&pos, 4);
    assert!(searcher.killers.iter().flatten().any(Option::is_some));
}
