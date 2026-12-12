# 🎄 Advent of Code

My solutions to [Advent of Code](https://adventofcode.com/), solved in several languages to
learn each one by translating the same algorithm.

## Structure

```
advent-of-code/
├── 2026/
│   ├── rust/dayNN/
│   ├── go/dayNN/
│   ├── python/dayNN/
│   ├── node/dayNN/
│   └── deno/dayNN/
├── .cargo/config.toml
├── mise.toml
├── .gitignore
└── .gitattributes
```

Each day folder holds the solution and a `NOTES.md` cheat sheet of what I used in that language.

## Languages

| Runtime | Language | Run from the day folder |
|---|---|---|
| 🦀 Rust | Rust | `cargo run` |
| 🐹 Go | Go | `go run .` |
| 🐍 Python | Python | `python main.py` |
| 🟩 Node | JavaScript (stdlib only) | `node main.mjs` |
| 🦕 Deno | TypeScript | `deno task start` |

Folders are named after the **runtime**, so the same language on different runtimes stays separate.

### Tests

From Day 2 on, solutions are built test-first against the puzzle's examples.

| Runtime | Tests live in | Run |
|---|---|---|
| 🦀 Rust | `#[cfg(test)] mod tests` in `main.rs` | `cargo test` |
| 🐹 Go | `main_test.go` | `go test` |
| 🐍 Python | doctests in `main.py` | `python -m doctest main.py -v` |
| 🦕🃏 gfortran | FORTRAN 66 (fixed form) | `gfortran -std=legacy -O2 -o day12 day12.f && ./day12 < input.txt` |

## Setup

Toolchain versions are pinned in [`mise.toml`](mise.toml). With [mise](https://mise.jdx.dev/) installed:

```sh
mise install
```

### Notes
- This repository uses **SHA-256** object format. Cloning requires a recent Git with SHA-256 support.
- Cargo's Git library can't read SHA-256 repos, so `cargo new` would create a nested `.git`.
  [`.cargo/config.toml`](.cargo/config.toml) sets `vcs = "none"` to prevent this.
- Line endings are normalized to **LF** via `.gitattributes`.

## Puzzle inputs

Puzzle inputs and puzzle text are **not committed**, as requested by the Advent of Code creator.
To run a solution, download your own input from the puzzle page and save it as `input.txt`
in the day folder.

## Progress

### 2026

| Day | Puzzle | ⭐ | Rust | Go | Python | Node | Deno |
|---|---|---|---|---|---|---|---|
| 01 | Dusty Shed | ⭐⭐ | ✅ | ✅ | ✅ | ✅ | ✅ |
| 02 | Fulminating Farmland | ⭐⭐ | ✅ | ✅ | ✅ | ⏳ | ⏳ |
| 03 | Foggy Forest | ⭐⭐ | ✅ | ⏳ | ⏳ | ⏳ | ⏳ |
| 04 | Perilous Pier | ⭐⭐ | ✅ | ⏳ | ⏳ | ⏳ | ⏳ |
| 05 | Rhythmic Factory | ⭐⭐ | ✅ | ⏳ | ⏳ | ⏳ | ⏳ |
| 06 | Obscured Airfield | ⭐⭐ | ✅ | ⏳ | ⏳ | ⏳ | ⏳ |
| 07 | Lava Flows | ⭐⭐ | ✅ | ⏳ | ⏳ | ⏳ | ⏳ |
| 08 | Word Pass | ⭐⭐ | ✅ | ⏳ | ⏳ | ⏳ | ⏳ |
| 09 | Peaceful Parlor | ⭐⭐ | ✅ | ⏳ | ⏳ | ⏳ | ⏳ |
| 10 | Icy Expanse | ⭐⭐ | ✅ | ⏳ | ⏳ | ⏳ | ⏳ |
| 11 | Sprawling Warehouse | ⭐⭐ | ✅ | ⏳ | ⏳ | ⏳ | ⏳ |
| 12 | Unfathomable Workshop | ⭐⭐ | ✅ | ⏳ | ⏳ | ⏳ | ⏳ |

## Commit conventions

This repo follows [Conventional Commits](https://www.conventionalcommits.org/):

```
type(scope): description
```

- **scope** = `year/runtime/day`, e.g. `feat(2026/rust/day01): solve part 1`
- Repo-wide config has no scope, e.g. `chore: pin toolchain versions`

| Type | Used for |
|---|---|
| `feat` | Solving a part / new behavior |
| `fix` | Wrong answer → right answer |
| `refactor` | Same answers, cleaner code |
| `perf` | Same answers, faster |
| `docs` | Notes and README |
| `test` | Tests |
| `chore` | Config, tooling, housekeeping |