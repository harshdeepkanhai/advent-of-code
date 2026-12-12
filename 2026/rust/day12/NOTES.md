# Day 12: Unfathomable Workshop (Rust)

> A fractal workshop. Room templates expand recursively 8 times, then every room
> becomes a small mundane tile. Find the shortest walk from the leftmost column
> to the rightmost column of a map far too big to build.

---

## 0. Map of this file
1. The problem, restated
2. Three structural facts
3. Step 1: exact solver on small levels
4. Step 2: experimental math (the example's recurrence)
5. Step 3: the side-center model (what solved my input)
6. Validation: why I trust the answer
7. Code map
8. Tests and what they prove
9. Theory glossary
10. Rust patterns
11. Lessons and checklist
12. Part 2

---

## 1. The problem, restated
- Each room type (single char, case-sensitive) has:
  - a **recursive** template: an n×n grid of room names
  - a **mundane** tile: an m×m grid of `#` / `.` with exactly one opening per wall
- Start map = room `T`'s recursive template.
- **Recursive expansion**: replace every name with that room's template (×n per side).
- After 8 expansions, deploy every room as its mundane tile.
- Answer: fewest 4-directional steps from any open cell in the leftmost column to
  any open cell in the rightmost column.

Sizes in the example (n = m = 5): 0 expansions → 25×25 cells; 8 expansions →
9,765,625 × 9,765,625 ≈ **95 trillion cells**. My input: n = m = **19**.

Example answers: 0 expansions = **40**, 8 expansions = **19472200**.

---

## 2. Three structural facts

### 2.1 A tile is just its four doors
One opening per wall → paths enter and leave a tile only through doors.
So a tile = 4 nodes + a 4×4 table of walking distances (BFS inside the tile).
Some pairs are unreachable (e.g. room `9`'s north door is a dead end).

### 2.2 Any tile's room is found by digits
After `k` expansions, the map has `n^(k+1)` tiles per side. For tile `(r, c)`,
write `r` and `c` in base `n`; the most significant digit picks a cell in `T`'s
template, the next digit a cell in *that* room's template, and so on.
No map needed: a lookup costs `k + 1` steps.

### 2.3 Moving between tiles
My east door → neighbour's west door costs 1 step, only if the two door cells
are in the same row (vertical moves: same column).

---

## 3. Step 1: exact solver on small levels
Dijkstra over doors: nodes = 4 per tile, edges = inside-tile table + 1-step
crossings. Starts: every leftmost tile's west door (cost 0). Goal: any
rightmost tile's east door.

A brute-force BFS on the real cell map (levels 0–1) referees it.

Data:

| Levels | Example | My input |
|---|---|---|
| 0 | 40 | 1200 |
| 1 | 222 | 37552 |
| 2 | 1168 | (47M tiles: too big) |
| 3 | 6006 | |
| 4 | 30520 | |

---

## 4. Step 2: experimental math on the example

Ratios approach 5, so subtract `5 × previous`:

| k | a(k+1) − 5·a(k) |
|---|---|
| 0 | 22 |
| 1 | 58 |
| 2 | 166 |
| 3 | 490 |

Leftovers grow ×3, and `58 − 3·22 = 166 − 3·58 = 490 − 3·166 = −8`:

```
a(k+1) = 5·a(k) + c(k)      c(k+1) = 3·c(k) − 8      c(0) = 22
```

Extended: a(5..8) = 154062, 774688, 3886566, **19472200** ✅ (matches the puzzle).

Closed form: `a(k) = 50·5^k − 9·3^k − 1`
(solve `a(k+1) − 5a(k) = 4 + 18·3^k`: particular parts −9·3^k and −1, then a(0) = 40 gives 50).

### Why 5 and 3?
`T`'s template middle row is `TTt2T`: 5 blocks across, 3 of them `T` again.
The shortest path crosses through the middle row block by block, entering and
leaving each block at the centers of its sides, and the same thing repeats
inside each block.

### Why this wasn't enough for my input
With n = 19, exact Dijkstra only reaches level 1. Two points can't determine a
recurrence. So I used the *reason* behind the pattern instead of the pattern.

---

## 5. Step 3: the side-center model

Summarize every block by distances between the **centers of its 4 sides**.

- **Level 0:** a block is a tile → its 4×4 door table.
- **Level k+1:** a block is an n×n grid of level-k blocks. Dijkstra over the
  children (4 center doors each, internal costs from level-k tables, 1 step
  between facing centers of neighbours) → new 4×4 table for every room type.
- Also track which **tile** sits at each side's center (to check door alignment
  between neighbouring blocks).
- **Top:** same graph over `T`'s template; start at every west center in column 0,
  end at any east center in the last column.

Graph size: n² × 4 = 1444 nodes (n = 19). 8 levels × 4 sides × room types:
instant.

Assumption: paths cross between blocks only at side centers.
At level 0 the top graph *is* the exact tile graph, so the model is exact there by construction.

---

## 6. Validation: why I trust the answer
- Model = exact solver on example levels 0, 1, 2, 3.
- Model gives **19472200** for the example at 8 levels (the puzzle's own number).
- Model = exact solver on my input at levels 0 and 1 (1200, 37552);
  `main` asserts this before printing the answer.

---

## 7. Code map
| Function | Responsibility |
|---|---|
| `paragraphs` / `parse` | split schematic into `Room { recursive, mundane }` |
| `bfs` | distances inside one tile |
| `tile` | find the 4 doors and the 4×4 door distance table |
| `name_at` | room at tile `(r, c)` via base-n digits |
| `crossing` | exact Dijkstra over doors (small levels) |
| `crossing_brute` | test-only BFS on the real cell map |
| `side_center` | child cell at the middle of a template side |
| `children_dist` | Dijkstra over a template's children using summaries |
| `next_level` | build next level's 4×4 tables and side-center tiles |
| `crossing_fast` | the answer for any number of levels |

---

## 8. Tests and what they prove
| Test | Proves |
|---|---|
| `parse_rooms` | 4 rooms, templates and tiles read correctly |
| `tile_doors` | doors found; T west→east = 6; 9's north door is a dead end |
| `locate_by_digits` | digit lookup reproduces rows of the one-expansion map |
| `crossing_small_levels` | level 0 = 40; door Dijkstra = cell BFS at levels 0–1 |
| `fast_matches_exact` | side-center model = exact solver at levels 0–3 |
| `example_eight_levels` | model gives 19472200 |

---

## 9. Theory glossary
- **Fractal / self-similar structure**: the same pattern at every scale.
- **Positional number systems**: base-n digits as a path through nested templates.
- **Graph contraction / summarization**: replace a subgraph by distances between
  its boundary points (here: 4 side centers).
- **Hierarchical shortest paths**: compute summaries bottom-up, reuse them at
  every level.
- **Linear recurrence**: `a(k+1) = p·a(k) + c(k)`; solved by homogeneous +
  particular parts → `A·5^k + B·3^k + C`.
- **Experimental mathematics**: compute small cases, guess the law, verify it on
  a known data point before trusting it.

---

## 10. Rust patterns
```rust
// program arguments with a default (run on example.txt or input.txt)
let path = std::env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
// cargo run --release -- example.txt

// destructuring assignment into existing variables
(summary, centers) = next_level(rooms, &summary, &centers, &tiles);

// fixed-size array from an index closure
std::array::from_fn(|s| centers[&t[i][j]][s])

// map nested arrays without loops
t.dist.map(|row| row.map(|d| d.map(u64::from)))

// bool → Option
(d != u64::MAX).then_some(d)

// min that rejects "unreachable"
.min().filter(|&d| d != u64::MAX).expect("no way across")

// a closure that mutates dist and heap together
let mut relax = |to: usize, nd: u64| { if nd < dist[to] { dist[to] = nd; heap.push(Reverse((nd, to))); } };
```
- Switched distances to `u64` for the big answer (19^8-scale growth can pass `u32::MAX`).
- `#[cfg(test)]` on the brute-force referee keeps it out of release builds.

---

## 11. Lessons and checklist
- When the map is astronomically large, look for **what a cell really is**
  (4 doors) and **how to find it without building anything** (digits).
- Compute small cases exactly first. Data beats guessing.
- A pattern alone isn't proof: verify it against a number you already know.
- When a pattern can't be fitted (not enough data), find the **reason** behind it
  and build a model from that reason.
- State model assumptions in the doc comment and **assert** them against the exact
  solver where possible.
- I chose to commit `example.txt` as test data (in its own `test(...)` commit).

Checklist:
- [ ] Reduce big objects to their interfaces (doors, boundaries).
- [ ] Find a way to *query* instead of *build*.
- [ ] Collect a data table; look at ratios and differences.
- [ ] Verify any extrapolation on a known answer.
- [ ] Keep an exact (slow) solver as referee.

---

## 12. Part 2
No question: the last star is awarded for having all the others.
Every supply from the season (thunder, petrichor, neutrinos, magic smoke,
pixie dust, quantum uncertainty, parabolas, pi, time crystals) gets delivered.
**24 / 24 stars.** 🎄