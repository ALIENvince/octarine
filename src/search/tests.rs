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

#[test]
fn history_adds_up_and_grows_with_depth() {
    let [a, b, _] = three_moves();
    let mut table = TranspositionTable::new(1);
    let mut searcher = Searcher::new(Vec::new(), None, &mut table);
    searcher.store_quiet_history(Color::White, a, 3);
    searcher.store_quiet_history(Color::White, a, 2);
    let score = |side: Color, mv: Move| {
        searcher.quiet_history[side as usize][mv.from.index()][mv.to.index()]
    };
    assert_eq!(score(Color::White, a), 9 + 4);
    assert_eq!(score(Color::White, b), 0, "other moves are untouched");
    assert_eq!(score(Color::Black, a), 0, "the other side is untouched");
}

#[test]
fn a_large_depth_does_not_overflow_the_history_bonus() {
    let [a, _, _] = three_moves();
    let mut table = TranspositionTable::new(1);
    let mut searcher = Searcher::new(Vec::new(), None, &mut table);
    searcher.store_quiet_history(Color::Black, a, u8::MAX);
    let score = searcher.quiet_history[Color::Black as usize][a.from.index()][a.to.index()];
    assert_eq!(score, 255 * 255);
}

#[test]
fn quiet_moves_are_sorted_by_killers_then_history() {
    let pos = Position::from_fen(START_FEN).expect("valid FEN");
    let mut moves = generate_moves(&pos);
    let (tt, killer, good, fair) = (moves[12], moves[9], moves[7], moves[15]);
    let mut table = TranspositionTable::new(1);
    let mut searcher = Searcher::new(Vec::new(), None, &mut table);
    searcher.store_killer(1, killer);
    searcher.store_quiet_history(Color::White, fair, 2);
    searcher.store_quiet_history(Color::White, good, 5);
    searcher.sort_moves(&mut moves, Some(tt), &pos, 1);
    assert_eq!(moves[..4], [tt, killer, good, fair]);
}

/// Searches with a null window: tells whether the score reaches `beta`.
fn reaches(fen: &str, depth: u8, beta: Score) -> bool {
    let pos = Position::from_fen(fen).expect("valid FEN");
    let mut table = TranspositionTable::new(1 << 16);
    let mut searcher = Searcher::new(vec![zobrist_hash(&pos)], None, &mut table);
    let score = searcher.alpha_beta_negamax(&pos, depth, 1, beta - 1, beta, true);
    score.expect("no hard limit, never interrupted") >= beta
}

#[test]
fn the_turn_is_never_passed_while_in_check() {
    // White is a queen up but in check: passing would let Black take the king.
    assert!(reaches("4r1k1/5ppp/8/8/8/8/3Q1PPP/Q3K3 w - - 0 1", 5, 300));
}

#[test]
fn the_turn_is_never_passed_with_only_pawns() {
    // Mutual zugzwang, evaluated at -10: passing would hold, but any move loses the pawn.
    assert!(!reaches("8/8/8/3pK3/2kP4/8/8/8 w - - 0 1", 5, -20));
}
