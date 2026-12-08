# Day 8: Word Pass (Rust)

## Part 1: simulate
- Step n copies the n letters starting at the nth letter, reversed, onto the end.
- 1-based puzzle positions → subtract 1 for Rust indices.
- `extend_from_within(range)` appends a slice of a Vec onto itself
  (no borrow conflict), then `s[old_len..].reverse()` flips the new tail.
- Stop as soon as the string reaches `start - 1 + len` letters.

## Part 2: trace back instead of building
- Position ~10^14 would need ~100 TB. Every letter is a copy, so trace it back.
- Length after k steps: L(k) = seed_len + k(k+1)/2.
- Step k writes indices L(k-1)..L(k); its j-th letter copies index 2k - 2 - j.
- Find k by integer binary search (f64 sqrt can round wrong near 10^14).
- Each hop shrinks the index from ~k²/2 to ~2k: only a few hops per letter.

## Testing lessons
- Use the slow simulator as a referee: the fast method must agree on
  every index of a long simulated string.
- `100_000_000_000_000`: underscores make big literals readable.

## Tooling
- Building from WSL inside /mnt/c is slow and can hit "Permission denied"
  in the incremental cache. Use `CARGO_TARGET_DIR="$HOME/.cargo-target"`
  or keep the repo inside the WSL filesystem.