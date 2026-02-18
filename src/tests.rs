use super::*;
struct Board {
    all_pieces: u64,
}
impl Board {
    pub fn is_occupied(&self, square: u8) -> bool {
        (self.all_pieces >> square) & 1 != 0
    }
}
#[test]
fn is_occupied_test_1() {
    let test_board = Board {
        all_pieces: 0b01001100u64
    };

    let square: u8 = 2;

    assert_eq!(test_board.is_occupied(square), true)
}
#[test]
fn is_occupied_test_2() {
    let test_board = Board {
        all_pieces: 0b01001100u64
    };

    let square: u8 = 1;

    assert_eq!(test_board.is_occupied(square), false)
}
