//! Perft regression tests.
//!
//! Reference node counts from <https://www.chessprogramming.org/Perft_Results>.
//! Shallow depths run with `cargo test`; deep ones are `#[ignore]`d and run
//! with `cargo perft` (release build).

use octarine::perft;

const STARTPOS: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
const POSITION_3: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
const POSITION_4: &str = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
const POSITION_5: &str = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";
const POSITION_6: &str = "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10";

/// `expected[i]` is the node count at depth `i + 1`; checks depths `from..=to`.
fn check(fen: &str, expected: &[u64], from: u32, to: u32) {
    for depth in from..=to {
        let want = expected[depth as usize - 1];
        let got = perft(fen, depth);
        assert_eq!(got, want, "perft({fen:?}, {depth}): got {got}, want {want}");
    }
}

const STARTPOS_NODES: &[u64] = &[20, 400, 8_902, 197_281, 4_865_609, 119_060_324];
const KIWIPETE_NODES: &[u64] = &[48, 2_039, 97_862, 4_085_603, 193_690_690];
const POSITION_3_NODES: &[u64] = &[14, 191, 2_812, 43_238, 674_624, 11_030_083];
const POSITION_4_NODES: &[u64] = &[6, 264, 9_467, 422_333, 15_833_292];
const POSITION_5_NODES: &[u64] = &[44, 1_486, 62_379, 2_103_487, 89_941_194];
const POSITION_6_NODES: &[u64] = &[46, 2_079, 89_890, 3_894_594, 164_075_551];

// --- shallow: fast enough for debug builds -------------------------------

#[test]
fn startpos_shallow() {
    check(STARTPOS, STARTPOS_NODES, 1, 3);
}

#[test]
fn kiwipete_shallow() {
    check(KIWIPETE, KIWIPETE_NODES, 1, 2);
}

#[test]
fn position_3_shallow() {
    check(POSITION_3, POSITION_3_NODES, 1, 3);
}

#[test]
fn position_4_shallow() {
    check(POSITION_4, POSITION_4_NODES, 1, 2);
}

#[test]
fn position_5_shallow() {
    check(POSITION_5, POSITION_5_NODES, 1, 2);
}

#[test]
fn position_6_shallow() {
    check(POSITION_6, POSITION_6_NODES, 1, 2);
}

// --- deep: run with `cargo perft` ----------------------------------------

#[test]
#[ignore = "slow: run with `cargo perft`"]
fn startpos_deep() {
    check(STARTPOS, STARTPOS_NODES, 4, 5);
}

#[test]
#[ignore = "slow: run with `cargo perft`"]
fn kiwipete_deep() {
    check(KIWIPETE, KIWIPETE_NODES, 3, 4);
}

#[test]
#[ignore = "slow: run with `cargo perft`"]
fn position_3_deep() {
    check(POSITION_3, POSITION_3_NODES, 4, 6);
}

#[test]
#[ignore = "slow: run with `cargo perft`"]
fn position_4_deep() {
    check(POSITION_4, POSITION_4_NODES, 3, 4);
}

#[test]
#[ignore = "slow: run with `cargo perft`"]
fn position_5_deep() {
    check(POSITION_5, POSITION_5_NODES, 3, 4);
}

#[test]
#[ignore = "slow: run with `cargo perft`"]
fn position_6_deep() {
    check(POSITION_6, POSITION_6_NODES, 3, 4);
}
