# Day 01 (Python) – Cheat Sheet

## Python

### Strings & parsing

- `.strip()` removes whitespace (Rust `trim`, Go `TrimSpace`). Not `splitlines` — that returns a **list**.
- `text.splitlines()` splits into lines without a trailing empty string.
- `int("57\r")` works — `int()` strips whitespace itself.
- Empty string is falsy → `if line.strip()` skips blank lines inside a comprehension.
- Python ints have no size limit — no overflow to worry about.

### Naming

- Don't shadow built-ins: use `id_`, not `id`.
- `_` in `for id_, _ in pairs` = "ignore this value".
- PEP 8: `snake_case` functions, `UPPER_CASE` constants.

### Counting

- By hand: `counts[k] = counts.get(k, 0) + 1`.
- Better: `collections.Counter(iterable)`.
- `Counter.most_common(n)` breaks ties by **insertion order**, not by value — not deterministic across languages.

### Sorting

- `sorted(items, key=lambda p: (-p[1], p[0]))` → count descending, id ascending.
- Negating with `-` only works on numbers; for strings use `reverse=True`.
- **Slices depend on sort direction.** Change the sort → change the slices.
- `ranked[:3]` = first 3, `ranked[-3:]` = last 3 (negative indexes count from the end).

### Product

- `math.prod(iterable)` — like Rust's `.product()`. Empty product = 1.

### Structure

- Module docstring + one-line function docstrings.
- Type hints: `def parse(text: str) -> list[int]:`
- `if __name__ == "__main__": main()` → runs only when executed, not imported.
- `Path(__file__).parent / "input.txt"` → works from any folder.
- `Path.read_text()` reads and closes the file. Or `with open(...) as f:`.

### Tooling

- `ruff format` = formatter (like `go fmt`). `ruff check` = linter.
- Ruff creates `.ruff_cache/`; Python may create `__pycache__/` → ignore both.
- `pip install` without a venv is global. Use `python -m venv .venv` per project (and ignore `.venv/`).

## Git

- Scope = **where** (year/lang/day). Description = **what**. Never repeat the scope in the description.
- One commit can cover both parts: `solve both parts`.
- Always check `git log --oneline` for unpushed or uncommitted work.
