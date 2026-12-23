use crate::attacks::{double_pushes, single_pushes};
use crate::moves::{Move, MoveKind};
use crate::position::Position;
use crate::types::{BitBoard, Color, Piece, Square};

#[must_use]
pub fn generate_moves(pos: &Position) -> Vec<Move> {
    let mut moves = Vec::new();
    pawn_moves(pos, &mut moves);
    moves
}

fn add_pawn_moves(
    kind: MoveKind,
    step: impl Fn(Square) -> Square,
    mut targets: BitBoard,
    moves: &mut Vec<Move>,
) {
    while let Some(to) = targets.pop_lowest() {
        moves.push(Move {
            from: step(to),
            to,
            kind,
        });
    }
}

fn pawn_moves(pos: &Position, moves: &mut Vec<Move>) {
    let step: fn(Square) -> Square = match pos.side_to_move() {
        Color::White => Square::south,
        Color::Black => Square::north,
    };
    let singles = single_pushes(
        pos.pieces(pos.side_to_move(), Piece::Pawn),
        pos.empty_squares(),
        pos.side_to_move(),
    );
    add_pawn_moves(MoveKind::Normal, step, singles, moves);

    let doubles = double_pushes(
        pos.pieces(pos.side_to_move(), Piece::Pawn),
        pos.empty_squares(),
        pos.side_to_move(),
    );
    add_pawn_moves(MoveKind::Double, |s| step(step(s)), doubles, moves);
}
