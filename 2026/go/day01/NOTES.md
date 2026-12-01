# Day 01 (Go) – Cheat Sheet

## Go

### Setup

- `go mod init day01` creates the module. `go run .` builds to a temp dir — no `target/` to ignore.
- `go fmt .` formats code. `goimports` also adds/removes imports automatically.

### Errors

- No `unwrap()`. Errors are returned values:
  `if err != nil { panic(err) }`
- Declared-but-unused variables and unused imports are **compile errors**, not warnings.

### Names

- Capitalized = exported. Must use `strings.TrimSpace`, not `strings.trimspace`.
- `strings.TrimSpace` (not Trim/TrimLines). `strings.Reader` is a type, not a trimmer.

### Parsing

- `os.ReadFile` returns `[]byte` → convert with `string(data)`.
- `strings.Split(text, "\n")` leaves an empty string at the end → guard with `if line == "" { continue }`.
- `strconv.ParseUint(line, 10, 64)` → base 10, 64-bit.

### Maps & zero values

- Missing map key returns the zero value (`0` for int), so counting is just:
  `counts[id]++`
- `++` is a statement, not an expression (`x := m[k]++` won't compile).
- `fmt.Println(map)` prints keys sorted, but `for range` over a map is still random.

### Sorting

- No tuples → define a struct: `type pair struct { id uint64; count int }`.
- `sort.Slice(v, func(i, j int) bool {...})` asks "should i come before j?"
  - `>` on count → descending. `<` on id → ascending tiebreak.
- Flipping **both** comparisons reverses the whole order (a mirror of the other stance).

### Slices & products

- `v[:3]` = first 3. `v[len(v)-3:]` = last 3 (panics if len < 3).
- No `.product()` → loop with `*=`, starting from `uint64(1)` (the empty product).

## Git

### Patch mode

- `git add -p` stages hunks: `y` yes, `n` no, `s` split, `e` edit, `a` all remaining, `q` quit.
- `s` only splits where unchanged lines separate changes.
- Git never compiles a staged snapshot — splitting can commit code that doesn't build.
- Check staged changes with `git diff --staged`.

### Line endings

- LF = `\n` (Linux/WSL), CRLF = `\r\n` (Windows).
- `.gitattributes` at repo root: `* text=auto eol=lf`.
- `git add --renormalize .` applies new rules to already-tracked files.
- In old PowerShell, `echo ... > file` writes UTF-16 — use `Set-Content` or an editor.

### Commits

- Same behavior in a new language → same message, only the scope changes.
- `git log --oneline -- 2026/go` shows only Go history.
- Config files (`.gitignore`, `.gitattributes`) → `chore`, no scope.
