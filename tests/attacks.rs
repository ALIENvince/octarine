//! Attack sets of the leapers, checked through the public API.

use octarine::attacks::knight_attacks;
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
