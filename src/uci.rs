use std::io::{self, BufRead, Write};

use crate::movegen::generate_moves;
use crate::moves::Move;
use crate::position::Position;
use crate::search::best_move;

const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const DEPTH: u8 = 4;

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
        Position::from_fen(START_FEN)?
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

/// Reads UCI commands from `input` and answers on `output` until `quit`.
///
/// # Errors
///
/// Returns an error if reading or writing fails.
///
/// # Panics
///
/// Panics if `START_FEN` is invalid, which would be a bug.
pub fn run(input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    let mut pos = Position::from_fen(START_FEN).expect("Valid FEN");

    for line in input.lines() {
        let line = line?;
        let (cmd, arg) = line.split_once(' ').unwrap_or((&line, ""));
        match cmd {
            "quit" => return Ok(()),
            "uci" => {
                writeln!(output, "id name octarine {}", env!("CARGO_PKG_VERSION"))?;
                writeln!(output, "uciok")?;
            }
            "isready" => {
                writeln!(output, "readyok")?;
            }
            "position" => {
                if let Some(new_pos) = parse_position(arg) {
                    pos = new_pos;
                } else {
                    writeln!(output, "info string invalid position")?;
                }
            }
            "go" => {
                if let Some(mv) = best_move(&pos, DEPTH) {
                    writeln!(output, "bestmove {mv}")?;
                } else {
                    writeln!(output, "bestmove 0000")?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}
