//! Tests for whole-board shifts (`BitBoard::north` / `BitBoard::south`).

use octarine::types::{BitBoard, Square};

/// Builds a bitboard from square names, e.g. `bb(&["a2", "e4"])`.
fn bb(names: &[&str]) -> BitBoard {
    let mut board = BitBoard::EMPTY;
    for name in names {
        board.set(Square::from_square_name(name).expect("valid square name"));
    }
    board
}

#[test]
fn north_moves_every_square_up_one_rank() {
    for file in 0..8 {
        for rank in 0..7 {
            let mut from = BitBoard::EMPTY;
            from.set(Square::new(file, rank));
            let mut to = BitBoard::EMPTY;
            to.set(Square::new(file, rank + 1));

            assert_eq!(from.north(), to, "file {file}, rank {rank}");
            assert_eq!(to.south(), from, "file {file}, rank {rank}");
        }
    }
}

#[test]
fn shifts_move_all_bits_at_once() {
    let pawns = bb(&["a2", "e4", "h7"]);
    assert_eq!(pawns.north(), bb(&["a3", "e5", "h8"]));
    assert_eq!(pawns.south(), bb(&["a1", "e3", "h6"]));
}

#[test]
fn bits_leaving_the_board_disappear() {
    assert_eq!(bb(&["a8", "e8", "h8"]).north(), BitBoard::EMPTY);
    assert_eq!(bb(&["a1", "e1", "h1"]).south(), BitBoard::EMPTY);
}

/// Checks a diagonal shift on all 64 squares: each bit moves by
/// (`file_step`, `rank_step`), or disappears if that leaves the board.
fn check_diagonal(shift: fn(BitBoard) -> BitBoard, file_step: i8, rank_step: i8) {
    for file in 0..8i8 {
        for rank in 0..8i8 {
            let mut from = BitBoard::EMPTY;
            from.set(Square::new(file.cast_unsigned(), rank.cast_unsigned()));

            let (to_file, to_rank) = (file + file_step, rank + rank_step);
            let mut expected = BitBoard::EMPTY;
            if (0..8).contains(&to_file) && (0..8).contains(&to_rank) {
                expected.set(Square::new(
                    to_file.cast_unsigned(),
                    to_rank.cast_unsigned(),
                ));
            }

            assert_eq!(shift(from), expected, "from file {file}, rank {rank}");
        }
    }
}

#[test]
fn north_east_moves_up_right_without_wrapping() {
    check_diagonal(BitBoard::north_east, 1, 1);
}

#[test]
fn north_west_moves_up_left_without_wrapping() {
    check_diagonal(BitBoard::north_west, -1, 1);
}

#[test]
fn south_east_moves_down_right_without_wrapping() {
    check_diagonal(BitBoard::south_east, 1, -1);
}

#[test]
fn south_west_moves_down_left_without_wrapping() {
    check_diagonal(BitBoard::south_west, -1, -1);
}

#[test]
fn pop_lowest_on_empty_returns_none() {
    let mut board = BitBoard::EMPTY;
    assert_eq!(board.pop_lowest(), None);
    assert_eq!(board, BitBoard::EMPTY);
}

#[test]
fn pop_lowest_returns_squares_in_increasing_order() {
    let mut board = bb(&["e4", "b2", "h8", "a1"]);
    let expected = ["a1", "b2", "e4", "h8"];
    for name in expected {
        let square = Square::from_square_name(name).expect("valid square name");
        assert_eq!(board.pop_lowest(), Some(square), "expected {name}");
    }
    assert_eq!(board.pop_lowest(), None);
}

#[test]
fn pop_lowest_removes_only_the_returned_square() {
    let mut board = bb(&["c3", "f6"]);
    board.pop_lowest();
    assert_eq!(board, bb(&["f6"]));
}

#[test]
fn pop_lowest_visits_every_square_once() {
    let mut board = !BitBoard::EMPTY;
    let mut count = 0;
    while let Some(square) = board.pop_lowest() {
        assert_eq!(square.index(), count);
        count += 1;
    }
    assert_eq!(count, 64);
}

#[test]
fn unset_removes_only_the_given_square() {
    let (a1, e4, h8) = (Square::new(0, 0), Square::new(4, 3), Square::new(7, 7));
    let mut bb = BitBoard::EMPTY;
    for sq in [a1, e4, h8] {
        bb.set(sq);
    }

    bb.unset(e4);

    assert!(!bb.contains(e4));
    assert!(bb.contains(a1));
    assert!(bb.contains(h8));
}

#[test]
fn unset_on_an_empty_square_changes_nothing() {
    let mut bb = BitBoard::EMPTY;
    bb.set(Square::new(0, 0));
    let before = bb;

    bb.unset(Square::new(4, 3));

    assert_eq!(bb, before);
}

#[test]
fn count_is_the_number_of_occupied_squares() {
    assert_eq!(BitBoard::EMPTY.count(), 0);
    assert_eq!((!BitBoard::EMPTY).count(), 64);
    // Both ends of the board, and neighbouring squares.
    assert_eq!(bb(&["a1", "h8"]).count(), 2);
    assert_eq!(bb(&["d4", "e4", "d5", "e5"]).count(), 4);
}
