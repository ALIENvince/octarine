//! Tests for `evaluate`: material and piece-square tables, seen from the side to move.
//!
//! Exact scores use the `PeSTO` values and tables of `src/psqt.rs`, blended by game phase.

use octarine::eval::evaluate;
use octarine::position::Position;

/// Expected blend of a middlegame and an endgame score; `phase` goes from 24 to 0.
fn blend(mg: i32, eg: i32, phase: i32) -> i32 {
    (mg * phase + eg * (24 - phase)) / 24
}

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
    // Black is missing the queen; the phase drops from 24 to 20.
    let queen = blend(1025 + 10, 936 - 43, 20);
    let board = "rnb1kbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
    assert_eq!(eval(&format!("{board} w KQkq - 0 1")), queen);
    assert_eq!(eval(&format!("{board} b KQkq - 0 1")), -queen);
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
    // (piece, square, phase, middlegame score, endgame score)
    // A lone pawn is passed and isolated: its last two terms.
    for (piece, square, phase, mg, eg) in [
        ('P', "e4", 0, 82 + 17 + 5 - 6, 94 - 7 + 15 - 9),
        ('P', "e2", 0, 82 - 15 - 6, 94 + 13 + 5 - 9),
        ('P', "a7", 0, 82 + 98 + 30 - 6, 94 + 178 + 80 - 9),
        ('N', "e4", 1, 337 + 28, 281 + 16),
        ('N', "a1", 1, 337 - 105, 281 - 29),
        ('B', "b2", 1, 365 + 15, 297 - 18),
        ('R', "d1", 2, 477 + 17, 512 - 1),
        ('R', "d7", 2, 477 + 62, 512 + 11),
        ('Q', "a4", 4, 1025 - 9, 936 - 18),
        ('Q', "h4", 4, 1025 - 3, 936 + 23),
    ] {
        assert_eq!(
            white_piece_on(piece, square),
            blend(mg, eg, phase),
            "{piece} on {square}"
        );
    }
}

#[test]
fn the_king_goes_to_the_center_in_the_endgame() {
    // The black king on e8 is worth -28.
    assert_eq!(eval("4k3/8/8/8/8/8/8/6K1 w - - 0 1"), -24 + 28);
    assert_eq!(eval("4k3/8/8/8/4K3/8/8/8 w - - 0 1"), 27 + 28);
}

#[test]
fn the_king_stays_sheltered_in_the_middlegame() {
    let castled = eval("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQ1BKR w kq - 0 1");
    let center = eval("rnbqkbnr/pppppppp/8/8/4K3/8/PPPPPPPP/RNBQ1B1R w kq - 0 1");
    assert!(castled > center, "castled: {castled}, center: {center}");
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
    // White: pawns on a2, b2 and c2, all passed and side by side. Black: rook on d5.
    let mg = 3 * (82 + 2) - 35 - 1 - 20 - (477 - 1);
    let eg = 3 * (94 + 5 + 2) + 13 + 8 + 8 - (512 + 4);
    let expected = blend(mg, eg, 2);
    assert_eq!(eval("4k3/8/8/3r4/8/8/PPP5/4K3 w - - 0 1"), expected);
}

#[test]
fn developing_towards_the_center_scores_better() {
    // 1. e4, then Nf6 against Nh6: White to move, so a lower score favors Black.
    let nf6 = eval("rnbqkb1r/pppppppp/5n2/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 1 2");
    let nh6 = eval("rnbqkb1r/pppppppp/7n/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 1 2");
    assert!(nf6 < nh6, "Nf6: {nf6}, Nh6: {nh6}");
}

/// Endgame score of a white pawn on e5 against one black pawn on `square`.
/// The black pawn's own value is added back, so only White's pawn is left.
/// Both pawns are isolated: the two penalties cancel out.
fn e5_pawn_against(square: &str, black_pawn: i32) -> i32 {
    let file = usize::from(square.as_bytes()[0] - b'a');
    let rank = usize::from(square.as_bytes()[1] - b'1');
    let mut board = vec![vec!['1'; 8]; 8];
    board[0][4] = 'K';
    board[7][4] = 'k';
    board[4][4] = 'P';
    board[rank][file] = 'p';
    let ranks: Vec<String> = board.iter().rev().map(|r| r.iter().collect()).collect();
    eval(&format!("{} w - - 0 1", ranks.join("/"))) + black_pawn
}

#[test]
fn a_pawn_is_passed_when_no_enemy_pawn_can_stop_it() {
    let pawn = 94 - 2; // PeSTO, endgame, e5 (relative rank 4)
    let passed = pawn + 30;
    // In front, on the same file or next to it: not passed, and neither is Black's pawn.
    assert_eq!(e5_pawn_against("e6", 94), pawn, "blocked");
    assert_eq!(e5_pawn_against("d6", 94 + 1), pawn, "guarded from the left");
    assert_eq!(e5_pawn_against("f7", 94), pawn, "guarded from the right");
    // Two files away, or level with the pawn: both pawns are passed.
    assert_eq!(e5_pawn_against("g6", 94 - 1 + 10), passed, "too far");
    assert_eq!(e5_pawn_against("d5", 94 - 7 + 15), passed, "level");
}

#[test]
fn passed_pawn_bonuses_add_up() {
    // Pawns far apart, kings only: the phase is 0 everywhere and nothing else changes.
    let one = eval("4k3/8/8/P7/8/8/8/4K3 w - - 0 1");
    let other = eval("4k3/8/8/7P/8/8/8/4K3 w - - 0 1");
    let both = eval("4k3/8/8/P6P/8/8/8/4K3 w - - 0 1");
    assert_eq!(both, one + other);
}

/// Score (middlegame, endgame) of the pawn structure alone, for pawns of one color.
///
/// A lone pawn is worth its square, its passed pawn bonus and the isolated penalty. Taking
/// this away from every pawn (without the penalty) leaves the pawn structure only.
fn structure(squares: &[&str]) -> (i32, i32) {
    let (mg_isolated, eg_isolated) = (-6, -9);
    let score = |back_ranks: [&str; 2], isolated: i32| {
        let lone: i32 = squares
            .iter()
            .map(|square| pawns_eval(back_ranks, &[square]) - isolated)
            .sum();
        pawns_eval(back_ranks, squares) - lone
    };
    // All the pieces: phase 24. Kings only: phase 0.
    (
        score(["RNBQKBNR", "rnbqkbnr"], mg_isolated),
        score(["4K3", "4k3"], eg_isolated),
    )
}

/// Evaluates white pawns, and checks that Black gets the same score on the flipped board.
fn pawns_eval([white_back, black_back]: [&str; 2], squares: &[&str]) -> i32 {
    let ranks = |pawn: char, flip: bool| -> Vec<String> {
        let mut board = vec![vec!['1'; 8]; 8];
        for square in squares {
            let file = usize::from(square.as_bytes()[0] - b'a');
            let rank = usize::from(square.as_bytes()[1] - b'1');
            board[if flip { 7 - rank } else { rank }][file] = pawn;
        }
        board[1..7]
            .iter()
            .rev()
            .map(|r| r.iter().collect())
            .collect()
    };
    let fen = |pawns: Vec<String>, side: char| {
        eval(&format!(
            "{black_back}/{}/{white_back} {side} - - 0 1",
            pawns.join("/")
        ))
    };
    let white = fen(ranks('P', false), 'w');
    let black = fen(ranks('p', true), 'b');
    assert_eq!(white, black, "colors differ for {squares:?}");
    white
}

#[test]
fn a_pawn_without_neighbors_is_isolated() {
    assert_eq!(structure(&["e4"]), (-6, -9));
    // A pawn on an adjacent file is enough, however far it is.
    assert_eq!(structure(&["d2", "e6"]), (0, 0));
    // The a and h files are not adjacent, even one rank apart.
    assert_eq!(structure(&["a4", "h4"]), (-12, -18));
    assert_eq!(structure(&["a5", "h4"]), (-12, -18));
    assert_eq!(structure(&["a4", "h5"]), (-12, -18));
}

#[test]
fn pawns_side_by_side_both_get_the_phalanx_bonus() {
    assert_eq!(structure(&["d4", "e4"]), (2 * 4, 2 * 5));
    assert_eq!(structure(&["d6", "e6"]), (2 * 15, 2 * 18), "advanced");
    assert_eq!(structure(&["d4", "e4", "f4"]), (3 * 4, 3 * 5), "three");
}

#[test]
fn a_pawn_defended_by_a_pawn_is_protected() {
    // Only the front pawn is protected.
    assert_eq!(structure(&["d3", "e4"]), (10, 8), "from the left");
    assert_eq!(structure(&["f3", "e4"]), (10, 8), "from the right");
    assert_eq!(structure(&["d3", "f3", "e4"]), (10, 8), "twice counts once");
    assert_eq!(structure(&["d5", "e6"]), (25, 25), "advanced");
}

#[test]
fn each_extra_pawn_on_a_file_is_doubled() {
    // These pawns are isolated too.
    assert_eq!(structure(&["e3", "e5"]), (-10 - 2 * 6, -20 - 2 * 9));
    assert_eq!(structure(&["e2", "e3"]), (-10 - 2 * 6, -20 - 2 * 9));
    assert_eq!(
        structure(&["e2", "e4", "e6"]),
        (-2 * 10 - 3 * 6, -2 * 20 - 3 * 9)
    );
}

#[test]
fn a_pawn_can_get_several_terms() {
    // d4 is protected by c3, and side by side with e4.
    assert_eq!(structure(&["c3", "d4", "e4"]), (10 + 2 * 4, 8 + 2 * 5));
}
