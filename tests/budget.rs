//! Tests for the time budget computed from the `go` command.

use std::time::Duration;

use octarine::types::Color;
use octarine::uci::go_budget;

/// Returns `(soft, hard)` in milliseconds.
fn budget(args: &str, side: Color) -> Option<(u128, u128)> {
    go_budget(args, side).map(|limits| (limits.soft.as_millis(), limits.hard.as_millis()))
}

#[test]
fn each_side_reads_its_own_clock() {
    let args = "wtime 60000 btime 40000 winc 100 binc 200";
    assert_eq!(budget(args, Color::White), Some((1550, 6200)));
    assert_eq!(budget(args, Color::Black), Some((1100, 4400)));
}

#[test]
fn argument_order_does_not_matter() {
    let args = "ponder binc 200 winc 100 btime 40000 wtime 60000";
    assert_eq!(budget(args, Color::White), Some((1550, 6200)));
}

#[test]
fn missing_increment_counts_as_zero() {
    assert_eq!(
        budget("wtime 60000 btime 60000", Color::White),
        Some((1500, 6000))
    );
}

#[test]
fn no_clock_means_no_budget() {
    for args in ["", "infinite", "depth 6", "btime 60000"] {
        assert_eq!(budget(args, Color::White), None, "args: {args:?}");
    }
}

#[test]
fn low_clock_never_spends_more_than_half() {
    assert_eq!(
        budget("wtime 60 btime 60 winc 100 binc 100", Color::White),
        Some((30, 30))
    );
}

#[test]
fn negative_clock_gives_a_zero_budget() {
    let limits = go_budget("wtime -15 btime 60000 winc 100 binc 100", Color::White)
        .expect("a clock is present");
    assert_eq!(limits.soft, Duration::ZERO);
    assert_eq!(limits.hard, Duration::ZERO);
}

#[test]
fn a_fixed_time_is_spent_in_full() {
    for side in [Color::White, Color::Black] {
        assert_eq!(budget("movetime 5000", side), Some((5000, 5000)));
    }
}

#[test]
fn a_fixed_time_is_found_anywhere_and_wins_over_the_clock() {
    let args = "wtime 60000 btime 60000 depth 10 movetime 300";
    assert_eq!(budget(args, Color::White), Some((300, 300)));
}

#[test]
fn a_negative_fixed_time_is_no_time_at_all() {
    assert_eq!(budget("movetime -5", Color::White), Some((0, 0)));
}
