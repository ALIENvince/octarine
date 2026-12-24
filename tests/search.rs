//! Tests for `negamax` with the material-only evaluation of step 8.
//!
//! Reference scores were computed by a separate minimax built on python-chess.
//! Mate and stalemate are tested separately, at the end of the file.

use octarine::eval::{Score, evaluate};
use octarine::position::Position;
use octarine::search::negamax;

fn search(fen: &str, depth: u8) -> Score {
    negamax(&Position::from_fen(fen).expect("valid FEN"), depth)
}

#[test]
fn depth_zero_is_the_evaluation() {
    let fen = "k7/8/8/3q4/8/8/8/3RK3 w - - 0 1";
    let pos = Position::from_fen(fen).expect("valid FEN");
    assert_eq!(negamax(&pos, 0), evaluate(&pos));
}

#[test]
fn takes_a_hanging_queen() {
    // Rxd5: from -400 to +500.
    assert_eq!(search("k7/8/8/3q4/8/8/8/3RK3 w - - 0 1", 1), 500);
}

#[test]
fn leaves_a_defended_pawn_alone() {
    // Qxd5 wins a pawn at depth 1, but depth 2 sees cxd5.
    let fen = "k7/8/2p5/3p4/8/8/8/3QK3 w - - 0 1";
    assert_eq!(search(fen, 1), 800);
    assert_eq!(search(fen, 2), 700);
}

#[test]
fn a_losing_side_gets_a_negative_score() {
    // Black has a lone king against a queen: no move can bring it back to 0.
    assert_eq!(search("k7/8/8/8/8/8/8/3QK3 b - - 0 1", 1), -900);
}

#[test]
fn matches_the_reference_scores() {
    // `expected[i]` is the score at depth `i + 1`.
    let cases: [(&str, &str, [Score; 3]); 4] = [
        (
            "startpos",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            [0, 0, 0],
        ),
        (
            "kiwipete",
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            [330, 10, 330],
        ),
        (
            "position 5",
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
            [1130, 230, 550],
        ),
        (
            "position 6",
            "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
            [320, -10, 230],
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
    assert_eq!(search("7k/8/8/6Q1/8/8/8/K7 w - - 0 1", 2), 900);
}
