use crate::attacks::{
    bishop_attacks, double_pushes, king_attacks, knight_attacks, pawn_captures, queen_attacks,
    rook_attacks, single_pushes,
};
use crate::moves::{Move, MoveKind};
use crate::position::Position;
use crate::types::{BitBoard, CastleSide, Color, Piece, Square};

const KING_FILE: u8 = 4; // e file
type Step = fn(Square) -> Square;

#[must_use]
pub fn generate_moves(pos: &Position) -> Vec<Move> {
    let mut moves = Vec::new();
    pawn_moves(pos, &mut moves);
    piece_moves(pos, Piece::Knight, knight_attacks, &mut moves);
    piece_moves(pos, Piece::King, king_attacks, &mut moves);
    piece_moves(
        pos,
        Piece::Rook,
        |s| rook_attacks(s, pos.occupied()),
        &mut moves,
    );
    piece_moves(
        pos,
        Piece::Bishop,
        |s| bishop_attacks(s, pos.occupied()),
        &mut moves,
    );
    piece_moves(
        pos,
        Piece::Queen,
        |s| queen_attacks(s, pos.occupied()),
        &mut moves,
    );
    castle_moves(pos, &mut moves, CastleSide::King);
    castle_moves(pos, &mut moves, CastleSide::Queen);
    moves
}

fn add_pawn_moves(
    kind: MoveKind,
    step: impl Fn(Square) -> Square,
    mut targets: BitBoard,
    moves: &mut Vec<Move>,
) {
    while let Some(to) = targets.pop_lowest() {
        if to.rank() == 0 || to.rank() == 7 {
            for piece in [Piece::Knight, Piece::Bishop, Piece::Rook, Piece::Queen] {
                moves.push(Move {
                    from: step(to),
                    to,
                    kind: MoveKind::Promotion(piece),
                });
            }
        } else {
            moves.push(Move {
                from: step(to),
                to,
                kind,
            });
        }
    }
}

fn pawn_moves(pos: &Position, moves: &mut Vec<Move>) {
    let step: Step = match pos.side_to_move() {
        Color::White => Square::south,
        Color::Black => Square::north,
    };
    let singles = single_pushes(
        pos.own_pieces(Piece::Pawn),
        pos.empty_squares(),
        pos.side_to_move(),
    );
    add_pawn_moves(MoveKind::Normal, step, singles, moves);

    let doubles = double_pushes(
        pos.own_pieces(Piece::Pawn),
        pos.empty_squares(),
        pos.side_to_move(),
    );
    add_pawn_moves(MoveKind::Double, |s| step(step(s)), doubles, moves);

    let (west, east) = pawn_captures(
        pos.own_pieces(Piece::Pawn),
        pos.occupied_by(pos.side_to_move().opposite()),
        pos.side_to_move(),
    );

    let (west_step, east_step): (Step, Step) = match pos.side_to_move() {
        Color::White => (Square::south_east, Square::south_west),
        Color::Black => (Square::north_east, Square::north_west),
    };

    add_pawn_moves(MoveKind::Normal, west_step, west, moves);
    add_pawn_moves(MoveKind::Normal, east_step, east, moves);

    if let Some(sq) = pos.en_passant() {
        let mut target = BitBoard::EMPTY;
        target.set(sq);
        let (ep_west, ep_east) =
            pawn_captures(pos.own_pieces(Piece::Pawn), target, pos.side_to_move());
        add_pawn_moves(MoveKind::EnPassant, west_step, ep_west, moves);
        add_pawn_moves(MoveKind::EnPassant, east_step, ep_east, moves);
    }
}

fn piece_moves(
    pos: &Position,
    piece: Piece,
    attacks: impl Fn(Square) -> BitBoard,
    moves: &mut Vec<Move>,
) {
    let mut pieces = pos.own_pieces(piece);
    while let Some(from) = pieces.pop_lowest() {
        let mut targets = attacks(from) & !pos.occupied_by(pos.side_to_move());
        while let Some(to) = targets.pop_lowest() {
            moves.push(Move {
                from,
                to,
                kind: MoveKind::Normal,
            });
        }
    }
}

fn castle_moves(pos: &Position, moves: &mut Vec<Move>, side: CastleSide) {
    let (empty_files, safe_files, to_file): (&[u8], &[u8], u8) = match side {
        CastleSide::King => (&[5, 6], &[4, 5, 6], 6),
        CastleSide::Queen => (&[1, 2, 3], &[2, 3, 4], 2),
    };
    let color = pos.side_to_move();
    let rank = match color {
        Color::White => 0,
        Color::Black => 7,
    };
    if !pos.can_castle(color, side) {
        return;
    }
    let empty = pos.empty_squares();
    if !empty_files
        .iter()
        .all(|&file| empty.contains(Square::new(file, rank)))
    {
        return;
    }
    if safe_files
        .iter()
        .any(|&file| pos.is_square_attacked(Square::new(file, rank), color.opposite()))
    {
        return;
    }
    moves.push(Move {
        from: Square::new(KING_FILE, rank),
        to: Square::new(to_file, rank),
        kind: MoveKind::Castle(side),
    });
}
