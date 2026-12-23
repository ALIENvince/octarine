//! Attack sets of the leapers and sliders, checked through the public API.

use octarine::attacks::{
    bishop_attacks, king_attacks, knight_attacks, queen_attacks, rook_attacks,
};
use octarine::types::{BitBoard, Square};

fn sq(name: &str) -> Square {
    Square::from_square_name(name).expect("valid square name")
}

/// Builds a bitboard from square names, e.g. `["b3", "c2"]`.
fn board(names: &[&str]) -> BitBoard {
    let mut bb = BitBoard::EMPTY;
    for name in names {
        bb.set(sq(name));
    }
    bb
}

fn all_squares() -> impl Iterator<Item = Square> {
    (0..8).flat_map(|rank| (0..8).map(move |file| Square::new(file, rank)))
}

#[test]
fn knight_in_the_center_has_eight_targets() {
    let expected = board(&["b3", "b5", "c2", "c6", "e2", "e6", "f3", "f5"]);
    assert_eq!(knight_attacks(sq("d4")), expected);
}

#[test]
fn knight_in_the_corners_has_two_targets() {
    assert_eq!(knight_attacks(sq("a1")), board(&["b3", "c2"]));
    assert_eq!(knight_attacks(sq("h1")), board(&["f2", "g3"]));
    assert_eq!(knight_attacks(sq("a8")), board(&["b6", "c7"]));
    assert_eq!(knight_attacks(sq("h8")), board(&["f7", "g6"]));
}

#[test]
fn knight_does_not_wrap_around_the_edges() {
    let right_edge = board(&["f3", "f5", "g2", "g6"]);
    assert_eq!(knight_attacks(sq("h4")), right_edge);
    let near_left_edge = board(&["a3", "a7", "c3", "c7", "d4", "d6"]);
    assert_eq!(knight_attacks(sq("b5")), near_left_edge);
}

#[test]
fn knight_attacks_are_symmetric_and_total_336() {
    let mut total = 0;
    for from in all_squares() {
        for to in all_squares() {
            let attacked = knight_attacks(from).contains(to);
            assert_eq!(attacked, knight_attacks(to).contains(from));
            total += u32::from(attacked);
        }
    }
    assert_eq!(total, 336);
}

#[test]
fn king_in_the_center_has_eight_targets() {
    let expected = board(&["c3", "c4", "c5", "d3", "d5", "e3", "e4", "e5"]);
    assert_eq!(king_attacks(sq("d4")), expected);
}

#[test]
fn king_in_the_corners_has_three_targets() {
    assert_eq!(king_attacks(sq("a1")), board(&["a2", "b1", "b2"]));
    assert_eq!(king_attacks(sq("h1")), board(&["g1", "g2", "h2"]));
    assert_eq!(king_attacks(sq("a8")), board(&["a7", "b7", "b8"]));
    assert_eq!(king_attacks(sq("h8")), board(&["g7", "g8", "h7"]));
}

#[test]
fn king_does_not_wrap_around_the_edges() {
    let left_edge = board(&["a3", "a5", "b3", "b4", "b5"]);
    assert_eq!(king_attacks(sq("a4")), left_edge);
    let right_edge = board(&["g3", "g4", "g5", "h3", "h5"]);
    assert_eq!(king_attacks(sq("h4")), right_edge);
}

#[test]
fn king_attacks_are_symmetric_and_total_420() {
    let mut total = 0;
    for from in all_squares() {
        for to in all_squares() {
            let attacked = king_attacks(from).contains(to);
            assert_eq!(attacked, king_attacks(to).contains(from));
            total += u32::from(attacked);
        }
    }
    assert_eq!(total, 420);
}

// --- rook --------------------------------------------------------------------

fn check_rook(from: &str, occupied: &[&str], expected: &[&str]) {
    assert_eq!(rook_attacks(sq(from), board(occupied)), board(expected));
}

#[test]
fn rook_on_an_empty_board_reaches_fourteen_squares() {
    let center = [
        "d5", "d6", "d7", "d8", "d3", "d2", "d1", "e4", "f4", "g4", "h4", "c4", "b4", "a4",
    ];
    check_rook("d4", &["d4"], &center);
    let corner = [
        "a2", "a3", "a4", "a5", "a6", "a7", "a8", "b1", "c1", "d1", "e1", "f1", "g1", "h1",
    ];
    check_rook("a1", &["a1"], &corner);
}

#[test]
fn rook_stops_on_the_first_blocker_and_includes_it() {
    let expected = [
        "d5", "d6", "d3", "d2", "d1", "e4", "f4", "g4", "c4", "b4", "a4",
    ];
    check_rook("d4", &["d4", "d6", "d8", "g4"], &expected);
}

#[test]
fn surrounded_rook_only_attacks_its_neighbours() {
    let around = ["d5", "d3", "e4", "c4"];
    check_rook("d4", &["d4", "d5", "d3", "e4", "c4"], &around);
}

// --- bishop ------------------------------------------------------------------

fn check_bishop(from: &str, occupied: &[&str], expected: &[&str]) {
    assert_eq!(bishop_attacks(sq(from), board(occupied)), board(expected));
}

#[test]
fn bishop_on_an_empty_board() {
    let center = [
        "e5", "f6", "g7", "h8", "c5", "b6", "a7", "e3", "f2", "g1", "c3", "b2", "a1",
    ];
    check_bishop("d4", &["d4"], &center);
    let corner = ["b2", "c3", "d4", "e5", "f6", "g7", "h8"];
    check_bishop("a1", &["a1"], &corner);
    // The a-file catches a wrap-around to the h-file.
    let edge = ["b5", "c6", "d7", "e8", "b3", "c2", "d1"];
    check_bishop("a4", &["a4"], &edge);
}

#[test]
fn bishop_stops_on_the_first_blocker_and_includes_it() {
    let expected = ["e5", "f6", "c5", "b6", "a7", "e3", "f2", "g1", "c3", "b2"];
    // d5 is adjacent but not on a diagonal: it must not block anything.
    check_bishop("d4", &["d4", "d5", "f6", "h8", "b2"], &expected);
}

// --- queen -------------------------------------------------------------------

#[test]
fn queen_is_blocked_on_lines_and_diagonals() {
    let expected = [
        "d5", "d6", "d3", "d2", "d1", "e4", "f4", "c4", "b4", "a4", // lines
        "e5", "f6", "c5", "b6", "a7", "e3", "f2", "g1", "c3", "b2", "a1", // diagonals
    ];
    let occupied = board(&["d4", "d6", "f4", "f6"]);
    assert_eq!(queen_attacks(sq("d4"), occupied), board(&expected));
}

/// Known totals over the 64 squares of an empty board.
#[test]
fn slider_totals_on_an_empty_board() {
    let total = |attacks: fn(Square, BitBoard) -> BitBoard| -> usize {
        (0..64)
            .map(|index| {
                let mut targets = attacks(Square::from_index(index), BitBoard::EMPTY);
                std::iter::from_fn(|| targets.pop_lowest()).count()
            })
            .sum()
    };
    assert_eq!(total(rook_attacks), 896);
    assert_eq!(total(bishop_attacks), 560);
    assert_eq!(total(queen_attacks), 1456);
}
