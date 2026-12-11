# Day 11: Sprawling Warehouse (Rust)

> A one-register machine. Part 1: run it forwards on 2026.
> Part 2: find every input that produces 2026, from an unbounded set of integers.

---

## 1. The problem, restated
- One register `acc`. Two instructions, each with an optional guard:
  - `acc = acc + X` → shift
  - `acc = X - acc` → mirror around X/2
  - `… if acc < Y` / `… if acc > Y` → only runs when the condition holds
- Part 1: start with `acc = 2026`, run top to bottom, report `acc`.
  Example: 2026 → **3545**.
- Part 2: the program really maps location → item. Count every integer
  location (negative too) that maps to item 2026. Example: **40**.

---

## 2. Part 1: run it

### Parsing
1. Split on `" if acc "` first: the guard is optional.
2. Guard = `"<"` or `">"` plus a number.
3. Body after `"acc = "`:
   - starts with `"acc + "` → `Add(X)`
   - ends with `" - acc"` → `Reflect(X)`
4. Numbers can be negative (`acc + -3`); `parse::<i64>()` handles that.

### Running
```
for each instruction:
    if guard allows acc: acc = op(acc)
```
Behavior lives on the enums: `Op::apply`, `Guard::allows`.

### Hand-check of the example
2026 → (skip) → −488 → (skip) → 25 → (skip) → 3912 → 861 → (skip) → 3904
→ (skip) → (skip) → **3545** ✅

---

## 3. Part 2: run it backwards

### 3.1 Why brute force can't work
Locations are unbounded integers. "Try them all" is infinite; a fixed window is a guess.

### 3.2 Each instruction as a function
| Instruction | Function | Slope |
|---|---|---|
| `acc + X` | `a ↦ a + X` | +1 |
| `X - acc` | `a ↦ X − a` | −1 |
| guard | apply only on part of the number line | |

Slope ±1 means each branch is **one-to-one**: a value has at most one source per branch.
With a guard there are two branches (ran / skipped), so **at most 2 sources** per value.

### 3.3 Preimage of a single value
For `acc = acc + 10 if acc < 100`, target `v = 105`:
- ran: `a + 10 = 105` → `a = 95`; guard `95 < 100` ✓
- skipped: `a = 105`; guard refuses `105` ✓
→ sources `{95, 105}`.

Target `50`: ran → `40` ✓; skipped → `50`, but `50 < 100` would have run → ✗.
→ sources `{40}`.

### 3.4 Why the answer is finite
Start with one value. Going back through n instructions, the set at most doubles each step
→ at most 2ⁿ sources. Finite, even though the domain is infinite.

### 3.5 Ranges instead of points
The example answer has runs like 421–424, so track inclusive ranges `[l, h]`.
Backwards through one instruction:

| Case | Source range |
|---|---|
| ran, `acc + X` | `[l − X, h − X]` ∩ allowed |
| ran, `X − acc` | `[X − h, X − l]` ∩ allowed (ends swap!) |
| skipped | `[l, h]` ∩ refused |

Guard regions on integers:
- `acc < y`: allowed `≤ y − 1`, refused `≥ y`
- `acc > y`: allowed `≥ y + 1`, refused `≤ y`

After each step: sort and **merge** ranges that overlap or touch.
Answer = total length `Σ (h − l + 1)`.

### 3.6 Why there's no double counting
The program is a function: each location has exactly one output.
So sources of different targets never overlap, and the two branches of one instruction
cover disjoint regions (allowed vs refused).

### 3.7 Algorithm
```
spans = [(2026, 2026)]
for instruction in program, last to first:
    spans = merge(preimage(instruction, s) for s in spans)
answer = sum of lengths
```

---

## 4. Code map
| Function | Responsibility |
|---|---|
| `parse_line` / `parse` | text → `Instr { op, guard }` |
| `Op::apply` | the operation on a value |
| `Guard::allows` | whether a value passes the guard |
| `run` | Part 1: forward execution |
| `clip` | narrow a span with optional bounds |
| `preimage` | sources of one span through one instruction |
| `merge` | sort + join overlapping/touching spans |
| `sources` | all sources of a target, as spans |
| `count_sources` | Part 2 answer |

---

## 5. Tests and what they prove
| Test | Proves |
|---|---|
| `parse_forms` | all four instruction shapes parse correctly |
| `small_examples` | 11 → 85; guard stops at 100 and stays |
| `example_program` | 2026 → 3545 |
| `preimage_two_sources` | 105 has two sources, 50 has one |
| `example_sources` | the exact 40 locations from the puzzle |
| `backwards_agrees_with_forwards` | for every x in −5000..10000, `run(x) == 2026` ⇔ x in a span |

The last test is the strongest: the simple forward solver referees the clever backward one.

---

## 6. Theory glossary
- **Preimage**: all inputs that a function maps into a given set.
- **Injective (one-to-one)**: different inputs give different outputs. Slope ±1 maps are.
- **Piecewise function**: different rules on different parts of the input (the guard).
- **Interval arithmetic**: computing with whole ranges instead of single values.
- **Interval merging**: sort by start, extend the last range while the next touches it.

---

## 7. Rust patterns
```rust
// optional suffix
match line.split_once(" if acc ") { Some((body, cond)) => …, None => (line, Guard::Always) }

// body shape by prefix / suffix
if let Some(x) = expr.strip_prefix("acc + ") { … }
let x = expr.strip_suffix(" - acc").expect("unknown instruction");

// behavior on enums
impl Op { fn apply(self, acc: i64) -> i64 { … } }

// Option bounds instead of i64::MIN / i64::MAX (no overflow)
let l = lo.map_or(l, |v| l.max(v));

// bool → Option
(l <= h).then_some((l, h))

// two Options into one Vec, skipping Nones
ran.into_iter().chain(skipped).collect()

// walk a slice backwards
for &instr in program.iter().rev() { … }

// expand spans back to values (for tests)
spans.iter().flat_map(|&(l, h)| l..=h)

// mutate the last element in place while merging
match out.last_mut() { Some(last) if l <= last.1 + 1 => last.1 = last.1.max(h), _ => out.push((l, h)) }
```

---

## 8. Lessons
- Name operations for what they **do** (`Reflect`, not `Sub`): it made the
  backward math (ends swap) obvious.
- When the question is "which inputs give X?", think **preimage**, not search.
- When answers come in runs, switch from points to **ranges**.
- Use `Option` bounds instead of sentinel extremes to avoid overflow.
- Keep the forward solver as a referee for the backward one.

## 9. Ideas I didn't need
- **Forward piecewise composition**: split the number line into pieces, each with
  a map `±x + b`, then count pieces whose image hits 2026. Same answer,
  but needs more pieces than the backward method needs ranges.
- **Point-by-point backward search**: fine for small answers; ranges are safer.