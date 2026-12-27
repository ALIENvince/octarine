use crate::{
    position::Position,
    types::{CastleSide, Color, Piece},
};

const GOLDEN_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;
const SEED: u64 = 0x666F_ACAB_DEAD_BEEF;

static ZOBRIST: ZobristTable = build_table();

const fn next_state(state: u64) -> u64 {
    state.wrapping_add(GOLDEN_GAMMA)
}

struct ZobristTable {
    pieces: [[[u64; 64]; 6]; 2],
    side_to_move: u64,
    castling: [u64; 4],
    enpassant: [u64; 8],
}

///<https://prng.di.unimi.it/splitmix64.c>
const fn mix(state: u64) -> u64 {
    let mut z = (state ^ (state >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

const fn build_table() -> ZobristTable {
    let mut state = SEED;
    state = next_state(state);
    let side_to_move = mix(state);

    let mut castling = [0; 4];
    let mut i = 0;
    while i < 4 {
        state = next_state(state);
        castling[i] = mix(state);
        i += 1;
    }

    let mut enpassant = [0; 8];
    let mut i = 0;
    while i < 8 {
        state = next_state(state);
        enpassant[i] = mix(state);
        i += 1;
    }

    let mut pieces = [[[0; 64]; 6]; 2];
    let mut c = 0;
    while c < 2 {
        let mut p = 0;
        while p < 6 {
            let mut s = 0;
            while s < 64 {
                state = next_state(state);
                pieces[c][p][s] = mix(state);
                s += 1;
            }
            p += 1;
        }
        c += 1;
    }

    ZobristTable {
        pieces,
        side_to_move,
        castling,
        enpassant,
    }
}
#[must_use]
pub fn zobrist_hash(pos: &Position) -> u64 {
    let mut hash = 0;
    for color in Color::ALL {
        for piece in Piece::ALL {
            let mut bb = pos.pieces(color, piece);
            while let Some(square) = bb.pop_lowest() {
                hash ^= ZOBRIST.pieces[color as usize][piece as usize][square.index()];
            }
        }
    }

    if pos.side_to_move() == Color::Black {
        hash ^= ZOBRIST.side_to_move;
    }

    let mut i = 0;
    for color in Color::ALL {
        for side in CastleSide::ALL {
            if pos.can_castle(color, side) {
                hash ^= ZOBRIST.castling[i];
            }
            i += 1;
        }
    }

    if let Some(sq) = pos.en_passant() {
        hash ^= ZOBRIST.enpassant[sq.file() as usize];
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Expected values: output of the reference C code (`splitmix64.c`).
    #[test]
    fn splitmix64_matches_reference() {
        let cases = [
            (
                0,
                [
                    0xE220_A839_7B1D_CDAF,
                    0x6E78_9E6A_A1B9_65F4,
                    0x06C4_5D18_8009_454F,
                    0xF88B_B8A8_724C_81EC,
                ],
            ),
            (
                42,
                [
                    0xBDD7_3226_2FEB_6E95,
                    0x28EF_E333_B266_F103,
                    0x4752_6757_130F_9F52,
                    0x581C_E1FF_0E4A_E394,
                ],
            ),
        ];
        for (seed, expected) in cases {
            let mut state = seed;
            for (i, want) in expected.into_iter().enumerate() {
                state = next_state(state);
                let got = mix(state);
                assert_eq!(
                    got, want,
                    "seed {seed}, draw {i}: {got:#018X} != {want:#018X}"
                );
            }
        }
    }
}
