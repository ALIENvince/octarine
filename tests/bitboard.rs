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
