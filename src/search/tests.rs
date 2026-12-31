//! Unit tests for the private parts of the search.

use super::*;

/// A quiet history without any score.
fn no_history() -> QuietHistory {
    vec![[[0; 64]; 64]; 2]
}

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
    let mut quiet_history = no_history();
    let mut searcher = Searcher::new(Vec::new(), None, &mut table, &mut quiet_history);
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
    let mut quiet_history = no_history();
    let mut searcher = Searcher::new(Vec::new(), None, &mut table, &mut quiet_history);
    searcher.store_killer(3, a);
    searcher.store_killer(3, b);
    searcher.store_killer(3, b);
    assert_eq!(searcher.killers[3], [Some(b), Some(a)]);
}

#[test]
fn a_search_records_killers() {
    let pos = Position::from_fen(START_FEN).expect("valid FEN");
    let mut table = TranspositionTable::new(1 << 16);
    let mut quiet_history = no_history();
    let mut searcher = Searcher::new(
        vec![zobrist_hash(&pos)],
        None,
        &mut table,
        &mut quiet_history,
    );
    let _ = searcher.search_root(&pos, 4);
    assert!(searcher.killers.iter().flatten().any(Option::is_some));
}

#[test]
fn history_adds_up_and_grows_with_depth() {
    let [a, b, _] = three_moves();
    let mut table = TranspositionTable::new(1);
    let mut quiet_history = no_history();
    let mut searcher = Searcher::new(Vec::new(), None, &mut table, &mut quiet_history);
    searcher.store_quiet_history(Color::White, a, 9);
    searcher.store_quiet_history(Color::White, a, 4);
    let score = |side: Color, mv: Move| {
        searcher.quiet_history[side as usize][mv.from.index()][mv.to.index()]
    };
    assert_eq!(score(Color::White, a), 9 + 4);
    assert_eq!(score(Color::White, b), 0, "other moves are untouched");
    assert_eq!(score(Color::Black, a), 0, "the other side is untouched");
}

#[test]
fn history_stays_between_its_bounds() {
    let [a, ..] = three_moves();
    for sign in [1, -1] {
        let mut table = TranspositionTable::new(1);
        let mut quiet_history = no_history();
        let mut searcher = Searcher::new(Vec::new(), None, &mut table, &mut quiet_history);
        let mut previous = 0;
        // Small bonuses slow down near the bound, and a huge one is capped.
        for bonus in [100; 100].into_iter().chain([1_000_000; 3]) {
            searcher.store_quiet_history(Color::Black, a, sign * bonus);
            let score = searcher.quiet_history[Color::Black as usize][a.from.index()][a.to.index()];
            let size = sign * score;
            assert!(
                (previous..=HISTORY_MAX).contains(&size),
                "{size} after {previous}"
            );
            previous = size;
        }
        assert_eq!(previous, HISTORY_MAX);
    }
}

#[test]
fn a_cutoff_lowers_the_history_of_the_quiet_moves_tried_before() {
    let pos = Position::from_fen(START_FEN).expect("valid FEN");
    let mut table = TranspositionTable::new(1 << 10);
    let mut quiet_history = no_history();
    let mut searcher = Searcher::new(
        vec![zobrist_hash(&pos)],
        None,
        &mut table,
        &mut quiet_history,
    );
    let _ = searcher.search_root(&pos, 5);
    let scores = || searcher.quiet_history.iter().flatten().flatten();
    assert!(
        scores().any(|&score| score > 0),
        "no quiet move was rewarded"
    );
    assert!(
        scores().any(|&score| score < 0),
        "no quiet move was penalised"
    );
}

#[test]
fn quiet_moves_are_sorted_by_killers_then_history() {
    let pos = Position::from_fen(START_FEN).expect("valid FEN");
    let mut moves = generate_moves(&pos);
    let (tt, killer, good, fair) = (moves[12], moves[9], moves[7], moves[15]);
    let mut table = TranspositionTable::new(1);
    let mut quiet_history = no_history();
    let mut searcher = Searcher::new(Vec::new(), None, &mut table, &mut quiet_history);
    searcher.store_killer(1, killer);
    searcher.store_quiet_history(Color::White, fair, 4);
    searcher.store_quiet_history(Color::White, good, 25);
    searcher.sort_moves(&mut moves, Some(tt), &pos, 1);
    assert_eq!(moves[..4], [tt, killer, good, fair]);
}

/// Searches with a null window: tells whether the score reaches `beta`.
fn reaches(fen: &str, depth: u8, beta: Score) -> bool {
    let pos = Position::from_fen(fen).expect("valid FEN");
    let mut table = TranspositionTable::new(1 << 16);
    let mut quiet_history = no_history();
    let mut searcher = Searcher::new(
        vec![zobrist_hash(&pos)],
        None,
        &mut table,
        &mut quiet_history,
    );
    let score = searcher.pvs(&pos, depth, 1, beta - 1, beta, true);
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

/// Scores every legal move of a tactical position with `search_move`, as the first move
/// (full window) and as a later one (null window first). Each search starts from scratch.
fn first_and_later_scores(alpha: Score, beta: Score) -> Vec<(Score, Score)> {
    let fen = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    let pos = Position::from_fen(fen).expect("valid FEN");
    let moves = generate_moves(&pos);
    let score = |next_pos: &Position, best_move| {
        let mut table = TranspositionTable::new(1 << 10);
        let mut quiet_history = no_history();
        Searcher::new(Vec::new(), None, &mut table, &mut quiet_history)
            .search_move(next_pos, 3, 0, alpha, beta, best_move)
            .expect("no time limit")
    };
    moves
        .iter()
        .map(|&mv| pos.make_move(mv))
        .filter(Position::is_legal)
        .map(|next_pos| (score(&next_pos, None), score(&next_pos, Some(moves[0]))))
        .collect()
}

#[test]
fn a_later_move_that_beats_alpha_gets_its_exact_score() {
    let scores = first_and_later_scores(-300, INFINITY);
    assert!(scores.iter().any(|&(first, _)| first > -300));
    for (first, later) in scores {
        if first > -300 {
            assert_eq!(later, first);
        }
    }
}

#[test]
fn a_later_move_that_does_not_beat_alpha_stays_below_it() {
    let scores = first_and_later_scores(-300, INFINITY);
    assert!(scores.iter().any(|&(first, _)| first <= -300));
    for (first, later) in scores {
        assert_eq!(later <= -300, first <= -300);
    }
}

#[test]
fn a_later_move_that_reaches_beta_still_causes_a_cutoff() {
    let scores = first_and_later_scores(-300, -100);
    assert!(scores.iter().any(|&(first, _)| first >= -100));
    for (first, later) in scores {
        assert_eq!(later >= -100, first >= -100);
    }
}

#[test]
fn the_reduction_grows_with_depth_and_rank() {
    // 0.78 + ln(depth) * ln(rank) / 2.47, rounded down.
    for (depth, rank, expected) in [(3, 4, 1), (3, 20, 2), (6, 10, 2), (10, 4, 2), (10, 35, 4)] {
        let found = reduction(depth, rank, 0);
        assert_eq!(found, expected, "depth {depth}, rank {rank}");
    }
}

#[test]
fn a_good_history_lowers_the_reduction_and_a_bad_one_raises_it() {
    // Without history: 4.
    for (steps, expected) in [(2, 2), (1, 3), (-1, 5), (-2, 6)] {
        let found = reduction(10, 35, steps * HISTORY_DIV);
        assert_eq!(found, expected, "{steps} steps");
    }
    let small = HISTORY_DIV - 1;
    assert_eq!(reduction(10, 35, small), 4, "too small to matter");
}

#[test]
fn a_reduced_search_keeps_at_least_one_ply() {
    for depth in 3..=u8::MAX {
        // No position has more than 218 legal moves.
        for rank in 4..=218 {
            for history in [-HISTORY_MAX, 0, HISTORY_MAX] {
                let found = reduction(depth, rank, history);
                let context = format!("depth {depth}, rank {rank}, history {history}");
                assert!((1..depth).contains(&found), "{context}");
            }
        }
    }
}

#[test]
fn a_search_is_none_if_times_up_before_first_move() {
    let pos = Position::from_fen(START_FEN).expect("valid FEN");
    let mut table = TranspositionTable::new(1 << 16);
    let mut quiet_history = no_history();
    let mut searcher = Searcher::new(
        vec![zobrist_hash(&pos)],
        Some(Instant::now()),
        &mut table,
        &mut quiet_history,
    );

    let res = searcher.search_root(&pos, 4);
    assert!(res.is_none());
}

#[test]
fn a_search_keeps_best_move() {
    const DEPTH: u8 = 4;
    let pos = Position::from_fen(START_FEN).expect("valid FEN");
    let mut time = Duration::from_micros(200);
    // The right moment depends on the machine: give a little more time until the search
    // is stopped after its first move, but before its last one.
    loop {
        let mut table = TranspositionTable::new(1 << 16);
        let mut quiet_history = no_history();
        let mut searcher = Searcher::new(
            vec![zobrist_hash(&pos)],
            None,
            &mut table,
            &mut quiet_history,
        );
        searcher.search_root(&pos, DEPTH - 1).expect("no limit");

        searcher.hard_limit = Some(Instant::now() + time);
        let found = searcher.search_root(&pos, DEPTH);
        // Only a finished search stores its result.
        let stored = searcher.probe(0).expect("stored by the first search").depth;
        assert!(stored < DEPTH, "finished without ever keeping a move");
        if found.is_some() {
            return;
        }
        time = time * 11 / 10;
    }
}
