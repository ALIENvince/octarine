//! Tests for pawn move generation.

use octarine::attacks::{double_pushes, pawn_captures, single_pushes};
use octarine::types::{BitBoard, Color, Square};

/// Builds a bitboard from square names, e.g. `bb(&["a2", "e4"])`.
fn bb(names: &[&str]) -> BitBoard {
    let mut board = BitBoard::EMPTY;
    for name in names {
        board.set(Square::from_square_name(name).expect("valid square name"));
    }
    board
}

#[test]
fn single_pushes_from_starting_ranks() {
    let white = bb(&["a2", "b2", "c2", "d2", "e2", "f2", "g2", "h2"]);
    let black = bb(&["a7", "b7", "c7", "d7", "e7", "f7", "g7", "h7"]);
    let empty = !(white | black);

    assert_eq!(
        single_pushes(white, empty, Color::White),
        bb(&["a3", "b3", "c3", "d3", "e3", "f3", "g3", "h3"])
    );
    assert_eq!(
        single_pushes(black, empty, Color::Black),
        bb(&["a6", "b6", "c6", "d6", "e6", "f6", "g6", "h6"])
    );
}

#[test]
fn single_pushes_are_blocked_by_any_piece() {
    // e-pawns face each other; the a-pawn is free.
    let white = bb(&["a2", "e4"]);
    let black = bb(&["a7", "e5"]);
    let empty = !(white | black);

    assert_eq!(single_pushes(white, empty, Color::White), bb(&["a3"]));
    assert_eq!(single_pushes(black, empty, Color::Black), bb(&["a6"]));
}

#[test]
fn doubled_pawns_only_push_the_front_one() {
    let pawns = bb(&["c3", "c4"]);
    assert_eq!(single_pushes(pawns, !pawns, Color::White), bb(&["c5"]));
    assert_eq!(single_pushes(pawns, !pawns, Color::Black), bb(&["c2"]));
}

#[test]
fn single_pushes_reach_the_promotion_rank() {
    let white = bb(&["b7"]);
    let black = bb(&["g2"]);
    assert_eq!(single_pushes(white, !white, Color::White), bb(&["b8"]));
    assert_eq!(single_pushes(black, !black, Color::Black), bb(&["g1"]));
}

#[test]
fn double_pushes_from_starting_ranks() {
    let white = bb(&["a2", "b2", "c2", "d2", "e2", "f2", "g2", "h2"]);
    let black = bb(&["a7", "b7", "c7", "d7", "e7", "f7", "g7", "h7"]);
    let empty = !(white | black);

    assert_eq!(
        double_pushes(white, empty, Color::White),
        bb(&["a4", "b4", "c4", "d4", "e4", "f4", "g4", "h4"])
    );
    assert_eq!(
        double_pushes(black, empty, Color::Black),
        bb(&["a5", "b5", "c5", "d5", "e5", "f5", "g5", "h5"])
    );
}

#[test]
fn double_pushes_need_both_squares_empty() {
    // a-pawn: free. c-pawn: intermediate square taken. e-pawn: target taken.
    let white = bb(&["a2", "c2", "e2"]);
    let empty = !(white | bb(&["c3", "e4"]));
    assert_eq!(double_pushes(white, empty, Color::White), bb(&["a4"]));

    let black = bb(&["a7", "c7", "e7"]);
    let empty = !(black | bb(&["c6", "e5"]));
    assert_eq!(double_pushes(black, empty, Color::Black), bb(&["a5"]));
}

#[test]
fn double_pushes_only_from_the_starting_rank() {
    // Each color also has a pawn on the other color's starting rank.
    let white = bb(&["b2", "d3", "f7"]);
    assert_eq!(double_pushes(white, !white, Color::White), bb(&["b4"]));

    let black = bb(&["b7", "d6", "f2"]);
    assert_eq!(double_pushes(black, !black, Color::Black), bb(&["b5"]));
}

#[test]
fn captures_are_split_west_then_east() {
    let white = bb(&["a4", "c4", "e4"]);
    let black = bb(&["b5", "d5"]);

    let (west, east) = pawn_captures(white, black, Color::White);
    assert_eq!(west, bb(&["b5", "d5"]), "white west");
    assert_eq!(east, bb(&["b5", "d5"]), "white east");

    // b5 can take both ways, d5 too: a4/c4 and c4/e4.
    let (west, east) = pawn_captures(black, white, Color::Black);
    assert_eq!(west, bb(&["a4", "c4"]), "black west");
    assert_eq!(east, bb(&["c4", "e4"]), "black east");
}

#[test]
fn west_always_means_towards_the_a_file() {
    let pawn = bb(&["e4"]);

    let (west, east) = pawn_captures(pawn, bb(&["d5", "d3"]), Color::White);
    assert_eq!((west, east), (bb(&["d5"]), BitBoard::EMPTY));

    let (west, east) = pawn_captures(pawn, bb(&["d5", "d3"]), Color::Black);
    assert_eq!((west, east), (bb(&["d3"]), BitBoard::EMPTY));
}

#[test]
fn captures_need_an_enemy_on_the_diagonal() {
    // Enemies in front, beside and behind cannot be captured.
    let pawn = bb(&["e4"]);
    let none = (BitBoard::EMPTY, BitBoard::EMPTY);
    assert_eq!(
        pawn_captures(pawn, bb(&["e5", "d4", "f4", "d3", "f3"]), Color::White),
        none
    );
    assert_eq!(
        pawn_captures(pawn, bb(&["e3", "d4", "f4", "d5", "f5"]), Color::Black),
        none
    );
}

#[test]
fn captures_do_not_wrap_around_the_board() {
    let pawns = bb(&["a4", "h4"]);
    // Enemies everywhere else: only b5/g5 (or b3/g3) are reachable.
    let (west, east) = pawn_captures(pawns, !pawns, Color::White);
    assert_eq!((west, east), (bb(&["g5"]), bb(&["b5"])));

    let (west, east) = pawn_captures(pawns, !pawns, Color::Black);
    assert_eq!((west, east), (bb(&["g3"]), bb(&["b3"])));
}

#[test]
fn en_passant_is_a_capture_onto_the_en_passant_square() {
    // Black just played d7-d5: c5 and e5 can both capture onto d6.
    let white = bb(&["a5", "c5", "e5"]);
    let (west, east) = pawn_captures(white, bb(&["d6"]), Color::White);
    assert_eq!((west, east), (bb(&["d6"]), bb(&["d6"])));

    // White just played e2-e4: only d4 can capture onto e3.
    let black = bb(&["d4", "h4"]);
    let (west, east) = pawn_captures(black, bb(&["e3"]), Color::Black);
    assert_eq!((west, east), (BitBoard::EMPTY, bb(&["e3"])));
}
