# Octarine

A lightweight chess engine built on bitboards, written in Rust with no dependencies.

It is a personal project to learn Rust and chess programming, so the code favors readability over raw speed.

## Features

- Bitboard move generation, checked with [perft](https://www.chessprogramming.org/Perft)
- Principal variation search (alpha-beta) with quiescence search and repetition detection
- Move ordering: best move of the transposition table, captures, killer moves, then history
- Selective search: null-move pruning, and late move reductions adjusted by history
- Transposition table: reuses the scores of positions already searched, and tries their best move first; kept from move to move
- Iterative deepening with time management: a soft limit between depths, a hard limit inside the search
- Evaluation based on material and piece-square tables
- UCI protocol, to play in any compatible chess interface

Without a clock, the engine searches to a fixed depth.

## Strength

Elo gain of each version against the previous one, measured by playing matches with `scripts/match.sh`:

| Version | Main change | Elo gain |
|---|---|---|
| 0.2.0 | Move ordering, search depth 5 | +200 ± 35 |
| 0.2.1 | Pruning at the root | same strength, about 3 times faster |
| 0.3.0 | Quiescence search | +258 ± 37 |
| 0.3.1 | Repetition detection | +12 ± 22 (not confirmed) |
| 0.4.0 | Time management | +137 ± 39 |
| 0.5.0 | Transposition table | +182 ± 49 |
| 0.6.0 | Null-move pruning, late move reductions, principal variation search, killer moves and history | +319 ± 62 |

For reference, version 0.5.0 scored 51.5 % over 100 games against Rustic Alpha 1, rated 1549 on the CCRL Blitz list.

## Roadmap

- [x] Time management: search deeper and deeper until the time for the move is spent
- [x] Transposition table
- [x] Keep the transposition table between moves
- [x] Better move ordering: killer moves and history
- [x] Selective search: null-move pruning, principal variation search, late move reductions
- [ ] More selective search: aspiration windows, check extensions, futility pruning and static exchange evaluation
- [ ] Better evaluation: tapered evaluation, pawn structure, mobility, bishop pair, king safety
- [ ] Speed: benchmarks first, then incremental Zobrist keys, move generation without allocation, magic bitboards and a compact move encoding
- [ ] Multithreaded search

The order may change: each change is measured, and the results decide what comes next.

## Usage

```sh
cargo build --release   # the engine is target/release/octarine
cargo test              # unit tests and shallow perft
cargo perft             # deep perft
```

Add the binary as a UCI engine in your chess interface. `scripts/match.sh` plays two versions against each other to measure the Elo difference (it needs [fastchess](https://github.com/Disservin/fastchess)).

## How AI is used

I use [Claude Code](https://claude.com/claude-code) as a tutor on this project.

- **I write the engine**: board representation, move generation, search, evaluation and UCI. I also make the design decisions.
- **Claude helps me learn**: it explains concepts, gives hints, reviews my code and discusses design options. Its explanations sometimes include short snippets that end up in the code.
- **Claude writes most of the tests and tooling**: the test suite, the lint configuration and this README.
- **Claude sets up the benchmarks**: matches against previous versions of Octarine, to check that a change really makes it stronger, and against other engines of similar strength, such as Stash, Rustic or Stockfish with limited Elo.

Commits that contain work by Claude have a `Co-Authored-By: Claude` line. Without it, I wrote the engine code myself, apart from the occasional snippet mentioned above. Older commits do not always follow this rule: many of them combine my code with tests written by Claude, without saying so.

## Credits

- [Chess Programming Wiki](https://www.chessprogramming.org), the main reference for the algorithms
- Piece-square tables from Tomasz Michniewski's [Simplified Evaluation Function](https://www.chessprogramming.org/Simplified_Evaluation_Function)
- Zobrist keys generated with SplitMix64, from Sebastiano Vigna's [public domain C code](https://prng.di.unimi.it/splitmix64.c)
