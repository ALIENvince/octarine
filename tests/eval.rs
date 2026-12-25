//! Tests for `evaluate`: material and piece-square tables, seen from the side to move.
//!
//! Exact scores use the piece values of step 8 (100, 320, 330, 500, 900) and
//! the tables of `src/psqt.rs`.

use octarine::eval::evaluate;
use octarine::position::Position;

fn eval(fen: &str) -> i32 {
    evaluate(&Position::from_fen(fen).expect("valid FEN"))
}

#[test]
fn equal_material_is_zero_for_both_sides() {
    let board = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
    assert_eq!(eval(&format!("{board} w KQkq - 0 1")), 0);
    assert_eq!(eval(&format!("{board} b KQkq - 0 1")), 0);
}

#[test]
fn score_is_seen_from_the_side_to_move() {
    // Black is missing the queen, worth 900 - 5 on its starting square.
    let board = "rnb1kbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
    assert_eq!(eval(&format!("{board} w KQkq - 0 1")), 895);
    assert_eq!(eval(&format!("{board} b KQkq - 0 1")), -895);
}

/// Score of one white piece on `square`; the two kings on e1 and e8 cancel out.
fn white_piece_on(piece: char, square: &str) -> i32 {
    let file = usize::from(square.as_bytes()[0] - b'a');
    let rank = usize::from(square.as_bytes()[1] - b'1');
    let mut board = vec![vec!['1'; 8]; 8];
    board[0][4] = 'K';
    board[7][4] = 'k';
    board[rank][file] = piece;
    let ranks: Vec<String> = board.iter().rev().map(|r| r.iter().collect()).collect();
    eval(&format!("{} w - - 0 1", ranks.join("/")))
}

#[test]
fn each_piece_adds_its_value_and_its_square_bonus() {
    for (piece, square, expected) in [
        ('P', "e4", 100 + 20),
        ('P', "e2", 100 - 20),
        ('P', "a7", 100 + 50),
        ('N', "e4", 320 + 20),
        ('N', "a1", 320 - 50),
        ('B', "b2", 330 + 5),
        ('R', "d1", 500 + 5),
        ('R', "d7", 500 + 10),
        ('Q', "a4", 900),
        ('Q', "h4", 900 - 5),
    ] {
        assert_eq!(
            white_piece_on(piece, square),
            expected,
            "{piece} on {square}"
        );
    }
}

#[test]
fn the_king_prefers_its_castled_square() {
    let castled = eval("4k3/8/8/8/8/8/8/6K1 w - - 0 1");
    let center = eval("4k3/8/8/8/4K3/8/8/8 w - - 0 1");
    assert_eq!(castled, 30);
    assert_eq!(center, -40);
}

#[test]
fn both_colors_are_evaluated_the_same_way() {
    // Each pair is the same position with the board flipped and colors swapped.
    for (white, black) in [
        (
            "4k3/8/8/8/8/2N5/P7/R3K3 w - - 0 1",
            "r3k3/p7/2n5/8/8/8/8/4K3 b - - 0 1",
        ),
        (
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "r3k2r/pppbbppp/2n2q1P/1P2p3/3pn3/BN2PNP1/P1PPQPB1/R3K2R b KQkq - 0 1",
        ),
    ] {
        assert_eq!(eval(white), eval(black), "{white}");
    }
}

#[test]
fn every_piece_is_counted() {
    // White: pawns a2 +5, b2 +10, c2 +10. Black: rook on d5, no bonus.
    let expected = 3 * 100 + 25 - 500;
    assert_eq!(eval("4k3/8/8/3r4/8/8/PPP5/4K3 w - - 0 1"), expected);
}

#[test]
fn developing_towards_the_center_scores_better() {
    // 1. e4, then Nf6 against Nh6: White to move, so a lower score favors Black.
    let nf6 = eval("rnbqkb1r/pppppppp/5n2/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 1 2");
    let nh6 = eval("rnbqkb1r/pppppppp/7n/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 1 2");
    assert!(nf6 < nh6, "Nf6: {nf6}, Nh6: {nh6}");
}
