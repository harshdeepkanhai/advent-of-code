# Day 2: Fulminating Farmland (Rust)

## Part 1
- State the robot carries: running `total` and `pos` (color index 0..5).
  The road repeats every 6, so the color is all that matters.
- Distance formula: `(target + 5 - cur) % 6 + 1`
- Why it never returns 0: `% 6` gives 0..5, then `+ 1` shifts it to 1..6.
  Same color = full lap = 6.
- Why it never goes negative: `+ 5` is applied before `- cur`.
  Smallest possible value is `0 + 5 - 5 = 0`.
- `+5` = `+6` (kill negatives) and `-1` (shift zero) merged.

## Part 2
- What survives a shuffle: the count of each color (`[usize; N]`).
  No need to build the rearranged string.
- Compass: best color is `pos` itself (distance 6), then 1 step behind (5),
  2 behind (4), and so on.
- Trick: "k steps back" = "N - k steps forward", so `(pos + j) % N`
  for `j` in `(1..=N).rev()`. No subtraction, no underflow.
- Why no tiebreak needed: every color has a unique distance (1..6) from `pos`.
- Why the loop ends: each step does `counts[target] -= 1`. The army is finite,
  so `best_next` eventually returns `None`. Every loop needs something that shrinks.

## Rust lessons
- Trophy panic: `attempt to subtract with overflow`
- usize underflow: debug build panics / release build silently wraps.
- `-1 % 6` is `-1` in Rust (truncated). Python gives `5`. Use `rem_euclid` or add first.
- `0..6` excludes 6; `0..=6` includes it.
- `str::find` returns a byte index, not a char index. Safe for ASCII,
  wrong for emoji (`"🔴".len()` is 4).
- `#[cfg(test)]` code is compiled only when running `cargo test`.
  `cargo run` never sees it.
- `const N: usize = COLORS.len();` runs at compile time. Name magic numbers.
- `u64` for totals is defensive: Part 2 twists can blow up `u32`.
- `"input.txt"` is relative to the current directory, not the source file.

## Repo lessons
- Cargo made a nested `.git` because the repo uses SHA-256 object format,
  which Cargo's Git library can't read. It thought there was no repo.
- Shield: `.cargo/config.toml` at repo root → `[cargo-new] vcs = "none"`.
  With `none`, Cargo also skips its `.gitignore`.
- `--amend` is safe only before pushing: it rewrites the commit hash.
- Run `cargo test` before every commit.
- `git add -p` + `s` splits hunks only where unchanged lines separate them.