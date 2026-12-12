//! Day 12: Unfathomable Workshop.
//!
//! A self-similar map: room templates expand recursively, then every room
//! becomes a small mundane tile with one door per side. The full map is far
//! too big to build, so tiles are reduced to their doors and located by digits.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

/// One room type: its recursive template and its mundane tile.
struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<u8>>,
}

/// Splits text into blocks of consecutive non-empty lines.
fn paragraphs(input: &str) -> Vec<Vec<&str>> {
    let mut out = vec![];
    let mut current = vec![];
    for line in input.lines().map(str::trim_end).chain(std::iter::once("")) {
        if line.is_empty() {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
        } else {
            current.push(line);
        }
    }
    out
}

/// Parses every `Room "X":` section into its recursive and mundane diagrams.
fn parse(input: &str) -> HashMap<char, Room> {
    let paras = paragraphs(input);
    let mut rooms = HashMap::new();
    let mut i = 0;
    while i < paras.len() {
        let name = paras[i][0]
            .strip_prefix("Room \"")
            .and_then(|s| s.chars().next())
            .expect("expected a room header");
        let (recursive, mundane, used) = if paras[i].len() > 1 {
            (&paras[i][1..], paras[i + 1].as_slice(), 2)
        } else {
            (paras[i + 1].as_slice(), paras[i + 2].as_slice(), 3)
        };
        rooms.insert(
            name,
            Room {
                recursive: recursive.iter().map(|l| l.chars().collect()).collect(),
                mundane: mundane.iter().map(|l| l.as_bytes().to_vec()).collect(),
            },
        );
        i += used;
    }
    rooms
}

/// Door indices. The opposite door of `d` is `(d + 2) % 4`.
const NORTH: usize = 0;
const EAST: usize = 1;
const SOUTH: usize = 2;
const WEST: usize = 3;

/// A mundane tile reduced to its four door cells and the walking distance between them.
struct Tile {
    doors: [(usize, usize); 4],
    dist: [[Option<u32>; 4]; 4],
}

/// Steps from `start` to every cell of a small grid; `None` for walls and unreachable cells.
fn bfs(grid: &[Vec<u8>], start: (usize, usize)) -> Vec<Vec<Option<u32>>> {
    let mut dist = vec![vec![None; grid[0].len()]; grid.len()];
    dist[start.0][start.1] = Some(0);
    let mut queue = VecDeque::from([start]);
    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r][c].unwrap();
        for (nr, nc) in [
            (r.wrapping_sub(1), c),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r, c + 1),
        ] {
            let open = grid
                .get(nr)
                .and_then(|row| row.get(nc))
                .is_some_and(|&b| b == b'.');
            if open && dist[nr][nc].is_none() {
                dist[nr][nc] = Some(d + 1);
                queue.push_back((nr, nc));
            }
        }
    }
    dist
}

/// Finds the single opening on each wall and the distances between all door pairs.
///
/// Panics if a wall doesn't have exactly one opening (corners excluded).
fn tile(mundane: &[Vec<u8>]) -> Tile {
    let m = mundane.len();
    let opening = |cells: Vec<(usize, usize)>| {
        let open: Vec<_> = cells
            .into_iter()
            .filter(|&(r, c)| mundane[r][c] == b'.')
            .collect();
        assert_eq!(open.len(), 1, "each wall needs exactly one opening");
        open[0]
    };
    let doors = [
        opening((1..m - 1).map(|c| (0, c)).collect()),
        opening((1..m - 1).map(|r| (r, m - 1)).collect()),
        opening((1..m - 1).map(|c| (m - 1, c)).collect()),
        opening((1..m - 1).map(|r| (r, 0)).collect()),
    ];
    let mut dist = [[None; 4]; 4];
    for (a, &start) in doors.iter().enumerate() {
        let steps = bfs(mundane, start);
        for (b, &(r, c)) in doors.iter().enumerate() {
            dist[a][b] = steps[r][c];
        }
    }
    Tile { doors, dist }
}

/// The room name at tile `(r, c)` after `levels` recursive expansions of `top`.
///
/// Each base-`n` digit of `r` and `c`, most significant first, picks a cell
/// in the current room's recursive template.
fn name_at(rooms: &HashMap<char, Room>, top: char, levels: u32, r: u64, c: u64) -> char {
    let n = rooms[&top].recursive.len() as u64;
    let mut name = top;
    for level in (0..=levels).rev() {
        let unit = n.pow(level);
        let (i, j) = ((r / unit % n) as usize, (c / unit % n) as usize);
        name = rooms[&name].recursive[i][j];
    }
    name
}

/// Fewest steps from the leftmost column to the rightmost column after
/// `levels` recursive expansions, using Dijkstra over tile doors.
fn crossing(rooms: &HashMap<char, Room>, top: char, levels: u32) -> u32 {
    let n = rooms[&top].recursive.len() as u64;
    let side = n.pow(levels + 1);
    let names: Vec<char> = rooms.keys().copied().collect();
    let index: HashMap<char, u8> = names
        .iter()
        .enumerate()
        .map(|(i, &c)| (c, i as u8))
        .collect();
    let tiles: Vec<Tile> = names.iter().map(|c| tile(&rooms[c].mundane)).collect();
    let kind: Vec<u8> = (0..side * side)
        .map(|t| index[&name_at(rooms, top, levels, t / side, t % side)])
        .collect();

    let node = |t: u64, d: usize| t as usize * 4 + d;
    let mut dist = vec![u32::MAX; (side * side * 4) as usize];
    let mut heap = BinaryHeap::new();
    for r in 0..side {
        let id = node(r * side, WEST);
        dist[id] = 0;
        heap.push(Reverse((0u32, id)));
    }
    while let Some(Reverse((d, id))) = heap.pop() {
        if d > dist[id] {
            continue;
        }
        let (t, door) = ((id / 4) as u64, id % 4);
        let (r, c) = (t / side, t % side);
        if door == EAST && c == side - 1 {
            return d;
        }
        let here = &tiles[kind[t as usize] as usize];
        let mut relax = |to: usize, nd: u32| {
            if nd < dist[to] {
                dist[to] = nd;
                heap.push(Reverse((nd, to)));
            }
        };
        for other in 0..4 {
            if let Some(w) = here.dist[door][other] {
                relax(node(t, other), d + w);
            }
        }
        let neighbor = match door {
            NORTH if r > 0 => Some(t - side),
            EAST if c + 1 < side => Some(t + 1),
            SOUTH if r + 1 < side => Some(t + side),
            WEST if c > 0 => Some(t - 1),
            _ => None,
        };
        if let Some(nt) = neighbor {
            let there = &tiles[kind[nt as usize] as usize];
            let back = (door + 2) % 4;
            let lined_up = if door == EAST || door == WEST {
                here.doors[door].0 == there.doors[back].0
            } else {
                here.doors[door].1 == there.doors[back].1
            };
            if lined_up {
                relax(node(nt, back), d + 1);
            }
        }
    }
    panic!("no way across");
}

/// Builds the full cell map and runs plain BFS. Only feasible for tiny levels.
#[cfg(test)]
fn crossing_brute(rooms: &HashMap<char, Room>, top: char, levels: u32) -> u32 {
    let n = rooms[&top].recursive.len() as u64;
    let m = rooms[&top].mundane.len() as u64;
    let w = n.pow(levels + 1) * m;
    let open = |r: u64, c: u64| {
        rooms[&name_at(rooms, top, levels, r / m, c / m)].mundane[(r % m) as usize]
            [(c % m) as usize]
            == b'.'
    };
    let mut dist = vec![u32::MAX; (w * w) as usize];
    let mut queue = VecDeque::new();
    for r in 0..w {
        if open(r, 0) {
            dist[(r * w) as usize] = 0;
            queue.push_back((r, 0));
        }
    }
    while let Some((r, c)) = queue.pop_front() {
        let d = dist[(r * w + c) as usize];
        if c == w - 1 {
            return d;
        }
        for (nr, nc) in [
            (r.wrapping_sub(1), c),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r, c + 1),
        ] {
            if nr < w && nc < w && open(nr, nc) && dist[(nr * w + nc) as usize] == u32::MAX {
                dist[(nr * w + nc) as usize] = d + 1;
                queue.push_back((nr, nc));
            }
        }
    }
    panic!("no way across");
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

    #[test]
    fn parse_rooms() {
        let rooms = parse(EXAMPLE);
        assert_eq!(rooms.len(), 4);
        assert_eq!(
            rooms[&'T'].recursive[2],
            "TTt2T".chars().collect::<Vec<_>>()
        );
        assert_eq!(rooms[&'2'].mundane[1], b"#..##".to_vec());
    }

    #[test]
    fn tile_doors() {
        let rooms = parse(EXAMPLE);
        let t = tile(&rooms[&'T'].mundane);
        assert_eq!(t.doors, [(0, 2), (2, 4), (4, 2), (2, 0)]);
        assert_eq!(t.dist[WEST][EAST], Some(6)); // around the wall in the middle
        let nine = tile(&rooms[&'9'].mundane);
        assert_eq!(nine.dist[NORTH][SOUTH], None); // 9's north door is a dead end
    }

    #[test]
    fn locate_by_digits() {
        let rooms = parse(EXAMPLE);
        let row0: String = (0..25).map(|c| name_at(&rooms, 'T', 1, 0, c)).collect();
        assert_eq!(row0, "9222992299t9tt9t9tt992229");
        let row12: String = (0..25).map(|c| name_at(&rooms, 'T', 1, 12, c)).collect();
        assert_eq!(row12, "TTt2TTTt2Tt9t9t222t2TTt2T");
    }

    #[test]
    fn crossing_small_levels() {
        let rooms = parse(EXAMPLE);
        assert_eq!(crossing(&rooms, 'T', 0), 40);
        for levels in 0..=1 {
            assert_eq!(
                crossing(&rooms, 'T', levels),
                crossing_brute(&rooms, 'T', levels)
            );
        }
    }
}
