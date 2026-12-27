//! Tests for `zobrist_hash`: two positions share a hash if and only if they
//! have the same pieces, side to move, castling rights and en passant square.

use std::collections::{HashMap, HashSet};

use octarine::movegen::generate_moves;
use octarine::position::Position;
use octarine::zobrist::zobrist_hash;

const STARTPOS: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";

fn position(fen: &str) -> Position {
    Position::from_fen(fen).unwrap_or_else(|| panic!("invalid FEN: {fen}"))
}

fn hash(fen: &str) -> u64 {
    zobrist_hash(&position(fen))
}

#[test]
fn move_counters_are_ignored() {
    assert_eq!(
        hash("4k3/8/8/8/8/8/8/4K2R w K - 0 1"),
        hash("4k3/8/8/8/8/8/8/4K2R w K - 37 60")
    );
}

#[test]
fn side_to_move_changes_the_hash() {
    assert_ne!(
        hash("4k3/8/8/8/8/8/8/4K2R w - - 0 1"),
        hash("4k3/8/8/8/8/8/8/4K2R b - - 0 1")
    );
}

#[test]
fn all_castling_rights_combinations_differ() {
    let mut seen = HashSet::new();
    for mask in 0..16_u32 {
        let mut rights: String = "KQkq"
            .chars()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, c)| c)
            .collect();
        if rights.is_empty() {
            rights.push('-');
        }
        let fen = format!("r3k2r/8/8/8/8/8/8/R3K2R w {rights} - 0 1");
        assert!(
            seen.insert(hash(&fen)),
            "hash collision for rights {rights}"
        );
    }
}

#[test]
fn en_passant_files_differ() {
    let mut seen = HashSet::new();
    for square in ["-", "a6", "b6", "c6", "d6", "e6", "f6", "g6", "h6"] {
        let fen = format!("4k3/8/8/pppppppp/PPPPPPPP/8/8/4K3 w - {square} 0 1");
        assert!(
            seen.insert(hash(&fen)),
            "hash collision for square {square}"
        );
    }
}

/// Walks the move tree and checks the hash against the first four FEN fields,
/// which are exactly what identifies a position.
fn walk(
    pos: &Position,
    depth: u32,
    seen: &mut HashMap<u64, String>,
    keys: &mut HashMap<String, u64>,
) {
    let fen = Position::to_fen(pos);
    let key = fen.split(' ').take(4).collect::<Vec<_>>().join(" ");
    let hash = zobrist_hash(pos);

    let known_key = seen.entry(hash).or_insert_with(|| key.clone());
    assert_eq!(*known_key, key, "two positions share the hash {hash:#018X}");
    let known_hash = *keys.entry(key.clone()).or_insert(hash);
    assert_eq!(known_hash, hash, "two hashes for the position {key}");

    if depth > 0 {
        for mv in generate_moves(pos) {
            walk(&pos.make_move(mv), depth - 1, seen, keys);
        }
    }
}

#[test]
fn hash_matches_position_identity_in_the_move_tree() {
    for fen in [STARTPOS, KIWIPETE] {
        walk(&position(fen), 3, &mut HashMap::new(), &mut HashMap::new());
    }
}
