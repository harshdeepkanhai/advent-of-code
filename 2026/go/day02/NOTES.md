# Day 2: Fulminating Farmland (Go)

## Same logic as Rust
- Distance: `(target + 5 - cur) % 6 + 1` → always 1..6.
- Part 2: count colors, compass checks `(pos + j) % n` for j = n down to 1.

## Go lessons
- `(target - cur) % 6` with negative left side gives a negative result,
  silently. No panic. `distance(4, 1)` returned -3.
- Out-of-bounds array index does panic: `index out of range [114] with length 6`.
  Go checks bounds at runtime, but not your math.
- A `rune` is a number (Unicode code point). `'r'` is 114.
  `counts[ch]` uses 114 as the index. Use `colorIndex(ch)` instead.
- `strings.IndexRune` returns -1 for not found (no Option). Check it yourself.
  It returns a byte index, like Rust's `str::find`.
- `range` over a string yields (byte offset, rune).
- `const n = len(colors)` is a compile-time constant.
- No Option: return `(value, ok bool)`. Callers must check `ok`.
- Arrays are values: passing `[n]int` copies it. Mutating a copy
  doesn't change the caller's array.
- `t.Errorf` logs and continues; `t.Fatalf` stops the test.
- Arrays can be compared with `==`; slices can't.
- Unused imports are a compile error, not a warning.
- Loop bounds must not depend on unrelated state: `j >= pos` made the
  compass blind when standing on v.