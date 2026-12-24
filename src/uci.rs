use crate::movegen::generate_moves;
use crate::moves::Move;
use crate::position::Position;

#[must_use]
pub fn parse_move(pos: &Position, text: &str) -> Option<Move> {
    generate_moves(pos)
        .into_iter()
        .filter(|&mv| pos.make_move(mv).is_legal())
        .find(|&mv| mv.to_string() == text)
}
