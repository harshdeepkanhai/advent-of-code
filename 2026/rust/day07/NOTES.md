# Day 7: Lava Flows (Rust)

## Part 1
- Clues are out of order: work backwards from the target (recursion + memo).
- Only resolve what's needed: some clues reference undefined names.

## Part 2: "a giant X" = solve for X
- Names can appear on several lines. `collect()` into a HashMap silently
  overwrote 192 of 788 clues. Keep every line in a Vec.
- Clues work both ways: offset recovers its source; midpoint recovers an endpoint.
- Two-way propagation (sweep until nothing changes) still got stuck:
  some positions are only determined by several clues together.
- Treat clues as linear equations per axis:
  at → N = p; offset → N − F = d; between → 2N − A − B = 0.
- Keep only the equations connected to X (union-find), then Gauss-Jordan
  elimination with exact integers (multiply rows, divide by gcd; no floats).
- X is pinned down only if its pivot row has no free variables.

## Debugging lessons
- Compare counts: 788 lines vs 596 names exposed the overwrite.
- `uniq -d` finds names defined more than once.
- Check cheap readings first (literal `X`), but verify with evidence.

## Rust lessons
- `parse::<i64>()` accepts a leading `+`.
- `/` on negative integers rounds toward zero; check parity before halving.
- Closure parameters get their own lifetimes: storing a `&str` param in an
  outer map fails. Use a loop or a fn with an explicit lifetime.
- `then_some` / `then` turn a bool into an Option.
- `//!` documents the file, `///` documents items (Markdown, links with
  [`name`]), `//` only for "why". View with `cargo doc --open`.
- Replace numbered step comments with small, well-named functions.