//! Tests for the file and rank masks of `BitBoard`, used by the pawn structure.

use octarine::types::{BitBoard, Square};

/// The squares of a mask, by index, from a1 (0) to h8 (63).
fn squares(mask: BitBoard) -> Vec<u8> {
    (0..64)
        .filter(|&index| mask.contains(Square::from_index(index)))
        .collect()
}

/// The squares that satisfy a condition on their file and rank.
fn squares_where(condition: impl Fn(u8, u8) -> bool) -> Vec<u8> {
    (0..64)
        .filter(|&index| {
            let square = Square::from_index(index);
            condition(square.file(), square.rank())
        })
        .collect()
}

#[test]
fn file_covers_the_eight_squares_of_a_file() {
    for file in 0..8 {
        assert_eq!(
            squares(BitBoard::file(file)),
            squares_where(|f, _| f == file),
            "file {file}"
        );
    }
}

#[test]
fn rank_covers_the_eight_squares_of_a_rank() {
    for rank in 0..8 {
        assert_eq!(
            squares(BitBoard::rank(rank)),
            squares_where(|_, r| r == rank),
            "rank {rank}"
        );
    }
}

#[test]
fn adjacent_files_covers_both_sides_but_not_the_file_itself() {
    for file in 0..8 {
        assert_eq!(
            squares(BitBoard::adjacent_files(file)),
            squares_where(|f, _| f.abs_diff(file) == 1),
            "file {file}"
        );
    }
}

#[test]
fn adjacent_files_does_not_wrap_around_the_board_edges() {
    assert_eq!(BitBoard::adjacent_files(0), BitBoard::file(1));
    assert_eq!(BitBoard::adjacent_files(7), BitBoard::file(6));
}
