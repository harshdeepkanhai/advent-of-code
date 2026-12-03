# Day 2: Fulminating Farmland (Python)

## Same logic, simpler weapons
- Distance: `(target - cur - 1) % N + 1`. No `+5` armor needed:
  Python's `%` is floored, so negatives can't escape.
- Part 2 compass: `(pos - k) % N` for k in `range(N)`. Natural subtraction is safe.

## Python lessons
- Floored `%`: result takes the sign of the right side. `-3 % 6` is `3`.
  Kills the Negative Demon, but NOT the Zero Trap (`0 % 6` is still 0).
- `str.find` returns -1 (silent); `str.index` raises ValueError (loud).
  `-1` is a valid list index in Python: `counts[-1]` hits the last slot.
- Doctests compare printed text exactly. `None` prints nothing,
  so test it with `x is None` → `True`.
- `itertools.pairwise(stops)` turns a sequence of stops into jumps.
  Prepend the start position `[0]` or the first jump is lost.
- `next(generator, None)` = Rust's `.find()` returning Option.
- `0` is falsy. `while (x := f()):` stops on 0. Use `is not None`.
- Lists are passed by reference: mutations inside a function are visible
  to the caller (unlike Go arrays, which are copied).
- `Path(__file__).parent / "input.txt"` finds input from any working directory.
- `if __name__ == "__main__":` keeps imports (like doctest) from running main.
- Run doctests: `python -m doctest main.py -v` from the file's own folder.

## Cross-language table
| Enemy          | Rust usize | Go int     | Python int |
|----------------|------------|------------|------------|
| `1 - 4` then %6 | panic      | -3 (lie)   | 3 (correct) |
| `0 % 6` (same color) | 0 (wrong) | 0 (wrong) | 0 (wrong) |