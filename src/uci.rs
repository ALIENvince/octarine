use std::io::{self, BufRead, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;
use std::{thread, time};

use crate::engine::{Engine, START_FEN};
use crate::eval::Score;
use crate::game::Game;
use crate::movegen::generate_moves;
use crate::moves::Move;
use crate::position::Position;
use crate::search::{Limits, MATE, MATE_THRESHOLD, iterative_deepening};
use crate::types::Color;

const DEPTH: u8 = 5;
const MAX_DEPTH: u8 = 64;

fn millis(ms: i64) -> Duration {
    Duration::from_millis(u64::try_from(ms).unwrap_or(0))
}

#[must_use]
pub fn go_budget(args: &str, side: Color) -> Option<Limits> {
    if let Some(movetime) = go_value(args, "movetime") {
        return Some(Limits {
            soft: millis(movetime),
            hard: millis(movetime),
        });
    }

    let (time, inc) = match side {
        Color::White => (go_value(args, "wtime"), go_value(args, "winc")),
        Color::Black => (go_value(args, "btime"), go_value(args, "binc")),
    };
    let time = time?;
    let inc = inc.unwrap_or(0);

    let soft = time / 40 + inc / 2;
    let hard = (soft * 4).min(time / 2);
    let soft = soft.min(hard);

    Some(Limits {
        soft: millis(soft),
        hard: millis(hard),
    })
}

fn go_value(args: &str, name: &str) -> Option<i64> {
    let mut words = args.split_whitespace();
    words.find(|&word| word == name)?;
    let time_word = words.next()?;

    time_word.parse().ok()
}

fn go_depth(args: &str) -> Option<u8> {
    let depth = go_value(args, "depth")?;
    u8::try_from(depth.clamp(1, i64::from(MAX_DEPTH))).ok()
}

fn score_to_uci(score: Score) -> String {
    if score >= MATE_THRESHOLD {
        let mate = (MATE - score + 1) / 2;
        return format!("mate {mate}");
    }
    if score <= -MATE_THRESHOLD {
        let mate = (-MATE - score) / 2;
        return format!("mate {mate}");
    }
    format!("cp {score}")
}

#[must_use]
pub fn parse_move(pos: &Position, text: &str) -> Option<Move> {
    generate_moves(pos)
        .into_iter()
        .filter(|&mv| pos.make_move(mv).is_legal())
        .find(|&mv| mv.to_string() == text)
}

#[must_use]
pub fn parse_position(args: &str) -> Option<Game> {
    let (left, right) = args.split_once("moves").unwrap_or((args, ""));
    let pos = if left.trim() == "startpos" {
        Position::from_fen(START_FEN)?
    } else {
        let fen = left.strip_prefix("fen ")?;
        Position::from_fen(fen)?
    };
    let mut game = Game::new(pos);

    for word in right.split_whitespace() {
        let mv = parse_move(game.position(), word)?;
        game.play(mv);
    }

    Some(game)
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
pub fn run(input: impl BufRead + Send, mut output: impl Write) -> io::Result<()> {
    let stop_atomic = AtomicBool::new(false);
    let ptr_stop_atomic = &stop_atomic;

    thread::scope(|s| {
        let mut engine = Engine::new();

        let (tx, rx) = mpsc::channel();
        s.spawn(move || {
            for line in input.lines() {
                let is_quit = matches!(&line, Ok(cmd) if cmd.trim() == "quit");
                let is_stop = matches!(&line, Ok(cmd) if cmd.trim() == "stop");
                let is_go = matches!(&line, Ok(cmd) if cmd.starts_with("go"));
                if is_go {
                    ptr_stop_atomic.store(false, Ordering::Relaxed);
                }
                if is_stop || is_quit {
                    ptr_stop_atomic.store(true, Ordering::Relaxed);
                }
                if tx.send(line).is_err() || is_quit {
                    break;
                }
            }
        });

        for line in rx {
            let line = line?;
            let (cmd, arg) = line.split_once(' ').unwrap_or((&line, ""));
            match cmd {
                "quit" => return Ok(()),
                "uci" => {
                    writeln!(
                        output,
                        "id name octarine {}\nid author ALIEN",
                        env!("CARGO_PKG_VERSION")
                    )?;
                    writeln!(output, "uciok")?;
                }
                "isready" => {
                    writeln!(output, "readyok")?;
                }
                "ucinewgame" => {
                    engine.table.clear();
                    engine.quiet_history.fill([[0; 64]; 64]);
                }
                "position" => {
                    if let Some(new_game) = parse_position(arg) {
                        engine.game = new_game;
                    } else {
                        writeln!(output, "info string invalid position")?;
                    }
                }
                "go" => {
                    let side = engine.game.position().side_to_move();
                    engine.decay_history();

                    let budget = go_budget(arg, side);
                    let is_infinite = arg.split_whitespace().any(|opt| opt == "infinite");

                    let max_depth = if let Some(depth) = go_depth(arg) {
                        depth
                    } else if budget.is_none() && !is_infinite {
                        DEPTH
                    } else {
                        MAX_DEPTH
                    };

                    let mv = iterative_deepening(
                        &engine.game,
                        max_depth,
                        budget.as_ref(),
                        &mut engine.table,
                        &mut engine.quiet_history,
                        ptr_stop_atomic,
                        |report| {
                            let _ = writeln!(
                                output,
                                "info depth {} score {} time {}",
                                report.depth,
                                score_to_uci(report.score),
                                report.elapsed.as_millis()
                            );
                        },
                    );

                    let ten_ms = time::Duration::from_millis(10);

                    while is_infinite && !ptr_stop_atomic.load(Ordering::Relaxed) {
                        thread::sleep(ten_ms);
                    }

                    if let Some(mv) = mv {
                        writeln!(output, "bestmove {mv}")?;
                    } else {
                        writeln!(output, "bestmove 0000")?;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_to_uci_writes_centipawns() {
        assert_eq!(score_to_uci(0), "cp 0");
        assert_eq!(score_to_uci(35), "cp 35");
        assert_eq!(score_to_uci(-120), "cp -120");
    }

    #[test]
    fn score_to_uci_counts_our_mates_in_moves() {
        assert_eq!(score_to_uci(MATE - 1), "mate 1");
        assert_eq!(score_to_uci(MATE - 3), "mate 2");
        assert_eq!(score_to_uci(MATE - 5), "mate 3");
    }

    #[test]
    fn score_to_uci_writes_negative_mates_when_we_are_mated() {
        assert_eq!(score_to_uci(-MATE + 2), "mate -1");
        assert_eq!(score_to_uci(-MATE + 4), "mate -2");
    }
}
