# Day 12: Unfathomable Workshop (FORTRAN 66)

> Same algorithm as the Rust solution (see `2026/rust/day12/NOTES.md`),
> rewritten the way programs were written on punched cards in 1966.

---

## 0. Map of this file
1. Build, run, test
2. The punched card: fixed-form layout
3. What FORTRAN 66 has
4. What it doesn't have (and the workarounds I used)
5. The five traps
6. Rust → FORTRAN 66 translation table
7. Code map
8. Errors I hit and what they taught me
9. Formatting and checks
10. History: was this realistic in 1966?
11. Lessons

---

## 1. Build, run, test
```sh
sudo apt install -y gfortran
gfortran -std=legacy -fimplicit-none -O2 -o day12 day12.f
./day12 < example.txt          # input comes from standard input (unit 5)
./day12 < input.txt
./test.sh                      # builds and checks the example
```
- `.f` = fixed-form source.
- `-std=legacy` accepts Hollerith constants and other old forms.
- `-fimplicit-none` is a modern safety net: undeclared names become errors.
- `-O2` because the exact solver uses large arrays.

Expected example output:
```
 TEMPLATE   5 TILE   5 ROOMS   4
 LEVEL  0 EXACT                  40. FAST                  40.
 LEVEL  1 EXACT                 222. FAST                 222.
 LEVEL  2 EXACT                1168. FAST                1168.
 LEVEL  3 EXACT                6006. FAST                6006.
 PART 1:            19472200.
```
My input: levels 0–1 give 1200 and 37552 (same as Rust), and Part 1 matches Rust.

---

## 2. The punched card: fixed-form layout
```
C     COLUMN 1 = 'C': THE WHOLE LINE IS A COMMENT
   10 CONTINUE        COLUMNS 1-5: STATEMENT LABEL
     1   , X          COLUMN 6: ANY CHARACTER = CONTINUATION
      X = 1           COLUMNS 7-72: THE STATEMENT
                      COLUMNS 73-80: IGNORED (CARD SEQUENCE NUMBERS)
```
- Anything past column 72 is **silently dropped**.
- Blanks inside columns 7–72 are ignored by the compiler.
- One line = one card.

---

## 3. What FORTRAN 66 has
| Feature | Form |
|---|---|
| Types | `INTEGER`, `REAL`, `DOUBLE PRECISION`, `LOGICAL` |
| Names | up to 6 characters |
| Implicit typing | names starting I–N are INTEGER, others REAL |
| Branches | `GO TO 10`, logical `IF (c) statement`, arithmetic `IF (x) 10, 20, 30` |
| Loops | `DO 10 I = 1, N` … `10 CONTINUE` |
| Shared storage | `COMMON /NAME/ …` |
| Initial values | `DATA DR /-1, 0, 1, 0/` |
| Text | Hollerith: `1HT` = the letter T stored in an integer |
| I/O | `READ (5, fmt)` card reader, `WRITE (6, fmt)` line printer |
| Subprograms | `SUBROUTINE`, typed `FUNCTION`, `CALL`, `RETURN`, `END` |
| End | `STOP` (or `STOP n` for an exit code) |

---

## 4. What it doesn't have (and my workarounds)
| Missing | Arrived | Workaround in day12.f |
|---|---|---|
| IF-THEN-ELSE blocks | 1977 | logical `IF` + `GO TO` |
| CHARACTER type | 1977 | one character per INTEGER via `80A1` format; compare with `DATA IDOT /1H./` |
| OPEN (files by name) | 1977 | read standard input: `./day12 < input.txt` |
| End-of-file test | 1977 (`END=`) | used `END=`, the one "future" feature (every vendor had an equivalent) |
| PARAMETER | 1977 | literal sizes (25, 64, 400000, 12000000) + comments |
| PROGRAM statement | 1977 | the main program simply starts |
| Lowercase | later | input needs it: `1Ho`, `1Hm` in `ISHDR` |
| INCLUDE | later | repeat the `COMMON /SCHEM/` declaration in every routine |
| Dynamic arrays | 1990 | fixed maximum sizes in COMMON |
| IMPLICIT NONE | 1990 | declare everything + `-fimplicit-none` |
| 64-bit integers | 1990 | DOUBLE PRECISION holds whole numbers exactly up to 2^53 ≈ 9×10^15 |
| Recursion | 1990 | not needed |
| Closures | never | `RELAX` is a separate subroutine reaching DIST through COMMON |
| Containers (heap) | never | hand-written `HPUSH` / `HPOP` on fixed arrays |

---

## 5. The five traps
1. **DO loops always run at least once** (even `DO 10 I = 1, 0`).
   → Loops that might run zero times are `GO TO` loops
   (template rows, tile rows, levels in `CRFAST`).
2. **DO parameters must be positive variables or constants**, no expressions.
   → `MM1 = M - 1` before `DO 10 I = 2, MM1`.
3. **No mixed-mode arithmetic.**
   → `D + 1.0D0`, never `D + 1`. (Integer → double is fine in an *assignment*.)
4. **Restricted subscripts**: `I`, `I+1`, `2*I-1`, but not `A(T*4+D)` or `A(B(I))`.
   → `RB = DOORS(1,B,K)` then `STEPS(RB, CB)`; `IT = T + 1` then `ROOMAT(IT)`.
5. **No short-circuit evaluation** for `.AND.` / `.OR.`.
   → Bounds checks on separate lines before indexing (`TBFS`, `CHILDD`, `HPOP`).

Also: FORMAT `nH` text must have **exactly n** characters, and the first
character of every printed line is **carriage control** (a space = normal line).

---

## 6. Rust → FORTRAN 66 translation
| Rust | FORTRAN 66 |
|---|---|
| `HashMap<char, Room>` | room number by linear search (`FINDRM`), arrays indexed by room number |
| `struct Room { recursive, mundane }` | `TMPL(25,25,64)`, `WALK(25,25,64)` in `COMMON /SCHEM/` |
| `enum` doors N/E/S/W = 0..3 | integers 1..4; opposite = `MOD(D+1,4)+1` |
| `BinaryHeap<Reverse<…>>` | `HPUSH` / `HPOP` on `COMMON /HEAP/` |
| `let mut relax = \|…\| …` | `SUBROUTINE RELAX` + `COMMON /WORK/` |
| `u64` distances, `u64::MAX` | `DOUBLE PRECISION`, `1.0D30` as infinity, `> 1.0D29` test |
| `Option<u32>` door distance | `1.0D30` for unreachable |
| `for level in (0..=k).rev()` | counter + `GO TO` (no counting down in DO) |
| `#[test]` | `test.sh`: run the job, `grep` the printout |
| `panic!("…")` | `WRITE` a message + `STOP n` |
| `std::env::args()` | standard input redirection |

---

## 7. Code map
| Routine | Responsibility |
|---|---|
| main | read, analyse, compare exact vs fast on small levels, print Part 1 |
| `LENTRM` | length of a line without trailing blanks |
| `NXTLIN` | next non-blank input line, one char per integer |
| `ISHDR` | does a line start with `Room "` |
| `FINDRM` | room number of a name |
| `READSC` | read all rooms; convert template names to room numbers |
| `FDOOR` | the single opening on one wall of a tile |
| `TBFS` | BFS inside a tile |
| `TILES` | door positions and the 4×4 door distance table per tile |
| `HPUSH` / `HPOP` | binary min-heap |
| `RELAX` | shorter distance found → store and push |
| `NAMEAT` | room at tile (r, c) via base-n digits |
| `LINEUP` | do two facing doors line up |
| `CROSS` | exact Dijkstra over tile doors (small levels) |
| `NODEOF` | node number of a child's door |
| `SCENT` | child at the center of a template side |
| `CHILDD` | Dijkstra over a template's children (side-center model) |
| `NEXTLV` | next level's side-center tables |
| `CRFAST` | the answer for 8 levels without building the map |

Limits: template/tile ≤ 25, rooms ≤ 64, exact solver ≤ 400,000 tiles,
heap ≤ 12,000,000 entries (≈ 170 MB of fixed arrays in total).

---

## 8. Errors I hit and what they taught me
1. **`collect2: error: ld returned 1 exit status`**
   I had lost the `LENTRM` function while editing. Each subprogram compiles
   separately; only the **linker** discovers a missing one
   (`undefined reference to 'lentrm_'`: gfortran lowercases names and adds `_`).
   In 1966 that would have cost a whole batch turnaround.
2. **`test.sh` stopped silently**
   The script expects the final output; at Gate 3 the program only printed
   level 0, so `grep -q` failed and `set -e` ended the script without a message.
   `./test.sh; echo $?` shows the exit code (1).
3. **Executable bit on `/mnt/c`**
   `chmod +x` may not reach Git on the Windows drive.
   `git update-index --chmod=+x test.sh`, then check `git ls-files -s test.sh`
   shows `100755`.

---

## 9. Formatting and checks
```sh
awk 'length > 72 { print NR ": " length }' day12.f      # must print nothing
gfortran -std=legacy -fimplicit-none -Wall -fsyntax-only day12.f
```
- `fprettify` is free-form only: don't use it on `.f` files.
- `findent` understands fixed form (check `findent -h` for flags);
  always rerun `./test.sh` after reformatting.
- VS Code: Modern Fortran extension, rulers at columns 6 and 72 for fixed form.

Conventions I followed: UPPERCASE, names ≤ 6 chars, labels by tens,
FORMAT statements at the end of each routine (labels 100+), a comment
banner before every routine, doubles first in COMMON blocks.

---

## 10. History: was this realistic in 1966?
- **Code size: yes.** ~500 lines = ~500 cards ≈ 9 cm of cards, a quarter box.
  Ordinary for the time. Programmers drew a diagonal stripe on the deck's
  edge to re-sort it if dropped; columns 73–80 held sequence numbers.
- **Memory: no.** The exact solver's ~170 MB is far beyond mid-1960s machines
  (tens of KB on small IBM System/360 models; under 1 MB on a CDC 6600).
- **But the fast model would fit**: a few KB of tables and a 1,444-node
  Dijkstra. The algorithm, not the hardware, makes the problem feasible.
- **Workflow:** coding forms → keypunch → hand the deck to the operator →
  printout hours later. Every typo meant another turnaround.

---

## 11. Lessons
- Constraints sharpen design: with no dynamic memory, I had to decide every
  limit up front and write it down.
- Old rules map to modern ideas: COMMON = globals, RELAX = a closure,
  HPUSH/HPOP = a library type I'd normally import.
- Know the language's traps before writing (zero-trip loops, no short-circuit,
  mixed-mode arithmetic, column 72).
- Keep an independent referee: the same exact-vs-fast check from Rust caught
  nothing here, which is exactly what it should do.
- A clever algorithm can make a "modern-sized" problem run on 1966 hardware.