//! Tests for `passed_mask`: the squares where an enemy pawn stops ours from being passed.
//! They are the squares in front of the pawn, on its file and on the adjacent ones.

use octarine::attacks::passed_mask;
use octarine::types::{Color, Square};

/// The squares of the mask, by name, from a1 to h8.
fn mask(square: &str, color: Color) -> Vec<String> {
    let square = Square::from_square_name(square).expect("valid square");
    let mask = passed_mask(square, color);
    (0..64)
        .map(Square::from_index)
        .filter(|&sq| mask.contains(sq))
        .map(Square::name)
        .collect()
}

#[test]
fn covers_three_files_in_front_of_a_white_pawn() {
    assert_eq!(
        mask("e5", Color::White),
        ["d6", "e6", "f6", "d7", "e7", "f7", "d8", "e8", "f8"]
    );
}

#[test]
fn black_pawns_look_the_other_way() {
    assert_eq!(
        mask("e4", Color::Black),
        ["d1", "e1", "f1", "d2", "e2", "f2", "d3", "e3", "f3"]
    );
}

#[test]
fn does_not_wrap_around_the_board_edges() {
    assert_eq!(mask("a6", Color::White), ["a7", "b7", "a8", "b8"]);
    assert_eq!(mask("h3", Color::Black), ["g1", "h1", "g2", "h2"]);
}

#[test]
fn is_empty_on_the_last_rank() {
    assert_eq!(mask("d8", Color::White), [""; 0]);
    assert_eq!(mask("d1", Color::Black), [""; 0]);
}

#[test]
fn matches_the_definition_on_every_square() {
    for color in Color::ALL {
        for from in (0..64).map(Square::from_index) {
            let mask = passed_mask(from, color);
            for to in (0..64).map(Square::from_index) {
                let in_front = match color {
                    Color::White => to.rank() > from.rank(),
                    Color::Black => to.rank() < from.rank(),
                };
                let expected = in_front && to.file().abs_diff(from.file()) <= 1;
                assert_eq!(
                    mask.contains(to),
                    expected,
                    "{color:?} pawn on {}, square {}",
                    from.name(),
                    to.name()
                );
            }
        }
    }
}
