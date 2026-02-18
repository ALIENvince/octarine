#[derive(Copy)]
enum Color {
    White,
    Black
}

enum CastlingRights{
    White(bool),
    Black(bool)
}

enum Piece {
    Pawn,
    Rook,
    Knight,
    Bishop,
    Queen,
    King,
}

type Square = u8;

struct Move {
    from: Square,
    to: Square,
    promo: Option<Piece>,
    flags: u8,
    piece_moved: Piece,
    piece_capture: Piece,
}

struct Board {
    // White bitboards
    white_pawns: u64,
    white_rooks: u64,
    white_knights: u64,
    white_bishops: u64,
    white_queen: u64,
    white_king: u64,
    white_pieces: u64,
    // Black bitboards
    black_pawns: u64,
    black_rooks: u64,
    black_knights: u64,
    black_bishops: u64,
    black_queen: u64,
    black_king: u64,
    black_pieces: u64,
    // Misc configs
    all_pieces: u64,
    side_to_move: Color,
    en_passant_square: Option<Square>,
    clock_half_move: u32,
    clock_full_move: u32,
}

impl Board {
    pub fn is_occupied(&self, square: Square) -> bool {
        (self.all_pieces >> square) & 1 != 0
    }

    pub fn piece_at(&self, square: Square) -> Option<Piece> {
        if !self.is_occupied(square) {
            return None
        }
        Some(Piece::Rook)
    }

    pub fn is_ally_piece(&self, square: Square, color: Color) -> bool {
        match color {
            Color::White => (self.white_pieces >> square) & 1 != 0,
            Color::Black => (self.black_pieces >> square) & 1 != 0,
        }
    }

    pub fn is_enemy_piece(&self, square: Square, color: Color) -> bool {
        match color {
            Color::Black => (self.white_pieces >> square) & 1 != 0,
            Color::White => (self.black_pieces >> square) & 1 != 0,
        }
    }

    fn generate_pseudo_legal_moves(&self, moves: &mut Vec<Move>) {
        match self.side_to_move {
            Color::White => self.generate_pseudo_legal_moves_color(Color::White, moves),
            Color::Black => self.generate_pseudo_legal_moves_color(Color::Black, moves),
        }
    }

    fn generate_pseudo_legal_moves_color(&self, color: Color, moves: &mut Vec<Move>) {
        self.gen_pawn_moves(color, moves);
        self.gen_knight_moves(color, moves);
        self.gen_bishop_moves(color, moves);
        self.gen_rook_moves(color, moves);
        self.gen_queen_moves(color, moves);
        self.gen_king_moves(color, moves);
    }

    fn gen_pawn_moves(&self, color: Color, moves: &Vec<Move>) {}
    fn gen_knight_moves(&self, color: Color, moves: &Vec<Move>) {}
    fn gen_bishop_moves(&self, color: Color, moves: &Vec<Move>) {}
    fn gen_rook_moves(&self, color: Color, moves: &Vec<Move>) {}
    fn gen_queen_moves(&self, color: Color, moves: &Vec<Move>) {}
    fn gen_king_moves(&self, color: Color, moves: &Vec<Move>) {}
}

fn main() {
    println!("hello");
}

#[cfg(test)]
mod tests;
