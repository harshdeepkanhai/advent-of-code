# Day 01 – Cheat Sheet

## Rust

### Reading & parsing

- `std::fs::read_to_string("input.txt").unwrap()` reads a whole file at runtime.
- `.lines()` splits text into lines; `.trim()` removes stray whitespace (incl. Windows `\r`).
- Guard blank lines with `if line.is_empty() { continue; }`.
  - `continue` = skip to next iteration. `break` = exit the loop.
- `"".parse::<u64>()` fails with `ParseIntError { kind: Empty }`.
- Use `u64` when multiplying IDs — `i32` can overflow (and panics in debug).

### Counting with HashMap

- One-lookup counting idiom:
  `*counts.entry(id).or_insert(0) += 1;`
  - Key type must match the map's key type (`u64`, not `&str`).
  - Start at `0`, because `+= 1` always runs.
  - `*` dereferences the `&mut` that `or_insert` returns.
- HashMap iteration order is **random on purpose** (hash randomization). Never rely on it.

### Ownership

- `into_iter()` **consumes** the collection — it's moved and can't be used after.
- Fill a collection **before** converting it. Order of lines = ownership timeline.

### Sorting

- `v.sort_by(|a, b| a.1.cmp(&b.1))` → ascending. Swap `a`/`b` → descending.
- Tiebreak with `Ordering::then`:
  `b.1.cmp(&a.1).then(a.0.cmp(&b.0))`
  - `then_with(|| ...)` = lazy version (only computed when tied).
- Deterministic = same input → same output every run.

### Iterator chains

- `v.iter().take(3).map(|x| x.0).product::<u64>()`
- `.rev()` **before** `.take(3)` → takes from the back. After → just reverses the same 3.
- Index (`x.0`) ≠ count (`.take(3)`). Indexes start at 0; counts don't.
- `.product()` of an empty iterator is `1`.

### Debugging

- Error line numbers count commented-out lines too.
- Always ask: "Is the code I'm reading the code that's running?"

## Git

### .gitignore

- A pattern with no `/` matches at any depth (`input.txt`).
- Trailing `/` matches directories only (`target/`).
- Already-tracked files aren't ignored → `git rm --cached <file>`.
- Don't commit AoC puzzle inputs.

### SHA-256 repos

- `git init --object-format=sha256` (Git spells it `sha256`, no hyphen).
- Check with `git rev-parse --show-object-format`.
- Local and remote must use the **same** hash. GitHub's choice can't be changed after creation.
- SHA-256 hashes are 64 chars; SHA-1 are 40.

### Email privacy (GH007)

- Use GitHub's noreply email: `ID+username@users.noreply.github.com`.
- `git config user.email` (this repo) vs `--global` (all repos).
- Fix an existing commit: `git commit --amend --reset-author --no-edit`.

### Rewriting history

- `git reset HEAD~1` → undo last commit, keep file changes.
  - `--soft` keeps staging, default `--mixed` clears it, `--hard` destroys changes.
- Any change to a commit creates a **new hash**.
- Only rewrite **unpushed** commits. If you must force push: `--force-with-lease`.
- `(origin/main)` in `git log --oneline` shows where GitHub is.

## Conventional Commits

- Format: `type(scope): description` — space after colon, no empty `()`.
- Imperative, lowercase, no period.
- Types I used: `feat` (new behavior), `refactor` (same behavior, better code), `chore` (setup/config).
- Scope pattern: `year/lang/day` → `2026/rust/day01`. Repo-wide changes need no scope.
- Describe **what** changed, not **how** (`count id occurrences`, not `create a hashmap`).
- Be honest: `solve part 1`, not `finish 1st day`.
