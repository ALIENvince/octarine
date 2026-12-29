use crate::attacks;
use crate::moves::{Move, MoveKind};
use crate::types::{BitBoard, CastleSide, Color, Piece, Square};
use std::fmt;

// Castling rights
const EMPTY_CASTLE_RIGHTS: u8 = 0b0000;
const WHITE_KINGSIDE: u8 = 0b0001;
const WHITE_QUEENSIDE: u8 = 0b0010;
const BLACK_KINGSIDE: u8 = 0b0100;
const BLACK_QUEENSIDE: u8 = 0b1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pieces: [[BitBoard; 6]; 2],
    side_to_move: Color,
    castle: u8,
    enpassant: Option<Square>,
    halfmove: u16,
    fullmove: u16,
}
impl Position {
    #[must_use]
    pub fn from_fen(fen: &str) -> Option<Self> {
        let fields: Vec<&str> = fen.split_whitespace().collect();
        let [p, stm, c, ep, hm, fm] = fields[..] else {
            return None;
        };
        Some(Self {
            pieces: parse_fen_placement(p)?,
            side_to_move: parse_fen_side_to_play(stm)?,
            castle: parse_fen_castle_rights(c)?,
            enpassant: parse_fen_en_passant(ep).ok()?,
            halfmove: parse_fen_half_move(hm)?,
            fullmove: parse_fen_full_move(fm)?,
        })
    }

    #[must_use]
    pub fn is_square_attacked(&self, sq: Square, by: Color) -> bool {
        let knights = attacks::knight_attacks(sq) & self.pieces(by, Piece::Knight);
        let king = attacks::king_attacks(sq) & self.pieces(by, Piece::King);
        let bishops = attacks::bishop_attacks(sq, self.occupied()) & self.pieces(by, Piece::Bishop);
        let rooks = attacks::rook_attacks(sq, self.occupied()) & self.pieces(by, Piece::Rook);
        let queens = attacks::queen_attacks(sq, self.occupied()) & self.pieces(by, Piece::Queen);
        let mut attacked_square = BitBoard::EMPTY;
        attacked_square.set(sq);

        let (west_pawns, east_pawns) =
            attacks::pawn_captures(self.pieces(by, Piece::Pawn), attacked_square, by);
        BitBoard::EMPTY != knights | king | bishops | rooks | queens | west_pawns | east_pawns
    }

    /// Returns whether the side that just moved left its king safe.
    ///
    /// # Panics
    ///
    /// Panics if that side has no king.
    #[must_use]
    pub fn is_legal(&self) -> bool {
        let color = self.side_to_move().opposite();
        !self.is_in_check(color)
    }

    /// Returns whether the king of `color` is attacked.
    ///
    /// # Panics
    ///
    /// Panics if `color` has no king.
    #[must_use]
    pub fn is_in_check(&self, color: Color) -> bool {
        let king_square = self
            .pieces(color, Piece::King)
            .pop_lowest()
            .expect("no king on board");
        self.is_square_attacked(king_square, color.opposite())
    }

    /// Returns the position after `mv`, leaving `self` untouched.
    ///
    /// `mv` must come from `generate_moves`; legality is not checked.
    ///
    /// # Panics
    ///
    /// Panics if there is no piece on `mv.from`.
    #[must_use]
    pub fn make_move(&self, mv: Move) -> Self {
        let mut next = *self;
        let (color, piece) = self
            .piece_at(mv.from)
            .expect("no piece on the 'from' square");

        let captured = self.piece_at(mv.to);
        if let Some((to_color, to_piece)) = captured {
            // `next.pieces(..)` returns a copy of the bitboard: write to the field instead.
            next.pieces[to_color as usize][to_piece as usize].unset(mv.to);
        }
        next.pieces[color as usize][piece as usize].unset(mv.from);
        next.pieces[color as usize][piece as usize].set(mv.to);
        next.enpassant = None;
        next.castle = next.castle & !castle_rights_lost(mv.from) & !castle_rights_lost(mv.to);
        match mv.kind {
            MoveKind::Normal => {}
            MoveKind::Double => {
                let rank = u8::midpoint(mv.from.rank(), mv.to.rank());
                next.enpassant = Some(Square::new(mv.from.file(), rank));
            }
            MoveKind::EnPassant => {
                let captured_square = Square::new(mv.to.file(), mv.from.rank());
                next.pieces[color.opposite() as usize][Piece::Pawn as usize].unset(captured_square);
            }
            MoveKind::Promotion(promoted) => {
                next.pieces[color as usize][piece as usize].unset(mv.to);
                next.pieces[color as usize][promoted as usize].set(mv.to);
            }
            MoveKind::Castle(side) => {
                let (rook_from, rook_to) = match side {
                    CastleSide::King => (7, 5),
                    CastleSide::Queen => (0, 3),
                };
                next.pieces[color as usize][Piece::Rook as usize]
                    .unset(Square::new(rook_from, mv.from.rank()));
                next.pieces[color as usize][Piece::Rook as usize]
                    .set(Square::new(rook_to, mv.from.rank()));
            }
        }
        next.side_to_move = self.side_to_move.opposite();

        if captured.is_some() || piece == Piece::Pawn {
            next.halfmove = 0;
        } else {
            next.halfmove += 1;
        }
        if color == Color::Black {
            next.fullmove += 1;
        }
        next
    }

    #[must_use]
    pub fn make_null_move(&self) -> Self {
        let mut next = *self;
        next.enpassant = None;
        next.side_to_move = self.side_to_move().opposite();
        next
    }

    #[must_use]
    pub fn has_non_pawn_material(&self, color: Color) -> bool {
        [Piece::Knight, Piece::Bishop, Piece::Rook, Piece::Queen]
            .iter()
            .any(|&piece| self.pieces(color, piece).count() != 0)
    }

    #[must_use]
    pub fn pieces(&self, color: Color, piece: Piece) -> BitBoard {
        self.pieces[color as usize][piece as usize]
    }

    #[must_use]
    pub fn own_pieces(&self, piece: Piece) -> BitBoard {
        self.pieces[self.side_to_move() as usize][piece as usize]
    }

    #[must_use]
    pub fn can_castle(&self, color: Color, side: CastleSide) -> bool {
        let mask = match (color, side) {
            (Color::White, CastleSide::King) => WHITE_KINGSIDE,
            (Color::Black, CastleSide::King) => BLACK_KINGSIDE,
            (Color::White, CastleSide::Queen) => WHITE_QUEENSIDE,
            (Color::Black, CastleSide::Queen) => BLACK_QUEENSIDE,
        };
        mask & self.castle != 0
    }

    #[must_use]
    pub fn side_to_move(&self) -> Color {
        self.side_to_move
    }

    #[must_use]
    pub fn en_passant(&self) -> Option<Square> {
        self.enpassant
    }

    #[must_use]
    pub fn occupied_by(&self, color: Color) -> BitBoard {
        self.pieces[color as usize]
            .iter()
            .copied()
            .fold(BitBoard::EMPTY, |acc, x| acc | x)
    }

    #[must_use]
    pub fn occupied(&self) -> BitBoard {
        self.occupied_by(Color::White) | self.occupied_by(Color::Black)
    }

    #[must_use]
    pub fn empty_squares(&self) -> BitBoard {
        !self.occupied()
    }

    fn rank_to_fen(&self, rank: u8) -> String {
        let mut s = String::new();
        let mut n = 0;
        for file in 0..8 {
            match self.piece_at(Square::new(file, rank)) {
                Some((color, piece)) => {
                    if n > 0 {
                        s.push_str(&n.to_string());
                        n = 0;
                    }
                    s.push(piece_to_char(color, piece));
                }
                None => n += 1,
            }
        }
        if n > 0 {
            s.push_str(&n.to_string());
        }
        s
    }

    fn placement_to_fen(&self) -> String {
        let mut s = String::new();
        for rank in (0..8).rev() {
            s.push_str(&self.rank_to_fen(rank));
            if rank != 0 {
                s.push('/');
            }
        }
        s
    }

    fn side_to_move_to_fen(&self) -> String {
        let mut s = String::new();
        match self.side_to_move {
            Color::Black => s.push('b'),
            Color::White => s.push('w'),
        }
        s
    }

    fn castle_rights_to_fen(&self) -> String {
        let mut s = String::new();
        let cr = self.castle;
        if cr == EMPTY_CASTLE_RIGHTS {
            return "-".to_string();
        }
        if cr & WHITE_KINGSIDE != 0 {
            s.push('K');
        }
        if cr & WHITE_QUEENSIDE != 0 {
            s.push('Q');
        }
        if cr & BLACK_KINGSIDE != 0 {
            s.push('k');
        }
        if cr & BLACK_QUEENSIDE != 0 {
            s.push('q');
        }
        s
    }

    fn en_passant_to_fen(&self) -> String {
        match self.enpassant {
            Some(sq) => sq.name(),
            None => String::from("-"),
        }
    }
    fn halfmove_to_fen(&self) -> String {
        self.halfmove.to_string()
    }
    fn fullmove_to_fen(&self) -> String {
        self.fullmove.to_string()
    }
    #[must_use]
    pub fn to_fen(pos: &Self) -> String {
        let place = &pos.placement_to_fen();
        let side = &pos.side_to_move_to_fen();
        let castle = &pos.castle_rights_to_fen();
        let enpas = &pos.en_passant_to_fen();
        let hm = &pos.halfmove_to_fen();
        let fm = &pos.fullmove_to_fen();

        format!("{place} {side} {castle} {enpas} {hm} {fm}")
    }

    #[must_use]
    pub fn piece_at(&self, square: Square) -> Option<(Color, Piece)> {
        for color in Color::ALL {
            for piece in Piece::ALL {
                if self.pieces[color as usize][piece as usize].contains(square) {
                    return Some((color, piece));
                }
            }
        }
        None
    }
}
impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for rank in (0..=7).rev() {
            for file in 0..=7 {
                if let Some((color, piece)) = self.piece_at(Square::new(file, rank)) {
                    write!(f, "{} ", piece_to_char(color, piece))?;
                } else {
                    write!(f, ". ")?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

/// Castling rights lost when a piece leaves or reaches `sq`.
fn castle_rights_lost(sq: Square) -> u8 {
    match (sq.file(), sq.rank()) {
        (4, 0) => WHITE_KINGSIDE | WHITE_QUEENSIDE, // e1
        (0, 0) => WHITE_QUEENSIDE,                  // a1
        (7, 0) => WHITE_KINGSIDE,                   // h1
        (4, 7) => BLACK_KINGSIDE | BLACK_QUEENSIDE, // e8
        (0, 7) => BLACK_QUEENSIDE,                  // a8
        (7, 7) => BLACK_KINGSIDE,                   // h8
        _ => EMPTY_CASTLE_RIGHTS,
    }
}

fn piece_from_char(c: char) -> Option<(Color, Piece)> {
    let color = if c.is_ascii_lowercase() {
        Color::Black
    } else {
        Color::White
    };

    match c.to_ascii_lowercase() {
        'p' => Some((color, Piece::Pawn)),
        'n' => Some((color, Piece::Knight)),
        'b' => Some((color, Piece::Bishop)),
        'r' => Some((color, Piece::Rook)),
        'q' => Some((color, Piece::Queen)),
        'k' => Some((color, Piece::King)),
        _ => None,
    }
}

fn piece_to_char(color: Color, piece: Piece) -> char {
    let res = match piece {
        Piece::Pawn => 'P',
        Piece::Knight => 'N',
        Piece::Bishop => 'B',
        Piece::Rook => 'R',
        Piece::Queen => 'Q',
        Piece::King => 'K',
    };
    if color == Color::Black {
        return res.to_ascii_lowercase();
    }
    res
}

fn parse_fen_placement(placement: &str) -> Option<[[BitBoard; 6]; 2]> {
    let mut pieces = [[BitBoard::EMPTY; 6]; 2];
    let ranks = placement.split('/');
    let control_ranks = ranks.clone().count();
    if control_ranks != 8 {
        return None;
    }

    for (str_rank, u8_rank) in ranks.zip((0..8).rev()) {
        let mut cur_file_index = 0;
        for c in str_rank.chars() {
            if let Some(i) = c.to_digit(10) {
                cur_file_index += i;
            } else {
                if cur_file_index >= 8 {
                    return None;
                }
                let (color, piece) = piece_from_char(c)?;
                let u8_file = u8::try_from(cur_file_index).ok()?;
                pieces[color as usize][piece as usize].set(Square::new(u8_file, u8_rank));
                cur_file_index += 1;
            }
        }
        if cur_file_index != 8 {
            return None;
        }
    }
    Some(pieces)
}

fn parse_fen_side_to_play(stp: &str) -> Option<Color> {
    match stp {
        "b" => Some(Color::Black),
        "w" => Some(Color::White),
        _ => None,
    }
}

fn parse_fen_castle_rights(cr: &str) -> Option<u8> {
    let mut res: u8 = EMPTY_CASTLE_RIGHTS;
    if cr.is_empty() {
        return None;
    }
    if cr == "-" {
        return Some(res);
    }
    for c in cr.chars() {
        let mask = match c {
            'K' => WHITE_KINGSIDE,
            'Q' => WHITE_QUEENSIDE,
            'k' => BLACK_KINGSIDE,
            'q' => BLACK_QUEENSIDE,
            _ => return None,
        };
        if res & mask != 0 {
            return None;
        }
        res |= mask;
    }
    Some(res)
}

fn parse_fen_en_passant(field: &str) -> Result<Option<Square>, ()> {
    if field == "-" {
        return Ok(None);
    }
    match Square::from_square_name(field) {
        Some(sq) if matches!(sq.rank(), 2 | 5) => Ok(Some(sq)),
        _ => Err(()),
    }
}

fn parse_fen_half_move(field: &str) -> Option<u16> {
    if !field.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if field.len() > 1 && field.starts_with('0') {
        return None;
    }
    field.parse::<u16>().ok()
}

fn parse_fen_full_move(field: &str) -> Option<u16> {
    match parse_fen_half_move(field) {
        Some(x) if x != 0 => Some(x),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn piece_from_char_maps_every_fen_letter() {
        let expected = [
            ('p', Piece::Pawn),
            ('n', Piece::Knight),
            ('b', Piece::Bishop),
            ('r', Piece::Rook),
            ('q', Piece::Queen),
            ('k', Piece::King),
        ];
        for (c, piece) in expected {
            assert_eq!(piece_from_char(c), Some((Color::Black, piece)));
            let upper = c.to_ascii_uppercase();
            assert_eq!(piece_from_char(upper), Some((Color::White, piece)));
        }
    }

    #[test]
    fn piece_from_char_rejects_other_characters() {
        for c in ['x', 'X', '1', '8', '/', '-', ' ', 'é', '♞'] {
            assert_eq!(piece_from_char(c), None, "accepted {c:?}");
        }
    }

    #[test]
    fn piece_to_char_is_the_inverse_of_piece_from_char() {
        for color in Color::ALL {
            for piece in Piece::ALL {
                let c = piece_to_char(color, piece);
                assert_eq!(piece_from_char(c), Some((color, piece)), "got {c:?}");
            }
        }
    }

    /// Builds a bitboard from `(file, rank)` pairs, both counted from 0.
    fn board(squares: &[(u8, u8)]) -> BitBoard {
        let mut bb = BitBoard::EMPTY;
        for &(file, rank) in squares {
            bb.set(Square::new(file, rank));
        }
        bb
    }

    #[test]
    fn placement_empty_board() {
        let pieces = parse_fen_placement("8/8/8/8/8/8/8/8");
        assert_eq!(pieces, Some([[BitBoard::EMPTY; 6]; 2]));
    }

    #[test]
    fn placement_starting_position() {
        let pieces = parse_fen_placement("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR").unwrap();
        for (color, back_rank, pawn_rank) in [(Color::White, 0, 1), (Color::Black, 7, 6)] {
            let side = pieces[color as usize];
            let pawns: Vec<_> = (0..8).map(|file| (file, pawn_rank)).collect();
            assert_eq!(side[Piece::Pawn as usize], board(&pawns));
            for (piece, files) in [
                (Piece::Rook, vec![0, 7]),
                (Piece::Knight, vec![1, 6]),
                (Piece::Bishop, vec![2, 5]),
                (Piece::Queen, vec![3]),
                (Piece::King, vec![4]),
            ] {
                let squares: Vec<_> = files.into_iter().map(|file| (file, back_rank)).collect();
                assert_eq!(side[piece as usize], board(&squares), "{color:?} {piece:?}");
            }
        }
    }

    #[test]
    fn placement_mixes_digits_and_letters() {
        // Position 3 from chessprogramming.org
        let pieces = parse_fen_placement("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8").unwrap();
        let white = pieces[Color::White as usize];
        let black = pieces[Color::Black as usize];
        assert_eq!(white[Piece::King as usize], board(&[(0, 4)]));
        assert_eq!(white[Piece::Rook as usize], board(&[(1, 3)]));
        assert_eq!(
            white[Piece::Pawn as usize],
            board(&[(1, 4), (4, 1), (6, 1)])
        );
        assert_eq!(black[Piece::King as usize], board(&[(7, 3)]));
        assert_eq!(black[Piece::Rook as usize], board(&[(7, 4)]));
        assert_eq!(
            black[Piece::Pawn as usize],
            board(&[(2, 6), (3, 5), (5, 3)])
        );
    }

    #[test]
    fn placement_rejects_unknown_letter() {
        assert_eq!(parse_fen_placement("7x/8/8/8/8/8/8/8"), None);
    }

    #[test]
    fn placement_rejects_wrong_number_of_ranks() {
        assert_eq!(parse_fen_placement(""), None);
        assert_eq!(parse_fen_placement("8/8/8/8/8/8/8"), None, "7 ranks");
        assert_eq!(parse_fen_placement("8/8/8/8/8/8/8/8/8"), None, "9 ranks");
    }

    #[test]
    fn placement_rejects_rank_too_short() {
        assert_eq!(parse_fen_placement("7/8/8/8/8/8/8/8"), None);
        assert_eq!(parse_fen_placement("rn5/8/8/8/8/8/8/8"), None);
    }

    #[test]
    fn placement_rejects_rank_too_long() {
        assert_eq!(parse_fen_placement("9/8/8/8/8/8/8/8"), None);
        assert_eq!(parse_fen_placement("8p/8/8/8/8/8/8/8"), None);
        assert_eq!(parse_fen_placement("ppppppppp/8/8/8/8/8/8/8"), None);
    }

    #[test]
    fn side_to_play_accepts_w_and_b() {
        assert_eq!(parse_fen_side_to_play("w"), Some(Color::White));
        assert_eq!(parse_fen_side_to_play("b"), Some(Color::Black));
    }

    #[test]
    fn side_to_play_rejects_anything_else() {
        for field in ["", "W", "B", "wb", "white", "-", " w", "w "] {
            assert_eq!(parse_fen_side_to_play(field), None, "accepted {field:?}");
        }
    }

    #[test]
    fn castle_rights_dash_means_none() {
        assert_eq!(parse_fen_castle_rights("-"), Some(0));
    }

    #[test]
    fn castle_rights_single_letters() {
        assert_eq!(parse_fen_castle_rights("K"), Some(0b0001));
        assert_eq!(parse_fen_castle_rights("Q"), Some(0b0010));
        assert_eq!(parse_fen_castle_rights("k"), Some(0b0100));
        assert_eq!(parse_fen_castle_rights("q"), Some(0b1000));
    }

    #[test]
    fn castle_rights_combinations() {
        assert_eq!(parse_fen_castle_rights("KQkq"), Some(0b1111));
        assert_eq!(parse_fen_castle_rights("Kq"), Some(0b1001));
        assert_eq!(parse_fen_castle_rights("Qk"), Some(0b0110));
        assert_eq!(parse_fen_castle_rights("KQ"), Some(0b0011));
        assert_eq!(parse_fen_castle_rights("kq"), Some(0b1100));
    }

    #[test]
    fn castle_rights_rejects_unknown_characters() {
        for field in ["x", "KQkx", "-K", "K-", "--", "KQ kq", "1"] {
            assert_eq!(parse_fen_castle_rights(field), None, "accepted {field:?}");
        }
    }

    #[test]
    fn castle_rights_rejects_empty_field() {
        assert_eq!(parse_fen_castle_rights(""), None);
    }

    #[test]
    fn castle_rights_rejects_duplicates() {
        for field in ["KK", "qq", "KQkqK", "KkK"] {
            assert_eq!(parse_fen_castle_rights(field), None, "accepted {field:?}");
        }
    }

    #[test]
    fn en_passant_dash_means_no_square() {
        assert_eq!(parse_fen_en_passant("-"), Ok(None));
    }

    #[test]
    fn en_passant_accepts_ranks_3_and_6() {
        assert_eq!(parse_fen_en_passant("e3"), Ok(Some(Square::new(4, 2))));
        assert_eq!(parse_fen_en_passant("d6"), Ok(Some(Square::new(3, 5))));
        // Edge files.
        assert_eq!(parse_fen_en_passant("a3"), Ok(Some(Square::new(0, 2))));
        assert_eq!(parse_fen_en_passant("h6"), Ok(Some(Square::new(7, 5))));
    }

    #[test]
    fn en_passant_rejects_valid_squares_on_other_ranks() {
        for field in ["e1", "e2", "e4", "e5", "e7", "e8"] {
            assert_eq!(parse_fen_en_passant(field), Err(()), "accepted {field:?}");
        }
    }

    #[test]
    fn en_passant_rejects_malformed_fields() {
        for field in ["", "--", "e", "e33", "i3", "E3", "3e", "e0"] {
            assert_eq!(parse_fen_en_passant(field), Err(()), "accepted {field:?}");
        }
    }

    #[test]
    fn half_move_accepts_zero_and_large_values() {
        assert_eq!(parse_fen_half_move("0"), Some(0));
        assert_eq!(parse_fen_half_move("42"), Some(42));
        assert_eq!(parse_fen_half_move("150"), Some(150));
        assert_eq!(parse_fen_half_move("65535"), Some(u16::MAX));
    }

    #[test]
    fn half_move_rejects_non_numbers() {
        // "65536" overflows u16, "-1" is negative.
        for field in ["", "-", "abc", "1a", "1.5", " 1", "-1", "65536"] {
            assert_eq!(parse_fen_half_move(field), None, "accepted {field:?}");
        }
    }

    #[test]
    fn half_move_rejects_sign_and_leading_zeros() {
        // `str::parse` accepts these, but FEN does not.
        for field in ["+5", "+0", "00", "007", "01"] {
            assert_eq!(parse_fen_half_move(field), None, "accepted {field:?}");
        }
    }

    #[test]
    fn full_move_rejects_sign_and_leading_zeros() {
        for field in ["+1", "01", "0010"] {
            assert_eq!(parse_fen_full_move(field), None, "accepted {field:?}");
        }
    }

    #[test]
    fn full_move_accepts_positive_values() {
        assert_eq!(parse_fen_full_move("1"), Some(1));
        assert_eq!(parse_fen_full_move("269"), Some(269)); // longer than u8 allows
        assert_eq!(parse_fen_full_move("65535"), Some(u16::MAX));
    }

    #[test]
    fn full_move_rejects_zero() {
        assert_eq!(parse_fen_full_move("0"), None);
    }

    #[test]
    fn full_move_rejects_non_numbers() {
        for field in ["", "-", "abc", "1a", "-1", "65536"] {
            assert_eq!(parse_fen_full_move(field), None, "accepted {field:?}");
        }
    }

    const STARTPOS: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    #[test]
    fn from_fen_parses_startpos() {
        let pos = Position::from_fen(STARTPOS).expect("startpos should parse");
        assert_eq!(
            Some(pos.pieces),
            parse_fen_placement("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR")
        );
        assert_eq!(pos.side_to_move, Color::White);
        assert_eq!(pos.castle, 0b1111);
        assert_eq!(pos.enpassant, None);
        assert_eq!(pos.halfmove, 0);
        assert_eq!(pos.fullmove, 1);
    }

    #[test]
    fn from_fen_parses_all_perft_positions() {
        // Same positions as tests/perft.rs.
        let fens = [
            STARTPOS,
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
            "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
        ];
        for fen in fens {
            assert!(Position::from_fen(fen).is_some(), "rejected {fen:?}");
        }
    }

    #[test]
    fn from_fen_reads_every_field_in_order() {
        // Black to move, partial castling, en passant, non-trivial counters.
        let fen = "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR b Kq e3 3 12";
        let pos = Position::from_fen(fen).expect("fen should parse");
        assert_eq!(pos.side_to_move, Color::Black);
        assert_eq!(pos.castle, 0b1001);
        assert_eq!(pos.enpassant, Some(Square::new(4, 2)));
        assert_eq!(pos.halfmove, 3);
        assert_eq!(pos.fullmove, 12);
    }

    #[test]
    fn from_fen_rejects_wrong_field_count() {
        let fens = [
            "",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1 extra",
        ];
        for fen in fens {
            assert_eq!(Position::from_fen(fen), None, "accepted {fen:?}");
        }
    }

    #[test]
    fn from_fen_rejects_one_bad_field() {
        // Each FEN breaks exactly one field of STARTPOS.
        let fens = [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBN w KQkq - 0 1",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR x KQkq - 0 1",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkk - 0 1",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq e4 0 1",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - +0 1",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 0",
        ];
        for fen in fens {
            assert_eq!(Position::from_fen(fen), None, "accepted {fen:?}");
        }
    }
    fn piece_on(pos: &Position, name: &str) -> Option<(Color, Piece)> {
        pos.piece_at(Square::from_square_name(name).expect("valid square name"))
    }

    #[test]
    fn piece_at_reads_startpos() {
        let pos = Position::from_fen(STARTPOS).expect("startpos should parse");
        assert_eq!(piece_on(&pos, "e1"), Some((Color::White, Piece::King)));
        assert_eq!(piece_on(&pos, "e8"), Some((Color::Black, Piece::King)));
        assert_eq!(piece_on(&pos, "d1"), Some((Color::White, Piece::Queen)));
        assert_eq!(piece_on(&pos, "a8"), Some((Color::Black, Piece::Rook)));
        assert_eq!(piece_on(&pos, "g1"), Some((Color::White, Piece::Knight)));
        assert_eq!(piece_on(&pos, "c8"), Some((Color::Black, Piece::Bishop)));
        assert_eq!(piece_on(&pos, "h7"), Some((Color::Black, Piece::Pawn)));
    }

    #[test]
    fn piece_at_is_none_on_empty_squares() {
        let pos = Position::from_fen(STARTPOS).expect("startpos should parse");
        for rank in 2..6 {
            for file in 0..8 {
                assert_eq!(pos.piece_at(Square::new(file, rank)), None);
            }
        }
    }

    #[test]
    fn piece_at_finds_every_color_and_piece() {
        let square = Square::new(4, 3); // e4
        for color in Color::ALL {
            for piece in Piece::ALL {
                let mut pos = Position::from_fen("8/8/8/8/8/8/8/8 w - - 0 1")
                    .expect("empty board should parse");
                pos.pieces[color as usize][piece as usize].set(square);
                assert_eq!(pos.piece_at(square), Some((color, piece)));
            }
        }
    }

    /// Renders `fen` through `Display`, one string per line, trailing spaces removed.
    fn display_lines(fen: &str) -> Vec<String> {
        let pos = Position::from_fen(fen).expect("valid FEN");
        let text = pos.to_string();
        text.lines().map(|l| l.trim_end().to_owned()).collect()
    }

    #[test]
    fn display_startpos() {
        let expected = [
            "r n b q k b n r",
            "p p p p p p p p",
            ". . . . . . . .",
            ". . . . . . . .",
            ". . . . . . . .",
            ". . . . . . . .",
            "P P P P P P P P",
            "R N B Q K B N R",
        ];
        assert_eq!(display_lines(STARTPOS), expected);
    }

    #[test]
    fn display_is_neither_flipped_nor_mirrored() {
        // Asymmetric on purpose: black rook a8, white king h1, white pawn b3.
        let lines = display_lines("r7/8/8/8/8/1P6/8/7K w - - 0 1");
        assert_eq!(lines[0], "r . . . . . . .");
        assert_eq!(lines[5], ". P . . . . . .");
        assert_eq!(lines[7], ". . . . . . . K");
    }
}
