# Octarine

Octarine is a chess engine I'm writing in Rust, to learn the language and how chess engines work.

I started with the rules, then made it able to play a full game, and now I'm making it stronger.
For now I want the code to be easy for me to read. Making it faster comes later.

The name comes from the eighth colour in Terry Pratchett's Discworld, and from the Octarine Core in Dota 2, which I play a lot.

Octarine also plays on Lichess, as [OctarineCore](https://lichess.org/@/OctarineCore), when I have the bot running.

Looking for a sparring partner, for you or for your engine? Feel free to clone the repo and play against Octarine at home: see [Usage](#usage).

## How I work

I add one thing at a time, and I always go through the same loop:

1. **Look for an idea**: what is Octarine missing, and how do other engines do it?
2. **Implement it**: I write my own version, then it has to pass the tests.
3. **Benchmark it**: the new version plays against the old one, usually 200 games.
4. **Decide**: keep it, change it or try again later. Then back to step 1.

From time to time, I also play against other engines to see where Octarine stands.

## Strength

About 2150 to 2200 on the CCRL Blitz scale. This is my own estimate, from 300 games against Stash v14, BBC 1.1 and Fatalii 0.4.0.

Latest results against other engines, 100 games each, 10 seconds + 0.1 per move:

| Opponent | CCRL Blitz | Wins | Draws | Losses | Elo difference |
|---|---|---|---|---|---|
| Stash v14 | 2057 | 62 | 10 | 28 | +123 ± 69 |
| BBC 1.1 | 2018 | 74 | 18 | 8 | +275 ± 78 |
| Fatalii 0.4.0 | 2002 | 64 | 13 | 23 | +151 ± 70 |
| Rustic, development version | not rated | 75 | 11 | 14 | +246 ± 81 |

Rustic was played by a slightly older version of Octarine.

Version 0.7.0 is 246 ± 56 Elo stronger than 0.6.0, measured over 200 games.

What each technique brought, new version against old version:

| Technique | Elo gain | Better? |
|---|---|---|
| Quiescence search | +258 ± 37 | > 99 % |
| Tapered evaluation (PeSTO) | +249 ± 57 | > 99 % |
| Move ordering | +200 ± 35 | > 99 % |
| Null-move pruning | +186 ± 42 | > 99 % |
| Transposition table | +182 ± 49 | > 99 % |
| Time management | +137 ± 39 | > 99 % |
| Piece-square tables | +100 ± 27 | > 99 % |
| Killer moves, and table kept between moves | +44 ± 37 | 99 % |
| Principal variation search | +35 ± 38 | 96 % |
| Late move reductions | +28 ± 39 | 92 % |
| Reductions adjusted by history | +28 ± 41 | 91 % |
| Passed pawns | +23 ± 41 | 86 % |
| Answering checks in quiescence | +21 ± 41 | 84 % |
| Pawn structure | +19 ± 41 | 82 % |
| Repetition detection | +12 ± 22 | 86 % |
| Logarithmic reductions | +10 ± 41 | 68 % |
| History kept between moves | +7 ± 38 | 64 % |
| Keeping the best move when time runs out | -24 ± 39 | 11 % |

*Better?* is the probability that the change really makes the engine stronger. You can't just add these numbers up: Octarine plays against itself here, and each gain depends on what was already in the engine.

The last one looks bad, but 200 games can't measure such a small change. I kept it because it costs almost nothing, and because Stockfish preferred the new move more often than the old one when I compared them on 163 positions.

## Roadmap

Where I come from, and where I'm going. I don't really know what I'm going to implement next: it depends on what brings the most right away, or just on what I feel like doing.

I restarted from scratch in early December 2026. The dates show when each step was working.

**1. The rules** ✅
- [x] Board, bitboards and FEN *(Dec 17)*
- [x] Moves of every piece, castling, en passant, promotion *(Dec 23)*
- [x] Legal moves, checked with perft *(Dec 24)*

**2. Playing a game** ✅
- [x] First evaluation: material, then piece-square tables *(Dec 24 and 25)*
- [x] First search: negamax, then alpha-beta *(Dec 24 and 25)*
- [x] UCI protocol, to play in a chess interface *(Dec 25)*
- [x] Zobrist hashing: a 64-bit key for each position *(Dec 27)*
- [x] Repetition detection and time management *(Dec 27 and 28)*
- [x] Analysis in a chess interface: score at each depth, fixed depth or time, infinite search until `stop` *(Dec 31 and Jan 1)*

**3. A better search** (in progress)
- [x] Move ordering: captures, killer moves, history *(Dec 26 to 29)*
- [x] Quiescence search *(Dec 26)*
- [x] Transposition table *(Dec 29)*
- [x] Null-move pruning *(Dec 29)*
- [x] Principal variation search (PVS) *(Dec 30)*
- [x] Late move reductions *(Dec 30)*
- [ ] Late move pruning and futility pruning
- [ ] Static exchange evaluation
- [ ] Aspiration windows, check and singular extensions

**4. A better evaluation** (in progress)
- [x] Tapered evaluation with the PeSTO tables: one score for the middlegame, one for the endgame *(Dec 30, +249 Elo)*
- [x] Passed pawns and pawn structure *(Dec 30 and 31)*
- [ ] Mobility and bishop pair
- [ ] Threats
- [ ] King safety
- [ ] Automatic tuning of all the values

**5. Speed** (later)
- [ ] Incremental Zobrist hashing, no allocation, magic bitboards
- [ ] Multithreading

## Usage

```sh
cargo build --release   # the engine is target/release/octarine
cargo test              # unit tests and shallow perft
cargo perft             # deep perft
```

Add the binary as a UCI engine in your chess interface, to play against it or to analyse a position. `scripts/match.sh` makes two versions play against each other (it needs [fastchess](https://github.com/Disservin/fastchess)).

## How AI is used

I use [Claude Code](https://claude.com/claude-code) as a tutor.

- **I write the engine and make the architecture and design decisions.** Claude explains, gives hints and reviews my code. I estimate that about 4 % of the engine's logic comes from its snippets, and I wrote the rest myself. It also suggested some function signatures and starting values, which will be tuned later.
- **Claude searches through open source engines.** It finds sparring partners for Octarine, and tells me which features the best engines have. Then I pick the ones I want to try and implement them myself.
- **Claude writes most of the tests and tools**, and runs the matches.

The teaching, the tooling and the benchmarks are where it helps me the most: doing all that alone would take me a huge amount of time.

Commits with work by Claude have a `Co-Authored-By` line. Older ones don't always follow this rule.

## Credits

Claude and I looked at how these engines do things, then I wrote my own version.

**Engines I learned from**

- [Stockfish](https://github.com/official-stockfish/Stockfish) 11 and 19, by Tord Romstad, Marco Costalba, Joona Kiiski, Gary Linscott and many contributors: pawn structure, answering checks in quiescence
- [Ethereal](https://github.com/AndyGrant/Ethereal), by Andrew Grant: late move reductions, passed pawns
- [Reckless](https://github.com/codedeliveryservice/Reckless), by Arseniy Surkov, Shahin M. Shahin and Styx: quiescence
- [Viridithas](https://github.com/cosmobobak/viridithas), by Cosmo Bobak: quiescence
- [4ku](https://github.com/kz04px/4ku), by kz04px, GediminasMasaitis, gcp, cj5716 and contributors: how much fits in 4 KB

**Sparring partners**

- [Stash](https://github.com/mhouppin/stash-bot) v9, v10, v11 and v14, by Morgan Houppin
- [Rustic](https://codeberg.org/mvanthoor/rustic), by Marcel Vanthoor
- [BBC](https://github.com/maksimKorzh/bbc), by Maksim Korzh (Code Monkey King)
- [Fatalii](https://github.com/FitzOReilly/fatalii), by Patrick Heck
- [Maello](https://github.com/MatthewBertello/maello), by Matthew Bertello, first opponent on Lichess
- Stockfish again, with limited strength

**Tools and reading**

- [Chess Programming Wiki](https://www.chessprogramming.org), my main reference
- [PeSTO](https://www.chessprogramming.org/PeSTO%27s_Evaluation_Function), by Ronald Friederich: piece values and piece-square tables
- [SplitMix64](https://prng.di.unimi.it/splitmix64.c), by Sebastiano Vigna: random numbers for the Zobrist keys
- [fastchess](https://github.com/Disservin/fastchess), by Disservin and contributors: runs the matches
- [Stockfish's opening books](https://github.com/official-stockfish/books): the `noob_3moves` openings
- [Engine testing guide](https://dannyhammer.github.io/engine-testing-guide/), by Danny Hammer
- [Engine list](https://github.com/EngineProgramming/engine-list) of the Engine Programming community

## License

There is no license yet. It will come later, with a better version: Octarine is still in development, and I'd rather people didn't start from an unfinished base. Until then, you're welcome to clone it, build it and play against it if you need a local sparring partner.
