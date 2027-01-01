//! Tests for the UCI module.

use std::io::{BufRead, BufReader, Write, pipe};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use octarine::moves::{Move, MoveKind};
use octarine::position::Position;
use octarine::types::{CastleSide, Piece, Square};
use octarine::uci::{parse_move, parse_position, run};

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

fn parse(fen: &str, text: &str) -> Option<Move> {
    parse_move(&Position::from_fen(fen).expect("valid FEN"), text)
}

fn kind(fen: &str, text: &str) -> Option<MoveKind> {
    parse(fen, text).map(|mv| mv.kind)
}

#[test]
fn parse_move_finds_the_squares_and_the_kind() {
    let sq = |name| Square::from_square_name(name).expect("valid square name");
    let expected = Move {
        from: sq("e2"),
        to: sq("e4"),
        kind: MoveKind::Double,
    };
    assert_eq!(parse(START, "e2e4"), Some(expected));
    assert_eq!(kind(START, "g1f3"), Some(MoveKind::Normal));
}

#[test]
fn parse_move_depends_on_the_position() {
    // The same text is castling with a king on e1, a plain move with a rook.
    let king = "4k3/8/8/8/8/8/8/4K2R w K - 0 1";
    let rook = "4k3/8/8/8/8/8/K7/4R3 w - - 0 1";
    assert_eq!(kind(king, "e1g1"), Some(MoveKind::Castle(CastleSide::King)));
    assert_eq!(kind(rook, "e1g1"), Some(MoveKind::Normal));
}

#[test]
fn parse_move_reads_en_passant_and_promotions() {
    let en_passant = "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1";
    assert_eq!(kind(en_passant, "e5d6"), Some(MoveKind::EnPassant));

    let promotion = "8/P6k/8/8/8/8/8/K7 w - - 0 1";
    let queen = MoveKind::Promotion(Piece::Queen);
    let knight = MoveKind::Promotion(Piece::Knight);
    assert_eq!(kind(promotion, "a7a8q"), Some(queen));
    assert_eq!(kind(promotion, "a7a8n"), Some(knight));
    assert_eq!(parse(promotion, "a7a8"), None, "the piece is required");
}

#[test]
fn parse_move_rejects_anything_that_is_not_a_legal_move() {
    for text in [
        "e2d6", "e2e5", "e7e5", "", "e2", "E2E4", "e2e4q", "blabla", "é♞",
    ] {
        assert_eq!(parse(START, text), None, "accepted {text:?}");
    }
}

#[test]
fn parse_move_rejects_a_pinned_piece() {
    let fen = "k3r3/8/8/8/8/8/4B3/4K3 w - - 0 1";
    assert_eq!(parse(fen, "e2d3"), None);
}

/// Runs `parse_position` and returns the FEN of the result, easier to compare.
fn position_fen(args: &str) -> Option<String> {
    parse_position(args).map(|game| Position::to_fen(game.position()))
}

#[test]
fn parse_position_reads_the_starting_position() {
    assert_eq!(position_fen("startpos").as_deref(), Some(START));
}

#[test]
fn parse_position_plays_the_moves_in_order() {
    let expected = "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6 0 2";
    let actual = position_fen("startpos moves e2e4 e7e5");
    assert_eq!(actual.as_deref(), Some(expected));
}

#[test]
fn parse_position_reads_a_fen() {
    let fen = "4k3/8/8/8/8/8/8/4K2R w K - 0 1";
    let actual = position_fen(&format!("fen {fen}"));
    assert_eq!(actual.as_deref(), Some(fen));
}

#[test]
fn parse_position_plays_moves_after_a_fen() {
    let actual = position_fen("fen 4k3/8/8/8/8/8/8/4K2R w K - 0 1 moves e1g1");
    assert_eq!(actual.as_deref(), Some("4k3/8/8/8/8/8/8/5RK1 b - - 1 1"));
}

#[test]
fn parse_position_records_one_hash_per_position() {
    let game = parse_position("startpos moves g1f3 g8f6 f3g1 f6g8").expect("valid position");
    let history = game.history();
    assert_eq!(history.len(), 5);
    assert_eq!(history[0], history[4]);
}

#[test]
fn parse_position_accepts_an_empty_move_list() {
    assert_eq!(position_fen("startpos moves").as_deref(), Some(START));
}

#[test]
fn parse_position_rejects_the_whole_list_if_one_move_is_illegal() {
    for args in [
        "startpos moves e2e5",
        "startpos moves e2e4 e2e4",
        "startpos moves e2e4 blabla e7e5",
    ] {
        assert_eq!(position_fen(args), None, "accepted {args:?}");
    }
}

#[test]
fn parse_position_rejects_an_invalid_start() {
    for args in ["", "blabla", "fen", "fen blabla", "moves e2e4"] {
        assert_eq!(position_fen(args), None, "accepted {args:?}");
    }
}

/// Sends `input` to the engine and returns the lines it answers.
///
/// `quit` interrupts a running search: to get a complete one, let `input` end after `go`.
fn talk(input: &str) -> Vec<String> {
    let mut output = Vec::new();
    run(input.as_bytes(), &mut output).expect("writing to a Vec cannot fail");
    let text = String::from_utf8(output).expect("the engine writes valid UTF-8");
    text.lines().map(String::from).collect()
}

/// Returns the move of the only `bestmove` line in the answer to `input`.
fn answered_move(input: &str) -> String {
    let lines = talk(input);
    let moves: Vec<&str> = lines
        .iter()
        .filter_map(|line| line.strip_prefix("bestmove "))
        .collect();
    assert_eq!(moves.len(), 1, "expected one bestmove in {lines:?}");
    moves[0].to_string()
}

#[test]
fn run_introduces_itself() {
    let lines = talk("uci\nquit\n");
    assert!(
        lines.iter().any(|line| line.starts_with("id name ")),
        "{lines:?}"
    );
    assert!(
        lines.iter().any(|line| line.starts_with("id author ")),
        "{lines:?}"
    );
    assert_eq!(lines.last().map(String::as_str), Some("uciok"));
}

#[test]
fn run_answers_isready() {
    assert_eq!(talk("isready\nquit\n"), ["readyok"]);
}

#[test]
fn run_stops_at_quit_or_at_the_end_of_the_input() {
    assert_eq!(talk("isready\nquit\nisready\n"), ["readyok"]);
    assert_eq!(talk("isready"), ["readyok"]);
}

#[test]
fn run_ignores_unknown_commands_and_empty_lines() {
    assert_eq!(talk("\nblabla\nucinewgame\nisready\nquit\n"), ["readyok"]);
}

#[test]
fn run_plays_a_legal_move_from_the_starting_position() {
    let text = answered_move("go movetime 1000\nquit\n");
    assert!(parse(START, &text).is_some(), "illegal move {text:?}");
}

#[test]
fn run_stops_at_the_requested_depth() {
    // White mates in two with Ra6 only: three plies are needed to see it.
    let fen = "kbK5/pp6/1P6/8/8/8/8/R7 w - - 0 1";
    let play = |go: &str| answered_move(&format!("position fen {fen}\n{go}\n"));
    assert_ne!(play("go depth 1"), "a1a6");
    assert_eq!(play("go depth 3"), "a1a6");
}

#[test]
fn run_respects_the_depth_and_the_time_together() {
    // Loose on purpose: test machines can be slow.
    let limit = Duration::from_secs(5);
    for go in ["go depth 1 movetime 60000", "go depth 64 movetime 50"] {
        let start = Instant::now();
        let text = answered_move(&format!("{go}\n"));
        assert!(parse(START, &text).is_some(), "illegal move {text:?}");
        assert!(start.elapsed() < limit, "{go} took {:?}", start.elapsed());
    }
}

#[test]
fn run_searches_the_position_it_received() {
    // White takes the undefended queen.
    let fen = "4k3/8/8/3q4/8/8/8/3RK3 w - - 0 1";
    assert_eq!(answered_move(&format!("position fen {fen}\ngo\n")), "d1d5");
}

#[test]
fn run_plays_the_moves_of_the_position_command() {
    // After e2e4 it is Black's turn, so the answer must be a black move.
    let after = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1";
    let text = answered_move("position startpos moves e2e4\ngo\n");
    assert!(parse(after, &text).is_some(), "illegal move {text:?}");
}

#[test]
fn run_answers_the_null_move_when_there_is_no_legal_move() {
    // Checkmate, then stalemate.
    for fen in [
        "R5k1/5ppp/8/8/8/8/8/4K3 b - - 0 1",
        "k7/2Q5/8/8/8/8/8/4K3 b - - 0 1",
    ] {
        let text = answered_move(&format!("position fen {fen}\ngo\n"));
        assert_eq!(text, "0000", "{fen}");
    }
}

#[test]
fn run_searches_again_after_a_new_game() {
    let mut lines = talk("position startpos\ngo\nucinewgame\nposition startpos\ngo\n");
    lines.retain(|line| line.starts_with("bestmove "));
    assert_eq!(lines.len(), 2);
    // Nothing learnt in the first game may change the second one.
    assert_eq!(lines[0], lines[1]);
}

/// Returns the `info depth` lines of the answer to `input`.
fn info_lines(input: &str) -> Vec<String> {
    let mut lines = talk(input);
    lines.retain(|line| line.starts_with("info depth "));
    lines
}

#[test]
fn run_reports_each_depth_before_the_best_move() {
    let lines = talk("go depth 3\n");
    assert_eq!(lines.len(), 4, "{lines:?}");
    for (line, depth) in lines.iter().zip(1..=3) {
        let start = format!("info depth {depth} score cp ");
        assert!(line.starts_with(&start), "{line:?}");
        let (_, time) = line.split_once(" time ").expect("the line has a time");
        assert!(time.parse::<u64>().is_ok(), "{line:?}");
    }
    assert!(lines[3].starts_with("bestmove "), "{lines:?}");
}

#[test]
fn run_reports_a_mate_in_moves() {
    // White mates in two with Ra6.
    let lines = info_lines("position fen kbK5/pp6/1P6/8/8/8/8/R7 w - - 0 1\ngo depth 4\n");
    let last = lines.last().expect("at least one depth is reported");
    assert!(last.starts_with("info depth 4 score mate 2 "), "{last:?}");
}

#[test]
fn run_reports_the_first_depth_even_without_time() {
    let lines = info_lines("go movetime 0\nquit\n");
    assert!(
        lines
            .first()
            .is_some_and(|line| line.starts_with("info depth 1 ")),
        "{lines:?}"
    );
}

#[test]
fn run_reports_nothing_when_there_is_no_legal_move() {
    let lines = info_lines("position fen 7k/5Q2/6K1/8/8/8/8/8 b - - 0 1\ngo depth 3\n");
    assert!(lines.is_empty(), "{lines:?}");
}

#[test]
fn run_keeps_answering_after_stop() {
    let lines = talk("stop\nisready\nquit\n");
    assert!(
        lines.iter().any(|line| line == "readyok"),
        "stop must not end the program: {lines:?}"
    );
}

#[test]
fn run_stops_the_search_at_quit() {
    // Depth 64 would take ages: only `quit` can end it.
    let text = answered_move("go depth 64\nquit\n");
    assert!(parse(START, &text).is_some(), "illegal move {text:?}");
}

#[test]
fn run_stops_each_search_at_stop() {
    let (engine_input, mut to_engine) = pipe().expect("a pipe can be created");
    let (from_engine, engine_output) = pipe().expect("a pipe can be created");

    thread::scope(|s| {
        s.spawn(move || run(BufReader::new(engine_input), engine_output));
        let mut lines = BufReader::new(from_engine).lines();
        let mut next_line = || lines.next().expect("the engine answers").expect("UTF-8");

        // Twice: the first `stop` must not cut the second search short.
        for _ in 0..2 {
            writeln!(to_engine, "ucinewgame\ngo depth 64").expect("the engine listens");
            for depth in 1..=4 {
                let line = next_line();
                let start = format!("info depth {depth} ");
                assert!(line.starts_with(&start), "stopped too early: {line:?}");
            }
            writeln!(to_engine, "stop").expect("the engine listens");

            let mut line = next_line();
            while line.starts_with("info ") {
                line = next_line();
            }
            let text = line.strip_prefix("bestmove ").expect("a best move");
            assert!(parse(START, text).is_some(), "illegal move {text:?}");
        }
        writeln!(to_engine, "quit").expect("the engine listens");
    });
}

#[test]
fn run_waits_for_stop_before_answering_go_infinite() {
    let (engine_input, mut to_engine) = pipe().expect("a pipe can be created");
    let (from_engine, engine_output) = pipe().expect("a pipe can be created");

    thread::scope(|s| {
        s.spawn(move || run(BufReader::new(engine_input), engine_output));
        let (line_sender, lines) = mpsc::channel();
        s.spawn(move || {
            for line in BufReader::new(from_engine).lines() {
                let _ = line_sender.send(line.expect("UTF-8"));
            }
        });

        // Checkmate: the search is over at once, the answer must still wait.
        let fen = "7k/6Q1/6K1/8/8/8/8/8 b - - 0 1";
        writeln!(to_engine, "position fen {fen}\ngo infinite").expect("the engine listens");
        let early = lines.recv_timeout(Duration::from_millis(300));
        writeln!(to_engine, "stop\nquit").expect("the engine listens");

        assert!(early.is_err(), "answered before stop: {early:?}");
        let answer = lines.recv_timeout(Duration::from_secs(5));
        assert_eq!(answer.as_deref(), Ok("bestmove 0000"));
    });
}
