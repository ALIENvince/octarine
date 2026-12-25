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

#[must_use]
pub fn parse_position(args: &str) -> Option<Position> {
    let (left, right) = args.split_once("moves").unwrap_or((args, ""));
    let mut pos = if left.trim() == "startpos" {
        let start_fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        Position::from_fen(start_fen)?
    } else {
        let fen = left.strip_prefix("fen ")?;
        Position::from_fen(fen)?
    };

    for word in right.split_whitespace() {
        let mv = parse_move(&pos, word)?;
        pos = pos.make_move(mv);
    }
    Some(pos)
}
