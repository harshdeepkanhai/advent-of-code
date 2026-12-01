# Day 01 (Node) – Cheat Sheet

## Node

### Modules & setup

- `.mjs` forces ES Modules (`import`) without a `package.json`. `.js` defaults to CommonJS (`require`).
- Import built-ins with the `node:` prefix: `import { readFileSync } from 'node:fs'`.
- `import.meta.dirname` = folder of the current file (Node 20.11+). Like Python's `Path(__file__).parent`.
- `join(import.meta.dirname, 'input.txt')` → runs from any folder.

### Parsing

- `readFileSync(path, 'utf8')` → string (without `'utf8'` you get a Buffer).
- `.split('\n')` leaves a trailing empty string → `.filter((line) => line !== '')`.
- `.trim()` removes whitespace (same name as Rust).
- `.map(Number)` converts strings to numbers.

### Counting with Map

- `map.get(missing)` returns `undefined`, not `0`.
- `counts.set(id, (counts.get(id) ?? 0) + 1)`
- `??` falls back only on `null`/`undefined`. `||` falls back on any falsy value, including `0`.
- `??` and `||` can't be mixed without parentheses → SyntaxError.
- `[...map]` turns a Map into an array of `[key, value]` pairs.

### Sorting

- **TRAP:** `[10, 9, 1].sort()` → `[1, 10, 9]`. Without a comparator, JS sorts as **strings**.
- Always pass a comparator for numbers. It returns a number:
  - negative → `a` first, positive → `b` first, `0` → equal.
- `a - b` = ascending, `b - a` = descending.
- Tiebreak with `||` (0 is falsy, so it falls through):
  `(a, b) => b[1] - a[1] || a[0] - b[0]`

### Slicing

- `slice(start, end)` — end is exclusive.
- `slice(0, 3)` = first 3. `slice(3)` = **everything after** the first 3 (not like Python `[:3]`).
- `slice(-3)` = last 3.

### Numbers

- JS numbers are 64-bit floats. Exact only up to `2^53 - 1` (`Number.MAX_SAFE_INTEGER`).
- Overflow gives `Infinity` silently — no error.
- Use `BigInt` (`123n`) for exact huge integers.

### Product

- No built-in → `arr.reduce((acc, [id]) => acc * id, 1)`. Start at `1`.

## Tooling (mise)

- `mise use tool@version` writes `mise.toml`. Pin **exact** versions, not `lts`.
- One `mise.toml` at the repo root covers every folder below it (closest config wins).
- Debug which binary runs: `Get-Command node` → `mise current node` → `mise which node` → `mise exec -- node -v`.
- `mise x -- node main.mjs` runs through mise directly, bypassing shims.
- Unsolved: shim returns 26.13.0 in `windows_shim_mode = exe` while `mise current` says 26.14.0. Try `mise activate pwsh` in `$PROFILE`.

## Git

- Root config files (`.gitignore`, `.gitattributes`, `mise.toml`) → `chore`, no scope.
- Stage deleted files too, so the deletion is recorded.
