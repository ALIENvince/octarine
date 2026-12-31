//! Tests for `pvs` and `best_move` with material and piece-square tables.
//!
//! Reference scores were computed by a separate search built on python-chess.
//! At depth 0 the engine does not evaluate at once: it first plays out the captures (quiescence).
//! Mate and stalemate are tested separately, at the end of the file.

mod common;

use octarine::eval::{Score, evaluate};
use octarine::game::Game;
use octarine::movegen::generate_moves;
use octarine::position::Position;
use octarine::search::{Searcher, best_move};
use octarine::zobrist::zobrist_hash;

use common::{no_history, table};

/// Wider than any score: with this window, alpha-beta must be exact.
const INFINITY: Score = Score::MAX;

/// Searches `pos` as the start of a game: no earlier position to repeat.
fn alpha_beta(pos: &Position, depth: u8, ply: u8, alpha: Score, beta: Score) -> Score {
    Searcher::new(
        vec![zobrist_hash(pos)],
        None,
        &mut table(),
        &mut no_history(),
    )
    .pvs(pos, depth, ply, alpha, beta, true)
    .expect("no hard limit, never interrupted")
}

fn search(fen: &str, depth: u8) -> Score {
    let pos = Position::from_fen(fen).expect("valid FEN");
    alpha_beta(&pos, depth, 0, -INFINITY, INFINITY)
}

#[test]
fn depth_zero_is_the_evaluation_when_nothing_can_be_captured() {
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let pos = Position::from_fen(fen).expect("valid FEN");
    assert_eq!(search(fen, 0), evaluate(&pos));
}

#[test]
fn depth_zero_takes_a_hanging_queen() {
    // White is behind for now, but Rxd5 wins the queen.
    assert_eq!(search("k7/8/8/3q4/8/8/8/3RK3 w - - 0 1", 0), 537);
}

#[test]
fn depth_zero_is_not_forced_to_make_a_bad_capture() {
    // The only capture, Qxd5, loses the queen: keep the evaluation instead.
    let fen = "k7/8/2p5/3p4/8/8/8/3QK3 w - - 0 1";
    let pos = Position::from_fen(fen).expect("valid FEN");
    assert_eq!(search(fen, 0), evaluate(&pos));
}

#[test]
fn takes_a_hanging_queen() {
    // Rxd5: from a losing score to a rook up.
    assert_eq!(search("k7/8/8/3q4/8/8/8/3RK3 w - - 0 1", 1), 537);
}

#[test]
fn leaves_a_defended_pawn_alone() {
    // Qxd5 would win a pawn at depth 1 without quiescence, which sees cxd5.
    let fen = "k7/8/2p5/3p4/8/8/8/3QK3 w - - 0 1";
    assert_eq!(search(fen, 1), 808);
    assert_eq!(search(fen, 2), 769);
}

#[test]
fn a_losing_side_gets_a_negative_score() {
    // Black has a lone king against a queen: no move can bring it back to 0.
    assert_eq!(search("k7/8/8/8/8/8/8/3QK3 b - - 0 1", 1), -902);
}

#[test]
fn matches_the_reference_scores() {
    // `expected[i]` is the score at depth `i + 1`. Late move reductions start at depth 3:
    // from there, a search may differ from plain alpha-beta.
    let cases: [(&str, &str, [Score; 2]); 4] = [
        (
            "startpos",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            [36, 0],
        ),
        (
            "kiwipete",
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            [51, 51],
        ),
        (
            "position 5",
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
            [533, 533],
        ),
        (
            "position 6",
            "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
            [41, 77],
        ),
    ];
    for (name, fen, expected) in cases {
        for (depth, want) in (1..).zip(expected) {
            assert_eq!(search(fen, depth), want, "{name}, depth {depth}");
        }
    }
}

/// Any mate score is beyond what material can reach, and below "infinity".
fn is_winning_mate(score: Score) -> bool {
    (50_000..1_000_000).contains(&score)
}

#[test]
fn being_checkmated_is_a_loss() {
    let fen = "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3";
    let score = search(fen, 1);
    assert!(is_winning_mate(-score), "got {score}");
}

#[test]
fn being_stalemated_is_a_draw() {
    // Black is a queen down, but has no legal move and is not in check.
    assert_eq!(search("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1", 1), 0);
}

#[test]
fn both_sides_find_a_mate_in_one() {
    // Rook to the back rank. Depth 2: the reply must be searched to see the mate.
    let white = search("6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1", 2);
    let black = search("r3k3/8/8/8/8/8/5PPP/6K1 b - - 0 1", 2);
    assert!(is_winning_mate(white), "white got {white}");
    assert!(is_winning_mate(black), "black got {black}");
}

#[test]
fn stalemating_the_opponent_is_not_a_win() {
    // Qg6 is stalemate and no mate in one exists: White just keeps the queen.
    assert_eq!(search("7k/8/8/6Q1/8/8/8/K7 w - - 0 1", 2), 1002);
}

/// The chosen move as "from" + "to", e.g. `"d1d5"`.
fn best(fen: &str, depth: u8) -> Option<String> {
    let pos = Position::from_fen(fen).expect("valid FEN");
    best_move(
        &Game::new(pos),
        depth,
        None,
        &mut table(),
        &mut no_history(),
    )
    .map(|mv| mv.from.name() + &mv.to.name())
}

#[test]
fn best_move_takes_a_hanging_queen() {
    let fen = "k7/8/8/3q4/8/8/8/3RK3 w - - 0 1";
    assert_eq!(best(fen, 1).as_deref(), Some("d1d5"));
    assert_eq!(best(fen, 3).as_deref(), Some("d1d5"));
}

#[test]
fn best_move_sees_the_recapture_at_every_depth() {
    let fen = "k7/8/2p5/3p4/8/8/8/3QK3 w - - 0 1";
    for depth in 1..=3 {
        assert_ne!(best(fen, depth).as_deref(), Some("d1d5"), "depth {depth}");
    }
}

#[test]
fn best_move_plays_mate_in_one_for_both_sides() {
    let white = "6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1";
    let black = "r3k3/8/8/8/8/8/5PPP/6K1 b - - 0 1";
    assert_eq!(best(white, 2).as_deref(), Some("a1a8"));
    assert_eq!(best(black, 2).as_deref(), Some("a8a1"));
}

#[test]
fn best_move_plays_the_only_legal_move() {
    // Bg1 is forced, even though White is losing.
    let fen = "k7/8/8/8/8/8/1r5B/r6K w - - 0 1";
    for depth in 1..=3 {
        assert_eq!(best(fen, depth).as_deref(), Some("h2g1"), "depth {depth}");
    }
}

#[test]
fn best_move_is_none_when_the_game_is_over() {
    let checkmate = "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3";
    let stalemate = "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1";
    assert_eq!(best(checkmate, 2), None);
    assert_eq!(best(stalemate, 2), None);
}

/// Quiescence without pruning: the evaluation, or the best capture if it does better.
/// In check, the evaluation does not count: every move is tried, and having none is mate.
fn plain_quiescence(pos: &Position, ply: u8) -> Score {
    let in_check = pos.is_in_check(pos.side_to_move());
    let best_reply = generate_moves(pos)
        .into_iter()
        .filter(|mv| in_check || pos.piece_at(mv.to).is_some())
        .map(|mv| pos.make_move(mv))
        .filter(Position::is_legal)
        .map(|next_pos| -plain_quiescence(&next_pos, ply + 1))
        .max();
    match best_reply {
        // No legal move: let the engine give the mate score.
        None if in_check => alpha_beta(pos, 1, ply, -INFINITY, INFINITY),
        Some(score) if in_check => score,
        Some(score) => score.max(evaluate(pos)),
        None => evaluate(pos),
    }
}

/// Negamax without pruning: slower, but simple enough to be the reference.
///
/// The leaves use the engine's quiescence with a full window: without pruning, a position full
/// of captures would take too long. `quiescence_pruning_does_not_change_the_score` checks it.
fn plain_negamax(pos: &Position, depth: u8, ply: u8) -> Score {
    if depth == 0 {
        return alpha_beta(pos, 0, ply, -INFINITY, INFINITY);
    }
    generate_moves(pos)
        .into_iter()
        .map(|mv| pos.make_move(mv))
        .filter(Position::is_legal)
        .map(|next_pos| -plain_negamax(&next_pos, depth - 1, ply + 1))
        .max()
        // No legal move: let the engine tell checkmate from stalemate.
        .unwrap_or_else(|| alpha_beta(pos, depth, ply, -INFINITY, INFINITY))
}

const PRUNING_POSITIONS: [&str; 5] = [
    "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    // Not kiwipete: too many captures without pruning (see `matches_the_reference_scores`).
    "3rk3/1p3p2/2p1n3/3p4/2P1P3/1N6/1P3P2/3RK3 b - - 0 1",
    "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
    // From a real game: most black moves here lead to checkmate.
    "rnbk1b1r/pppp1ppp/7B/qN1PN3/2B1Q3/2P5/PP3PPP/R3K2R b KQ - 0 14",
    // One move away from stalemate.
    "7k/8/8/6Q1/8/8/8/K7 w - - 0 1",
];

#[test]
fn quiescence_pruning_does_not_change_the_score() {
    let positions = [
        "k7/8/2p5/3p4/8/8/8/3QK3 w - - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        // Few captures on purpose: without pruning, their number explodes.
        "4k3/2p1n3/3p1b2/2P1p3/1N1P4/4B3/5P2/4K3 w - - 0 1",
        "3rk3/1p3p2/2p1n3/3p4/2P1P3/1N6/1P3P2/3RK3 b - - 0 1",
    ];
    for fen in positions {
        // Every position after one move, so that both sides and many captures are covered.
        let pos = Position::from_fen(fen).expect("valid FEN");
        for mv in generate_moves(&pos) {
            let next_pos = pos.make_move(mv);
            if next_pos.is_legal() {
                let got = alpha_beta(&next_pos, 0, 0, -INFINITY, INFINITY);
                assert_eq!(got, plain_quiescence(&next_pos, 0), "{fen}, after {mv}");
            }
        }
    }
}

#[test]
fn pruning_does_not_change_the_score() {
    for fen in PRUNING_POSITIONS {
        let pos = Position::from_fen(fen).expect("valid FEN");
        for depth in 1..=2 {
            let expected = plain_negamax(&pos, depth, 0);
            assert_eq!(search(fen, depth), expected, "{fen}, depth {depth}");
        }
    }
}

#[test]
fn a_score_outside_the_window_stays_on_the_right_side() {
    for fen in PRUNING_POSITIONS {
        let pos = Position::from_fen(fen).expect("valid FEN");
        let exact = plain_negamax(&pos, 2, 0);

        let too_high = alpha_beta(&pos, 2, 0, exact - 200, exact - 100);
        assert!(too_high >= exact - 100, "{fen}: got {too_high}");

        let too_low = alpha_beta(&pos, 2, 0, exact + 100, exact + 200);
        assert!(too_low <= exact + 100, "{fen}: got {too_low}");

        let inside = alpha_beta(&pos, 2, 0, exact - 1, exact + 1);
        assert_eq!(inside, exact, "{fen}");
    }
}

#[test]
fn best_move_reaches_the_best_score() {
    for fen in PRUNING_POSITIONS {
        let pos = Position::from_fen(fen).expect("valid FEN");
        let mv = best_move(&Game::new(pos), 2, None, &mut table(), &mut no_history())
            .expect("a legal move exists");
        let score = -plain_negamax(&pos.make_move(mv), 1, 1);
        assert_eq!(score, plain_negamax(&pos, 2, 0), "{fen}: played {mv}");
    }
}

/// Plays `best_move` for both sides and counts the half-moves until the game ends.
fn plies_until_the_end(fen: &str, depth: u8) -> Option<u32> {
    let mut game = Game::new(Position::from_fen(fen).expect("valid FEN"));
    for plies in 0..20 {
        let Some(mv) = best_move(&game, depth, None, &mut table(), &mut no_history()) else {
            return Some(plies);
        };
        game.play(mv);
    }
    None
}

#[test]
fn a_closer_mate_has_a_better_score() {
    let mate_in_one = search("7k/R7/1R6/8/8/8/8/K7 w - - 0 1", 4);
    // Deeper than the mate needs: late move reductions can delay its discovery.
    let mate_in_two = search("7k/8/R7/1R6/8/8/8/K7 w - - 0 1", 8);
    assert!(is_winning_mate(mate_in_one), "got {mate_in_one}");
    assert!(is_winning_mate(mate_in_two), "got {mate_in_two}");
    assert!(mate_in_one > mate_in_two, "{mate_in_one} vs {mate_in_two}");
}

#[test]
fn best_move_plays_the_shortest_mate() {
    // Searching deeper than needed must not delay the mate.
    for depth in [2, 4] {
        let plies = plies_until_the_end("7k/R7/1R6/8/8/8/8/K7 w - - 0 1", depth);
        assert_eq!(plies, Some(1), "mate in one, depth {depth}");
    }
    let plies = plies_until_the_end("7k/8/R7/1R6/8/8/8/K7 w - - 0 1", 4);
    assert_eq!(plies, Some(3), "mate in two");
}

#[test]
fn a_mate_score_from_the_table_depends_on_the_current_ply() {
    const MATE: Score = 100_000;
    for (fen, depth, plies_to_mate, sign) in [
        // White mates at once with Ra8.
        ("6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1", 2, 1, 1),
        // Black can only play Kg8, then Rb8 mates.
        ("7k/R7/1R6/8/8/8/8/K7 b - - 0 1", 3, 2, -1),
    ] {
        let pos = Position::from_fen(fen).expect("valid FEN");
        // One searcher: the first call fills the table, the next ones read it.
        let mut table = table();
        let mut quiet_history = no_history();
        let mut searcher = Searcher::new(
            vec![zobrist_hash(&pos)],
            None,
            &mut table,
            &mut quiet_history,
        );
        for ply in [2, 6, 0] {
            let score = searcher
                .pvs(&pos, depth, ply, -INFINITY, INFINITY, true)
                .expect("no hard limit, never interrupted");
            let expected = sign * (MATE - Score::from(ply) - plies_to_mate);
            assert_eq!(score, expected, "{fen} at ply {ply}");
        }
    }
}

#[test]
fn best_move_stores_a_reusable_score_for_the_root() {
    for fen in [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "3rk3/1p3p2/2p1n3/3p4/2P1P3/1N6/1P3P2/3RK3 b - - 0 1",
        "6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1",
    ] {
        let pos = Position::from_fen(fen).expect("valid FEN");
        let mut table = table();
        let mut quiet_history = no_history();
        let mut searcher = Searcher::new(
            vec![zobrist_hash(&pos)],
            None,
            &mut table,
            &mut quiet_history,
        );
        // Depth 2: late move reductions, absent at the root, do not apply yet.
        let first = searcher.search_root(&pos, 2);
        // The table now holds the root: same score as a search from scratch.
        assert_eq!(
            searcher.pvs(&pos, 2, 0, -INFINITY, INFINITY, true),
            Some(alpha_beta(&pos, 2, 0, -INFINITY, INFINITY)),
            "{fen}"
        );
        assert_eq!(searcher.search_root(&pos, 2), first, "{fen}");
    }
}

#[test]
fn depth_zero_sees_that_the_side_to_move_is_checkmated() {
    let fen = "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3";
    let score = search(fen, 0);
    assert!(is_winning_mate(-score), "got {score}");
}

#[test]
fn depth_zero_sees_a_mate_given_by_a_capture() {
    // Qxf7#: the reply is searched in check, and there is none.
    let fen = "r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4";
    let score = search(fen, 0);
    assert!(is_winning_mate(score), "got {score}");
}

#[test]
fn depth_one_sees_a_quiet_mate() {
    // Ra8#: the mated side only gets a quiescence search.
    let score = search("6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1", 1);
    assert!(is_winning_mate(score), "got {score}");
}

#[test]
fn depth_zero_must_answer_a_check() {
    // The rook skewers king and queen: White is ahead, but the king has to move and Rxe1
    // wins the queen. Keeping the evaluation is not an option.
    let fen = "k3r3/8/8/8/4K3/8/8/4Q3 w - - 0 1";
    let pos = Position::from_fen(fen).expect("valid FEN");
    let score = search(fen, 0);
    assert!(evaluate(&pos) > 0, "White is ahead");
    assert!(score < 0, "got {score}");
}

#[test]
fn depth_zero_can_answer_a_check_with_a_quiet_move() {
    // White has no capture, but the king can step aside: this is not mate.
    let score = search("k3r3/8/8/8/8/8/8/4K2R w - - 0 1", 0);
    assert!(!is_winning_mate(-score), "got {score}");
}

#[test]
fn skipping_quiet_evasions_never_hides_or_invents_a_mate() {
    // In check, the engine may stop at the first move that avoids mate: its score can be lower
    // than with every evasion, but both must agree on whether the king is mated.
    // Few pieces on purpose: without pruning, checks and captures explode.
    let positions = [
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        "3rk3/1p3p2/2p1n3/3p4/2P1P3/1N6/1P3P2/3RK3 b - - 0 1",
        "4k3/1p3p2/8/3r4/8/2N5/1P3P2/R3K3 w - - 0 1",
        "4k3/1p3p2/8/3r4/8/2N5/1P3P2/R3K3 b - - 0 1",
    ];
    for fen in positions {
        let pos = Position::from_fen(fen).expect("valid FEN");
        let replies = generate_moves(&pos).into_iter().map(|mv| pos.make_move(mv));
        for next_pos in replies.filter(Position::is_legal) {
            if !next_pos.is_in_check(next_pos.side_to_move()) {
                continue;
            }
            let got = alpha_beta(&next_pos, 0, 0, -INFINITY, INFINITY);
            let full = plain_quiescence(&next_pos, 0);
            assert!(got <= full, "{fen}: got {got}, every evasion gives {full}");
            assert_eq!(is_winning_mate(-got), is_winning_mate(-full), "{fen}");
        }
    }
}
