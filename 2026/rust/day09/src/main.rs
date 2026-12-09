//! Day 9: Peaceful Parlor.
//!
//! Damaged traces are deduced by constraint propagation: two neighboring
//! tiles must agree on whether the wire between them exists.

/// State of a possible wire between two neighboring tiles.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Wire {
    Unknown,
    On,
    Off,
}

/// The board as a graph: one node per tile, one edge per pair of
/// neighboring non-obstruction tiles. Tile index is `r * cols + c`.
struct Graph {
    cols: usize,
    /// Every possible wire, as its two tile indices.
    edges: Vec<(usize, usize)>,
    /// For each tile, the wires touching it.
    touching: Vec<Vec<usize>>,
    /// Tiles that must be on the loop (every non-obstruction tile).
    tiles: Vec<usize>,
}

impl Graph {
    /// The direction bit pointing from tile `t` along wire `e`.
    fn direction(&self, t: usize, e: usize) -> u8 {
        let (a, b) = self.edges[e];
        let other = if a == t { b } else { a };
        let same_row = other / self.cols == t / self.cols;
        match (same_row, other > t) {
            (true, true) => E,
            (true, false) => W,
            (false, true) => S,
            (false, false) => N,
        }
    }
}

/// Connection directions as bits.
const N: u8 = 1;
const E: u8 = 2;
const S: u8 = 4;
const W: u8 = 8;

/// Every trace shape: symbol, directions it connects, base print time.
const SHAPES: [(char, u8, u64); 6] = [
    ('|', N | S, 2),
    ('-', E | W, 3),
    ('F', S | E, 5),
    ('7', S | W, 7),
    ('L', N | E, 11),
    ('J', N | W, 13),
];

/// A tile: `None` is an obstruction; `Some(shapes)` lists the shapes still possible.
type Board = Vec<Vec<Option<Vec<u8>>>>;

/// Parses the sketch. `.` starts with all six shapes possible.
fn parse(input: &str) -> Board {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            line.chars()
                .map(|ch| match ch {
                    '#' => None,
                    '.' => Some(SHAPES.iter().map(|s| s.1).collect()),
                    _ => Some(vec![
                        SHAPES.iter().find(|s| s.0 == ch).expect("unknown tile").1,
                    ]),
                })
                .collect()
        })
        .collect()
}

/// For each direction: its bit, the row/col step to the neighbor, and the opposite bit.
const DIRS: [(u8, isize, isize, u8); 4] =
    [(N, -1, 0, S), (E, 0, 1, W), (S, 1, 0, N), (W, 0, -1, E)];

/// Whether the tile at `(r, c)` could connect toward `dir`, and whether it could not.
/// Obstructions and positions off the board never connect.
fn options(board: &Board, r: isize, c: isize, dir: u8) -> (bool, bool) {
    if r < 0 || c < 0 {
        return (false, true);
    }
    match board.get(r as usize).and_then(|row| row.get(c as usize)) {
        Some(Some(shapes)) => (
            shapes.iter().any(|&m| (m & dir) != 0),
            shapes.iter().any(|&m| (m & dir) == 0),
        ),
        _ => (false, true),
    }
}

/// Removes shapes that can't agree with their neighbors, until nothing changes.
///
/// Panics if a tile runs out of possible shapes (contradictory sketch).
fn deduce(board: &mut Board) {
    loop {
        let mut changed = false;
        for r in 0..board.len() {
            for c in 0..board[r].len() {
                let Some(shapes) = &board[r][c] else { continue };
                let before = shapes.len();
                let kept: Vec<u8> = shapes
                    .iter()
                    .copied()
                    .filter(|&m| {
                        DIRS.iter().all(|&(d, dr, dc, back)| {
                            let (can, can_not) =
                                options(board, r as isize + dr, c as isize + dc, back);
                            if (m & d) != 0 {
                                can
                            } else {
                                can_not
                            }
                        })
                    })
                    .collect();
                assert!(!kept.is_empty(), "no shape fits at row {r}, col {c}");
                if kept.len() != before {
                    board[r][c] = Some(kept);
                    changed = true;
                }
            }
        }
        if !changed {
            return;
        }
    }
}

/// Draws the board: `#` for obstructions, the shape if deduced, `.` otherwise.
#[cfg(test)]
fn render(board: &Board) -> String {
    board
        .iter()
        .map(|row| {
            row.iter()
                .map(|tile| match tile.as_deref() {
                    None => '#',
                    Some([m]) => SHAPES.iter().find(|s| s.1 == *m).unwrap().0,
                    Some(_) => '.',
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Total print time of every known trace: base time × (1 + row + 1000 × col).
/// Obstructions and undeduced tiles cost nothing.
fn print_time(board: &Board) -> u64 {
    let mut total = 0;
    for (r, row) in board.iter().enumerate() {
        for (c, tile) in row.iter().enumerate() {
            if let Some([m]) = tile.as_deref() {
                let base = SHAPES.iter().find(|s| s.1 == *m).unwrap().2;
                total += base * (1 + r as u64 + 1000 * c as u64);
            }
        }
    }
    total
}

/// Builds the wire graph. Known traces fix their wires on or off.
///
/// Panics if two known traces disagree about a shared wire.
fn build(board: &Board) -> (Graph, Vec<Wire>) {
    let (rows, cols) = (board.len(), board[0].len());
    let open = |r: usize, c: usize| board[r][c].is_some();
    let mut edges = vec![];
    let mut touching = vec![vec![]; rows * cols];
    let mut tiles = vec![];
    for r in 0..rows {
        for c in 0..cols {
            if !open(r, c) {
                continue;
            }
            tiles.push(r * cols + c);
            for (nr, nc) in [(r, c + 1), (r + 1, c)] {
                if nr < rows && nc < cols && open(nr, nc) {
                    let id = edges.len();
                    edges.push((r * cols + c, nr * cols + nc));
                    touching[r * cols + c].push(id);
                    touching[nr * cols + nc].push(id);
                }
            }
        }
    }
    let g = Graph {
        cols,
        edges,
        touching,
        tiles,
    };

    let mut wires = vec![Wire::Unknown; g.edges.len()];
    for &t in &g.tiles {
        if let Some([m]) = board[t / cols][t % cols].as_deref() {
            for &e in &g.touching[t] {
                let want = if (m & g.direction(t, e)) != 0 {
                    Wire::On
                } else {
                    Wire::Off
                };
                assert!(
                    wires[e] == Wire::Unknown || wires[e] == want,
                    "known traces disagree"
                );
                wires[e] = want;
            }
        }
    }
    (g, wires)
}

/// Union-find lookup with path compression.
fn root(parent: &mut [usize], x: usize) -> usize {
    if parent[x] != x {
        let r = root(parent, parent[x]);
        parent[x] = r;
    }
    parent[x]
}

/// Enforces "one single loop".
///
/// A closed loop that misses some tiles is a contradiction. An unknown wire
/// joining two tiles of the same path is cut, unless both tiles are the path's
/// two ends and the path already covers every tile; then it closes the loop.
///
/// Returns `None` on contradiction, otherwise whether any wire changed.
fn close_loops(g: &Graph, wires: &mut [Wire]) -> Option<bool> {
    let n = g.touching.len();
    let mut parent: Vec<usize> = (0..n).collect();
    let mut size = vec![1usize; n];
    let mut degree = vec![0usize; n];
    for (e, &(a, b)) in g.edges.iter().enumerate() {
        if wires[e] != Wire::On {
            continue;
        }
        degree[a] += 1;
        degree[b] += 1;
        let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
        if ra == rb {
            if size[ra] < g.tiles.len() {
                return None;
            }
        } else {
            parent[ra] = rb;
            size[rb] += size[ra];
        }
    }
    let mut changed = false;
    for (e, &(a, b)) in g.edges.iter().enumerate() {
        if wires[e] != Wire::Unknown {
            continue;
        }
        let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
        if ra == rb {
            let closes_everything = size[ra] == g.tiles.len() && degree[a] == 1 && degree[b] == 1;
            wires[e] = if closes_everything {
                Wire::On
            } else {
                Wire::Off
            };
            changed = true;
        }
    }
    Some(changed)
}

/// Applies the wire-count rules and the single-loop rule until nothing changes.
///
/// Returns `false` if the wires can't form a valid loop.
fn propagate(g: &Graph, wires: &mut [Wire]) -> bool {
    loop {
        let mut changed = false;
        for &t in &g.tiles {
            let count = |w| g.touching[t].iter().filter(|&&e| wires[e] == w).count();
            let (on, unknown) = (count(Wire::On), count(Wire::Unknown));
            if on > 2 || on + unknown < 2 {
                return false;
            }
            if unknown > 0 && (on == 2 || on + unknown == 2) {
                let fill = if on == 2 { Wire::Off } else { Wire::On };
                for &e in &g.touching[t] {
                    if wires[e] == Wire::Unknown {
                        wires[e] = fill;
                    }
                }
                changed = true;
            }
        }
        match close_loops(g, wires) {
            None => return false,
            Some(c) => changed |= c,
        }
        if !changed {
            return true;
        }
    }
}

/// Chooses an unknown wire to guess, preferring one at the open end of a path.
fn pick(g: &Graph, wires: &[Wire]) -> Option<usize> {
    let at_path_end = g.tiles.iter().find_map(|&t| {
        let on = g.touching[t]
            .iter()
            .filter(|&&e| wires[e] == Wire::On)
            .count();
        if on != 1 {
            return None;
        }
        g.touching[t]
            .iter()
            .copied()
            .find(|&e| wires[e] == Wire::Unknown)
    });
    at_path_end.or_else(|| wires.iter().position(|&w| w == Wire::Unknown))
}

/// Depth-first search: propagate, then guess a wire on and off, backtracking on contradictions.
fn search(g: &Graph, mut wires: Vec<Wire>) -> Option<Vec<Wire>> {
    if !propagate(g, &mut wires) {
        return None;
    }
    let Some(e) = pick(g, &wires) else {
        return Some(wires); // every wire decided, and propagate proved it's one loop
    };
    for choice in [Wire::On, Wire::Off] {
        let mut next = wires.clone();
        next[e] = choice;
        if let Some(done) = search(g, next) {
            return Some(done);
        }
    }
    None
}

/// Repairs every damaged trace so all traces form one closed loop.
///
/// Panics if no single loop fits the sketch.
fn repair(board: &Board) -> Board {
    let (g, wires) = build(board);
    let wires = search(&g, wires).expect("no single loop fits the sketch");
    let mut fixed = board.clone();
    for &t in &g.tiles {
        let mask = g.touching[t]
            .iter()
            .filter(|&&e| wires[e] == Wire::On)
            .fold(0, |m, &e| m | g.direction(t, e));
        fixed[t / g.cols][t % g.cols] = Some(vec![mask]);
    }
    fixed
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let mut board = parse(&input);
    deduce(&mut board);
    let fixed = repair(&parse(&input));
    println!("Part 1: {}", print_time(&board));
    println!("Part 2: {}", print_time(&fixed));
}

#[cfg(test)]
mod tests {
    use super::*;

    const TINY: &str = "F-7\n|#|\nL-J\n";

    const SMALL: &str = "...#..\n......\nF...F.\nL..7..\n......\n...#..\n";
    const LARGE: &str = "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........\n";

    #[test]
    fn parse_tiles() {
        let b = parse(TINY);
        assert_eq!(b[0][0], Some(vec![S | E])); // F
        assert_eq!(b[1][1], None); // #
        assert_eq!(parse(".")[0][0].as_ref().unwrap().len(), 6);
    }

    #[test]
    fn deduces_small_example() {
        let mut b = parse(SMALL);
        deduce(&mut b);
        assert_eq!(render(&b), "F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ");
    }

    #[test]
    fn deduces_large_example() {
        let mut b = parse(LARGE);
        deduce(&mut b);
        assert_eq!(
        render(&b),
        "F7F-.....7\n|||F..|L..\n..||FJL-..\n...LJF-..J\nL..7#L..-7\nF..JF-.F7|\n|F7#L..|||\n|||F...JLJ\n||||..---7\nLJLJL----J"
    );
    }

    #[test]
    fn print_times() {
        for (input, want) in [(TINY, 50104), (SMALL, 290521), (LARGE, 1853455)] {
            let mut b = parse(input);
            deduce(&mut b);
            assert_eq!(print_time(&b), want);
        }
    }

    #[test]
    fn tiny_board_wires() {
        let (g, wires) = build(&parse(TINY));
        assert_eq!(g.tiles.len(), 8); // 9 tiles minus the #
        assert_eq!(g.edges.len(), 8); // a ring of 8 wires
        assert!(wires.iter().all(|&w| w == Wire::On));
    }

    #[test]
    fn repairs_examples() {
        let small = repair(&parse(SMALL));
        assert_eq!(
            render(&small),
            "F-7#F7\nL7|FJ|\nFJLJFJ\nL7F7L7\nFJ|L7|\nL-J#LJ"
        );
        assert_eq!(print_time(&small), 662985);

        let large = repair(&parse(LARGE));
        assert_eq!(
        render(&large),
        "F7F-7F7F-7\n|||FJ||L7|\n||||FJL-J|\n|LJLJF---J\nL--7#L---7\nF--JF-7F7|\n|F7#L7||||\n|||F7|LJLJ\n|||||L---7\nLJLJL----J"
    );
        assert_eq!(print_time(&large), 2663193);
    }
}
