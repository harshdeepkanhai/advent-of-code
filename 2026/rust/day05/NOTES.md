# Day 5: Rhythmic Factory (Rust)

## Part 1: at most 3 presses
- Model buttons as an enum: Append, Mul, Div, Replace, Oct, Bksp.
- Parse order matters: check `*`, `/`, `->` before falling back to Append.
- Breadth-first search: `seen` (HashSet) + `frontier` (latest round only).
  `seen.insert(n)` returns true only for new values → explore each once.
- A value first reached early has more presses left than if reached later,
  so skipping repeats loses nothing.

## Part 2: any number of presses, 4-digit screen
- Cap: if a press would exceed 9999, the value stays the same.
- Only 10,000 possible values → `while !frontier.is_empty()` must end.
- Same loop as Part 1, two changes: loop condition and capped press.

## Arithmetic tricks
- Append: `format!("{value}{a}").parse()`; `"03"` parses to 3,
  so the "replace 0" rule is free.
- Backspace = `value / 10` (handles 1 digit → 0 and 0 → 0).
- Octal: `format!("{value:o}")`, then parse those digits as decimal.
- Replace: `value.to_string().replace(a, b).parse()`; `"000"` → 0.

## Rust lessons
- `u128` holds ~39 digits; intermediate values can be huge before the cap check.
- `strip_prefix` returns the rest of the string if the prefix matches.
- `split_once("->")` splits into `(left, right)` at the first match.
- `HashSet::from([0])` builds a set from an array.
- `use Button::*;` inside a test lets you write `Mul(9)` instead of `Button::Mul(9)`.
- `{button:?}` in assert messages prints the Debug form of the failing case.

## Setup lessons
- Rust on Linux needs a C linker: `sudo apt install build-essential`.
- Git for Windows' bundled ssh can't see the Windows ssh-agent;
  point `gpg.ssh.program` and `core.sshCommand` at C:/Windows/System32/OpenSSH.