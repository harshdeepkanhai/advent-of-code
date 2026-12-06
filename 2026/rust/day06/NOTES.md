# Day 6: Obscured Airfield (Rust)

## Part 1: middle of a tangled square grid
- Store wires as `HashMap<u32, HashSet<u32>>`, inserting both directions.
  HashSet ignores duplicate wires, so wire counts stay correct.
- Wire count reveals position: 2 = corner, 3 = edge, 4 = inside.
- Breadth-first search (`VecDeque`) gives step counts from any light.
- The middle is the only light equally far from all four corners.

## Part 2: unfold and orient
- Unfold with two adjacent corners A (0,0) and B (0,n-1):
  r = (dA + dB - (n-1)) / 2,  c = (dA - dB + (n-1)) / 2.
  n-1 = distance from A to the nearest other corner.
- Sort corners so the choice of A and B is repeatable (HashMap order is random).
- Orient with three anchors: real = p1 + dr·u + dc·v.
  Two difference equations → 2×2 system → Cramer's rule gives u and v.
  Flips, rotations and spacing are all absorbed into u and v.
- Three anchors, not two: two points can't tell a grid from its mirror.
- Sanity checks: every wire joins grid neighbors (|Δr| + |Δc| = 1);
  placing the anchors returns their given coordinates.

## Debugging lessons
- Read the input for facts: 1681 IDs → 41×41 grid.
- Squared anchor distances 106 and 1165 have gcd 1 → spacing 1, no tilt.
- AoC "wrong answer" vs "answered too recently" are different errors.