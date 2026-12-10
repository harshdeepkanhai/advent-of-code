# Day 10: Icy Expanse (Rust)

> Robots sit in mazes. Get every robot into its own shelter.
> Part 1: one robot moves per instruction. Part 2: every instruction moves all robots.

---

## 0. Map of this file
1. The problem, restated
2. Part 1: idea, worked example, algorithm, complexity
3. Part 2: idea, what went wrong, diagnosis, final algorithm
4. Code map: every function and what it's responsible for
5. Tests: what each one proves
6. Theory glossary
7. Rust patterns I used (with snippets)
8. Mistakes, lessons and a checklist
9. Ideas I didn't need (but might next time)

---

## 1. The problem, restated

Input: several **regions**, separated by blank lines. Tiles:

| Tile | Meaning |
|---|---|
| `#` | crystal (wall), never enter |
| `.` | path |
| `@` | robot start (a path tile) |
| `S` | shelter |

- Two robots can never be on the same tile.
- **Answer = product** of each region's minimum instruction count.

**Part 1:** each instruction moves **one** robot one step.
**Part 2 (broadcast):** each instruction moves **every** robot one step in the same
direction; a robot facing a wall stays. All robots must be in shelters **at the same time**
(a robot in a shelter still obeys later instructions and may walk out).

Example answers: Part 1 = 28 × 36 × 48 = **48384**, Part 2 = 21 × 16 × 34 = **11424**.

---

## 2. Part 1: one robot at a time

### 2.1 Why collisions don't matter here
Robots are **identical**: any robot may take any shelter.
If robot A's route runs into robot B, swap their jobs: B continues along A's
remaining route and A takes over B's. The total number of moves is unchanged.
→ For the **minimum total**, each robot's walk can be planned independently.
*(This is an exchange argument. The puzzle's expected answers agree with it.)*

### 2.2 The two sub-problems
1. **How far** is each robot from each shelter? → BFS in the maze.
2. **Who goes where?** → the assignment problem.

### 2.3 BFS in a maze (recap)
- Queue starts with the robot's tile at distance 0.
- Pop a tile, look at its 4 neighbours, push any open, unvisited one at distance + 1.
- Because BFS expands in rings, the first time a tile is reached is its shortest distance.
- Unreachable tiles stay `None`.

### 2.4 The greedy trap
"Send each robot to its nearest free shelter" is wrong:

```
            shelter X   shelter Y
robot A         1           2
robot B         1         100

greedy:  A→X (1), B→Y (100) = 101
best:    A→Y (2), B→X (1)   = 3
```
Picking the locally best option early can force a terrible choice later.

### 2.5 Bitmask DP (how I solved the assignment)
- Handle robots in order: robot 0, robot 1, ...
- `best[mask]` = cheapest total so far, where `mask` says which shelters are used.
- For the next robot, try every **free** shelter `j`:
  `new_mask = mask | (1 << j)`, `new_cost = best[mask] + cost[robot][j]`.
- After the last robot, the minimum over all masks is the answer.

Worked on the greedy example (shelters X = bit 0, Y = bit 1):

| After | mask `00` | mask `01` (X) | mask `10` (Y) | mask `11` |
|---|---|---|---|---|
| start | 0 | – | – | – |
| robot A | – | 1 | 2 | – |
| robot B | – | – | – | min(1 + 100, 2 + 1) = **3** |

### 2.6 Complexity
- BFS: once per robot, `O(tiles)` each.
- DP: `robots × 2^S × S`. Fine for ~20 shelters; beyond that, use the
  **Hungarian algorithm** (`O(n³)`).

---

## 3. Part 2: broadcast mode

### 3.1 Why Part 1's idea dies
One instruction now moves everyone. A move that helps robot A may push robot B
away. Robots are **coupled**: they can no longer be planned separately.

### 3.2 The core idea: the whole group is one big state
- State = positions of **all** robots: `(p₁, p₂, ..., pₖ)`.
- From any state there are 4 moves (U, D, L, R) → 4 next states.
- Goal: a state where every robot stands on a shelter.
- Shortest path in this **product state space** = answer.

How blocked moves work (example region 1, instruction 1 = right):
```
#@#...#@....#@....#     robot 1 faces '#': stays
#@#...#.@...#.@...#     robots 2 and 3 move right
```

### 3.3 Attempt 1: plain BFS with global positions → 💥
- Packed each robot's global index `r * width + c` into 16 bits of a `u128`.
- Max 8 robots. Examples (3–4 robots) passed.
- Real input: `panicked: too many robots to pack into a u128`.

**Root cause:** I let the examples decide my design. My input had a region with 12 robots.
Even with a bigger key, `positions^robots` grows absurdly: 12 robots in 17-tile
compartments could mean up to 17¹² ≈ 5.8 × 10¹⁴ combined states.

### 3.4 Diagnosis (the turning point)
Instead of guessing, I printed facts per region:

```
region 0:  4 robots,  4 distinct, 0 sharing, biggest compartment 31
region 1: 12 robots, 12 distinct, 0 sharing, biggest compartment 17
region 2:  5 robots,  5 distinct, 0 sharing, biggest compartment 31
region 3:  3 robots,  3 distinct, 0 sharing, biggest compartment 127
region 4:  2 robots,  2 distinct, 0 sharing, biggest compartment 1151
```

| Fact | Consequence |
|---|---|
| 0 robots share a compartment | they can never collide → model each robot alone |
| region 1: many robots, tiny areas | key size is the problem, not tiles |
| region 4: few robots, huge area | search space per robot is large |
| distinct = robots everywhere | dedupe helps the examples, not my input; still keep it |

### 3.5 The final algorithm

**Step 1: check the assumption.** Assert no robot's compartment contains another robot.

**Step 2: one state machine per robot.**
- States = tiles of that robot's compartment, numbered `0..n`.
- `next[s][d]` = state after instruction `d` (same state if blocked).
- `to_shelter[s]` = steps to the nearest shelter (multi-source BFS from all shelters;
  moves are reversible, so "distance from shelters" = "distance to shelters").

**Step 3: drop duplicates.** A robot's *signature* = every reachable tile relative to its
start, plus which are shelters. Same signature → same machine → keep one.

**Step 4: compact keys.** Each robot needs only `bits = ⌈log₂ n⌉` bits:
`usize::BITS - (n - 1).leading_zeros()`. 12 robots × 5 bits = 60 bits.

**Step 5: A\* search.**
- `g` = instructions so far, `h` = max over robots of `to_shelter[state]`.
- Priority = `g + h`, smallest first.
- `h` is **admissible**: each instruction moves a robot at most one step, so the
  farthest robot needs at least `h` more instructions.
- `h` is also **consistent** (changes by at most 1 per step), so the first time the
  goal is popped, `g` is optimal.
- Goal test: `h == 0` (every robot is on a shelter).
- `best[key]` stores the cheapest `g` seen; stale heap entries are skipped
  (lazy deletion: `if best[key] < steps { continue }`).

### 3.6 Pseudocode
```
machines = unique robots → state machines
start = each machine's start state
push (h(start), 0, start)
while pop (_, g, state):
    if h(state) == 0: return g
    if best[state] < g: continue
    for each direction d:
        next = each machine's next[state_i][d]
        if g + 1 < best[next]:
            best[next] = g + 1
            push (g + 1 + h(next), g + 1, next)
```

---

## 4. Code map

| Function | Responsibility |
|---|---|
| `parse` | split input into regions at blank lines (handles `\r\n`) |
| `Region::new` | find robots `@` and shelters `S` in a grid |
| `distances` | BFS distances from one tile |
| `min_assignment` | bitmask DP for the assignment problem |
| `region_cost` | Part 1 answer for one region |
| `compartment` | every tile reachable from a start |
| `signature` | compartment relative to start (for dedupe) |
| `machine` | build `next` and `to_shelter` tables for one robot |
| `broadcast_cost` | Part 2 answer for one region (A\*) |
| `product` | multiply per-region costs, given a cost function |

---

## 5. Tests and what they prove

| Test | Proves |
|---|---|
| `parse_regions` | 3 regions with (3,3), (4,4), (3,3) robots/shelters |
| `walk_to_shelter` | BFS distance matches `DDDDRRRR` = 8 |
| `greedy_trap` | the DP doesn't fall for greedy (3, not 101) |
| `region_costs` | Part 1 per region: 28, 36, 48 |
| `machine_blocks_at_crystal` | blocked move keeps the state; shelter distance 8 |
| `broadcast_costs` | Part 2 per region: 21, 16, 34 |
| `example_products` | both final products: 48384 and 11424 |

Note: when I replaced BFS with A\*, `broadcast_costs` stayed unchanged and green.
That's the proof the faster method gives the same answers.

---

## 6. Theory glossary
- **BFS**: explores by distance rings; shortest paths in unweighted graphs.
- **Assignment problem**: match n workers to n jobs minimizing total cost.
- **Bitmask DP**: dynamic programming whose state includes a set encoded as bits.
- **Exchange argument**: show an optimal solution can be rearranged without losing cost.
- **Product state space**: combined state of several independent parts; size multiplies.
- **State machine (automaton)**: states + transition table `next[state][input]`.
- **A\***: best-first search with priority `g + h`.
- **Admissible heuristic**: never overestimates the remaining cost.
- **Consistent heuristic**: `h` drops by at most the step cost per move.
- **Lazy deletion**: leave outdated heap entries and skip them when popped.

---

## 7. Rust patterns I used

```rust
// sentinel so the last group is flushed without duplicate code
for line in input.lines().map(str::trim_end).chain(std::iter::once("")) { … }

// move a Vec out, leave an empty one
regions.push(Region::new(std::mem::take(&mut rows)));

// off-grid becomes None instead of a panic
let to = (r.wrapping_add_signed(dr), c.wrapping_add_signed(dc));
grid.get(to.0).and_then(|row| row.get(to.1))

// two checks in one let-else
let (Some(c), true) = (c, taken & (1 << j) == 0) else { continue };

// arrays have .map
let next: [u16; 4] = DIRS.map(|(dr, dc)| …);

// min-heap from a max-heap
let mut heap = BinaryHeap::from([Reverse((priority, steps, state))]);

// bits needed to store 0..n
let bits = usize::BITS - (n - 1).leading_zeros();

// pack a state into one integer
let key = |s: &[u16]| s.iter().fold(0u128, |k, &x| (k << bits) | x as u128);

// cap instead of overflow
let priority = (steps + 1).saturating_add(guess(&next));

// a function as a parameter
fn product(regions: &[Region], cost: fn(&Region) -> u32) -> u64 { … }
```

Also: `is_some_and`, `is_none_or`, `"\` for multi-line string literals,
`#[derive]`-free structs are fine when you never compare or print them.

---

## 8. Mistakes, lessons, checklist

### What I got wrong
1. **Designed from the examples.** 3–4 robots there; 12 in my input.
2. **Picked a state representation before measuring.** Global 16-bit positions
   wasted space; robots only ever use their own compartment.
3. **Reached for a bigger hammer (more bits) before understanding the shape of the input.**
   The diagnosis showed two different kinds of "big" that needed different fixes.

### What I did right
- Kept the slow-but-correct BFS long enough to confirm the example answers,
  then used those same tests to verify A\*.
- Added a diagnosis instead of guessing, and deleted it afterwards.
- Asserted the assumption (`no shared compartments`) in code, not just in my head.

### Checklist for next time
- [ ] Check real input sizes (counts, lengths, max values) **before** choosing data structures.
- [ ] When something explodes, print a diagnosis first.
- [ ] Ask: "are these things really different?" (dedupe)
- [ ] Use local indices when states live in small areas.
- [ ] If there's an obvious lower bound on remaining cost, try A\*.
- [ ] Turn every assumption into an `assert!`.
- [ ] Keep slow reference solutions as test referees.

---

## 9. Ideas I didn't need (but might next time)
- **Hungarian algorithm**: assignment with many shelters (`O(n³)`).
- **Automaton minimization**: merge tiles that behave the same within one robot's
  machine (fewer states, smaller keys).
- **IDA\***: A\* with almost no memory, if the `best` map ever gets too big.
- **Bidirectional search**: search from start and goal at once; tricky here because
  the goal is a *set* of states.
- **Better heuristic**: second-farthest robot, or exact per-pair costs, for tighter pruning.