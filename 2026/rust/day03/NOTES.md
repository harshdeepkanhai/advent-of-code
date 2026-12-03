# Day 3: Foggy Forest (Rust)

## Part 1: grid-aligned squares
- A square = 3 numbers: top-left `(r, c)` + side `s`.
  Generate every `(r, c, s)` and check 4 corners. Don't search, check.
- Corners: `(r, c)`, `(r, c+s)`, `(r+s, c)`, `(r+s, c+s)`.
- Side range: `1..=(rows - 1 - r).min(cols - 1 - c)`.
  Start at 1 (side 0 = one tree). `..=` includes the biggest side.
- Solid n×n grid has `Σ (n - s)²` aligned squares.

## Part 2: rotated squares
- A square = 4 numbers: corner `(r, c)` + side arrow `(dr, dc)`.
- Turn an arrow 90°: `(dr, dc)` → `(dc, -dr)`.
- Corners: `P`, `P + v`, `P + w`, `P + v + w` where `w` is `v` turned.
- Count each square once: only arrows with `dr ≥ 1`, `dc ≥ 0`.
  Exactly one of the 4 rotations of any arrow lands there.
  `dr = 0` lets in zero arrows and duplicates.
- A side-k bounding box holds k squares (1 plain + k-1 tilted).
  Solid 7×7: `Σ (7-k)² × k` = 196.

## Rust lessons
- Rotated corners can be negative → use `i64`, not `usize`.
- `tree_at` returns `false` outside the map instead of panicking.
  Check `r < 0` before `as usize`: `-1_i64 as usize` = 18446744073709551615.
- `&&` short-circuits: skip a corner check as soon as one is empty.
- `line.trim()` in `parse` makes indented multi-line test maps work.
- `.filter(|row| !row.is_empty())` drops blank lines.
- Name for what it IS: `input` (String) vs `grid` (parsed). Parse once, use twice.
- Booleans are lowercase `true` / `false` (Python is `True` / `False`).
- Four nested loops: ~n⁴ checks. Use `--release`.