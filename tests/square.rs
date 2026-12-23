//! Tests for single-square steps (`Square::north`, `Square::east`, ...).
//!
//! Contract under test: a step returns the neighbouring `Square`; stepping
//! off the board is a caller bug, caught by `debug_assert!` in debug builds.

use octarine::types::{BitBoard, Square};

fn sq(name: &str) -> Square {
    Square::from_square_name(name).expect("valid square name")
}

fn all_squares() -> impl Iterator<Item = Square> {
    (0..8).flat_map(|rank| (0..8).map(move |file| Square::new(file, rank)))
}

fn bb(square: Square) -> BitBoard {
    let mut board = BitBoard::EMPTY;
    board.set(square);
    board
}

// --- Happy path --------------------------------------------------------------

#[test]
fn orthogonal_steps_from_e4() {
    assert_eq!(sq("e4").north(), sq("e5"));
    assert_eq!(sq("e4").south(), sq("e3"));
    assert_eq!(sq("e4").east(), sq("f4"));
    assert_eq!(sq("e4").west(), sq("d4"));
}

#[test]
fn diagonal_steps_from_e4() {
    assert_eq!(sq("e4").north_east(), sq("f5"));
    assert_eq!(sq("e4").north_west(), sq("d5"));
    assert_eq!(sq("e4").south_east(), sq("f3"));
    assert_eq!(sq("e4").south_west(), sq("d3"));
}

#[test]
fn steps_reach_the_edge_without_crossing_it() {
    assert_eq!(sq("a7").north(), sq("a8"));
    assert_eq!(sq("h2").south(), sq("h1"));
    assert_eq!(sq("g4").east(), sq("h4"));
    assert_eq!(sq("b4").west(), sq("a4"));
}

#[test]
fn opposite_steps_cancel_out() {
    for s in all_squares() {
        if s.rank() < 7 {
            assert_eq!(s.north().south(), s, "{}", s.name());
        }
        if s.file() < 7 {
            assert_eq!(s.east().west(), s, "{}", s.name());
        }
        if s.rank() < 7 && s.file() < 7 {
            assert_eq!(s.north_east().south_west(), s, "{}", s.name());
        }
        if s.rank() < 7 && s.file() > 0 {
            assert_eq!(s.north_west().south_east(), s, "{}", s.name());
        }
    }
}

/// The square world and the bitboard world must agree: stepping one square
/// gives the same result as shifting a bitboard holding only that square.
#[test]
fn square_steps_match_bitboard_shifts() {
    for s in all_squares() {
        let name = s.name();
        if s.rank() < 7 {
            assert_eq!(bb(s).north(), bb(s.north()), "north from {name}");
        }
        if s.rank() > 0 {
            assert_eq!(bb(s).south(), bb(s.south()), "south from {name}");
        }
        if s.rank() < 7 && s.file() < 7 {
            assert_eq!(
                bb(s).north_east(),
                bb(s.north_east()),
                "north_east from {name}"
            );
        }
        if s.rank() < 7 && s.file() > 0 {
            assert_eq!(
                bb(s).north_west(),
                bb(s.north_west()),
                "north_west from {name}"
            );
        }
        if s.rank() > 0 && s.file() < 7 {
            assert_eq!(
                bb(s).south_east(),
                bb(s.south_east()),
                "south_east from {name}"
            );
        }
        if s.rank() > 0 && s.file() > 0 {
            assert_eq!(
                bb(s).south_west(),
                bb(s.south_west()),
                "south_west from {name}"
            );
        }
    }
}

// --- Leaving the board is a caller bug (debug builds only) -------------------
//
// Each step must panic with a message containing "off the board", so a test
// cannot pass because of an unrelated panic (e.g. an integer overflow).
// `debug_assert!` is compiled out in release, so these tests only exist in
// debug builds: `cargo test --release` would otherwise report them as failing.

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "off the board")]
fn north_from_last_rank_panics() {
    let _ = sq("e8").north();
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "off the board")]
fn south_from_first_rank_panics() {
    let _ = sq("e1").south();
}

/// h4 + 1 = a5: a valid index, but the wrong square. Only an explicit
/// file check can catch this.
#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "off the board")]
fn east_from_h_file_panics() {
    let _ = sq("h4").east();
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "off the board")]
fn west_from_a_file_panics() {
    let _ = sq("a4").west();
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "off the board")]
fn north_east_from_h_file_panics() {
    let _ = sq("h4").north_east();
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "off the board")]
fn north_west_from_a_file_panics() {
    let _ = sq("a4").north_west();
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "off the board")]
fn south_east_from_h_file_panics() {
    let _ = sq("h4").south_east();
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "off the board")]
fn south_west_from_a_file_panics() {
    let _ = sq("a4").south_west();
}

// --- offset ------------------------------------------------------------------

#[test]
fn offset_moves_by_files_and_ranks() {
    let e4 = sq("e4");
    assert_eq!(e4.offset(0, 0), Some(e4));
    assert_eq!(e4.offset(0, 1), Some(sq("e5")));
    assert_eq!(e4.offset(-1, 0), Some(sq("d4")));
    assert_eq!(e4.offset(2, -1), Some(sq("g3")));
    assert_eq!(e4.offset(-4, -3), Some(sq("a1")));
}

/// h4 and a4 catch the wrap-around: their neighbours have a valid index.
#[test]
fn offset_returns_none_off_the_board() {
    assert_eq!(sq("h4").offset(1, 0), None);
    assert_eq!(sq("a4").offset(-1, 0), None);
    assert_eq!(sq("e8").offset(0, 1), None);
    assert_eq!(sq("e1").offset(0, -1), None);
    assert_eq!(sq("h8").offset(1, 1), None);
    assert_eq!(sq("a1").offset(-1, -1), None);
}
