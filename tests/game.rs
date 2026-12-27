//! Tests for `Game`: the history holds one hash per position reached, the
//! starting position first and the current one last.

use octarine::game::Game;
use octarine::position::Position;
use octarine::uci::parse_move;
use octarine::zobrist::zobrist_hash;

const STARTPOS: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

fn new_game() -> Game {
    Game::new(Position::from_fen(STARTPOS).expect("valid FEN"))
}

fn play_all(game: &mut Game, moves: &[&str]) {
    for text in moves {
        let mv = parse_move(game.position(), text).expect("legal move");
        game.play(mv);
    }
}

#[test]
fn new_game_records_the_starting_position() {
    let game = new_game();
    assert_eq!(Position::to_fen(game.position()), STARTPOS);
    assert_eq!(game.history(), [zobrist_hash(game.position())]);
}

#[test]
fn play_updates_the_position_and_appends_its_hash() {
    let mut game = new_game();
    let mut expected = vec![zobrist_hash(game.position())];
    for text in ["e2e4", "e7e5", "g1f3"] {
        play_all(&mut game, &[text]);
        expected.push(zobrist_hash(game.position()));
        assert_eq!(game.history(), expected);
    }
    assert_eq!(
        Position::to_fen(game.position()),
        "rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2"
    );
}

#[test]
fn a_repeated_position_appears_twice_in_the_history() {
    let mut game = new_game();
    play_all(&mut game, &["g1f3", "g8f6", "f3g1", "f6g8"]);
    let history = game.history();
    assert_eq!(history.len(), 5);
    assert_eq!(history[0], history[4]);
    assert!(!history[1..4].contains(&history[0]));
}
