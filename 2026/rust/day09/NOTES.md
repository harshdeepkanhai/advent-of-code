# Day 9: Peaceful Parlor (Rust)

## Part 1: deduce what you can
- Directions as bits (N=1, E=2, S=4, W=8); a shape is two bits (F = S|E).
- Each damaged tile keeps a list of still-possible shapes.
- Neighbors must agree: if I connect east, my east neighbor must connect west.
  Walls and the board edge never connect.
- Cross out shapes that can't agree, repeat until nothing changes.
  Tiles left with exactly one shape are deduced; others cost nothing.
- Position factor: 1 + row + 1000 × column (easy to swap!).

## Part 2: one closed loop through every tile
- A loop visiting every tile = Hamiltonian cycle (hard in general;
  puzzle-friendly with deduction + guessing).
- Track wires (On/Off/Unknown), not shapes: stronger deductions.
- Rules: 2 on → rest off; exactly 2 possible → all on;
  a wire joining the two ends of one path is off, unless that path covers
  every tile (then it closes the loop).
- Union-find tracks paths; a closed loop smaller than the board = contradiction.
- Search: propagate, guess a wire at a path end (on, then off), backtrack.

## Bug lesson
- Rule 3 must only fire at true path ends (degree 1). Applying it to a
  middle tile whose degree just became 2 forced a third wire and made
  the solver reject the correct answer.
- Order-dependent sweeps can leave stale "Unknown" wires; rules that
  assume an earlier rule already ran need their own guard.

## Rust lessons
- Bit flags: `const N: u8 = 1; …` and combine with `|`; test with `(m & d) != 0`.
  In Rust, `&` binds tighter than `!=` (unlike C); parentheses still help readers.
- Fold bits together: `.fold(0, |m, &e| m | dir(e))` builds a shape mask.
- `const` tables of tuples (`SHAPES: [(char, u8, u64); 6]`) keep symbol, bits
  and cost side by side; look up with `.iter().find(|s| s.1 == mask)`.
- `tile.as_deref()` turns `&Option<Vec<T>>` into `Option<&[T]>`;
  slice pattern `Some([m])` matches "exactly one element".
- `let Some(x) = … else { continue };` (let-else) skips cases without nesting.
- Matching on a tuple: `match (same_row, other > t) { (true, true) => E, … }`
  replaces a chain of if/else.
- Flat grid indices: `t = r * cols + c`, back with `t / cols` and `t % cols`.
- `vec![vec![]; n]` makes n independent empty Vecs (cloned, not shared).
- A small local closure (`let count = |w| …`) avoids repeating a filter;
  it borrows immutably, so its last use must come before mutating.
- `#[derive(Clone, Copy, PartialEq)]` on a small enum (`Wire`) lets you
  compare with `==` and copy values freely.
- `Option<bool>` as a three-way result: `None` = contradiction,
  `Some(changed)` = ok and whether anything moved.
- `find_map` returns the first `Some` from a closure; `.or_else(|| …)` gives a fallback.
- `iter().position(|&w| w == Unknown)` finds the index of the first match.
- Backtracking by value: `let mut next = wires.clone();` per guess means a
  failed branch never corrupts the caller's state.
- Union-find with path compression: a recursive `root` that rewrites
  `parent[x]` on the way back.
- `#[cfg(test)]` on helpers used only by tests (e.g. `render`) silences
  dead-code warnings in normal builds.
- `assert!(cond, "message {x}")` and `.expect("message")` document *why*
  a panic would mean bad input.
- Dead-code warnings while building bottom-up are expected until a caller exists.