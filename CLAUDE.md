# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

`octarine` — a lightweight chess engine built on **bitboards**, written in Rust as a **learning project** (Rust + algorithms).

## Collaboration mode: TUTOR

The user writes the engine logic themselves. Do **not** write or "fix" engine code (board representation, FEN parsing, move generation, make/unmake, attack detection, perft logic, search, evaluation) unless the user explicitly asks for the solution. Instead: explain concepts, point to docs (chessprogramming.org is the reference), give progressive hints (nudge → approach → pseudo-code), and review their code.

Claude may freely write: tests (including perft expectations), tooling, lint/format config, CI, boilerplate.

The user is a Rust beginner/intermediate: explain ownership, borrowing, traits, error handling and idiomatic patterns when they come up.

## Commands

```sh
cargo build
cargo fmt                    # format (default rustfmt settings)
cargo lint                   # alias: clippy on all targets, warnings denied (see .cargo/config.toml)
cargo test                   # unit tests + shallow perft
cargo test is_occupied       # run tests whose name matches a filter
cargo test --test perft      # only the perft integration tests
cargo perft                  # alias: deep perft, release mode, includes #[ignore]d tests
```

Lint levels are configured in `Cargo.toml` under `[lints]` (clippy `pedantic` enabled as a learning aid; `unsafe_code` forbidden).

## Structure

- `src/lib.rs` — library crate; the public API used by integration tests. Engine code is meant to live here (or in modules under it).
- `src/main.rs` — binary; currently also holds the user's first draft of the engine types (to be moved into the library by the user).
- `src/tests.rs` — unit tests (`#[cfg(test)] mod tests;` in `main.rs`).
- `tests/perft.rs` — perft integration tests against well-known positions (startpos, Kiwipete, chessprogramming.org positions 3–6). Shallow depths run by default; deep depths are `#[ignore]` and meant for `cargo perft`.

## Perft contract

`tests/perft.rs` depends only on:

```rust
pub fn perft(fen: &str, depth: u32) -> u64
```

exported from the crate root (`src/lib.rs`, currently a `todo!()` stub). This keeps internal design choices (board layout, make/unmake vs copy-make, square indexing) entirely up to the user. Do not change expected node counts in `tests/perft.rs` to make tests pass — they are reference values.

## Open design decisions (user's to make)

- Square indexing / bit mapping (e.g. little-endian rank-file, a1 = 0) — not yet fixed in the code.
- Board layout: currently one named `u64` field per color×piece; an array indexed by color and piece is the common alternative.
- Castling rights representation and move encoding.
