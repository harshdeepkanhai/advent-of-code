//! Day 10: Icy Expanse.
//!
//! Each region is a maze of robots and shelters.
//!
//! - Part 1: robots move one at a time and are interchangeable, so the answer
//!   is the cheapest assignment of robots to shelters by maze distance.
//! - Part 2: every instruction moves all robots. Each robot becomes a small
//!   state machine, and A* searches their combined state.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

type Pos = (usize, usize);

/// One maze region with its robot starts and shelters.
struct Region {
    grid: Vec<Vec<u8>>,
    robots: Vec<Pos>,
    shelters: Vec<Pos>,
}

impl Region {
    fn new(grid: Vec<Vec<u8>>) -> Self {
        let find = |ch: u8| -> Vec<Pos> {
            grid.iter()
                .enumerate()
                .flat_map(|(r, row)| {
                    row.iter()
                        .enumerate()
                        .filter(move |&(_, &b)| b == ch)
                        .map(move |(c, _)| (r, c))
                })
                .collect()
        };
        let (robots, shelters) = (find(b'@'), find(b'S'));
        Region {
            grid,
            robots,
            shelters,
        }
    }
}

/// Splits the input into regions at blank lines (works with `\r\n` too).
fn parse(input: &str) -> Vec<Region> {
    let mut regions = vec![];
    let mut rows: Vec<Vec<u8>> = vec![];
    for line in input.lines().map(str::trim_end).chain(std::iter::once("")) {
        if line.is_empty() {
            if !rows.is_empty() {
                regions.push(Region::new(std::mem::take(&mut rows)));
            }
        } else {
            rows.push(line.as_bytes().to_vec());
        }
    }
    regions
}

/// Steps from `start` to every reachable tile; `None` for crystals and unreachable tiles.
fn distances(grid: &[Vec<u8>], start: Pos) -> Vec<Vec<Option<u32>>> {
    let mut dist = vec![vec![None; grid[0].len()]; grid.len()];
    dist[start.0][start.1] = Some(0);
    let mut queue = VecDeque::from([start]);
    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r][c].unwrap();
        let neighbors = [
            (r.wrapping_sub(1), c),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r, c + 1),
        ];
        for (nr, nc) in neighbors {
            let open = grid
                .get(nr)
                .and_then(|row| row.get(nc))
                .is_some_and(|&b| b != b'#');
            if open && dist[nr][nc].is_none() {
                dist[nr][nc] = Some(d + 1);
                queue.push_back((nr, nc));
            }
        }
    }
    dist
}

/// Cheapest way to give every robot its own shelter, or `None` if impossible.
///
/// `cost[i][j]` is robot `i`'s distance to shelter `j` (`None` = unreachable).
/// Dynamic programming over robots, remembering which shelters are taken as a bitmask.
fn min_assignment(cost: &[Vec<Option<u32>>]) -> Option<u32> {
    let shelters = cost.first().map_or(0, Vec::len);
    let mut best: Vec<Option<u32>> = vec![None; 1 << shelters];
    best[0] = Some(0);
    for row in cost {
        let mut next = vec![None; 1 << shelters];
        for (taken, &so_far) in best.iter().enumerate() {
            let Some(so_far) = so_far else { continue };
            for (j, &c) in row.iter().enumerate() {
                let (Some(c), true) = (c, taken & (1 << j) == 0) else {
                    continue;
                };
                let slot: &mut Option<u32> = &mut next[taken | (1 << j)];
                let total = so_far + c;
                if slot.is_none_or(|old| total < old) {
                    *slot = Some(total);
                }
            }
        }
        best = next;
    }
    best.into_iter().flatten().min()
}

/// Fewest total instructions to put every robot of a region in its own shelter.
fn region_cost(region: &Region) -> u32 {
    let cost: Vec<Vec<Option<u32>>> = region
        .robots
        .iter()
        .map(|&robot| {
            let d = distances(&region.grid, robot);
            region.shelters.iter().map(|&(r, c)| d[r][c]).collect()
        })
        .collect();
    min_assignment(&cost).expect("robots can't all reach a shelter")
}

/// Product of every region's cost under the given strategy.
fn product(regions: &[Region], cost: fn(&Region) -> u32) -> u64 {
    regions.iter().map(|r| cost(r) as u64).product()
}

/// Every tile a robot can reach from `start`.
fn compartment(grid: &[Vec<u8>], start: Pos) -> Vec<Pos> {
    let dist = distances(grid, start);
    let mut tiles = vec![];
    for (r, row) in dist.iter().enumerate() {
        for (c, d) in row.iter().enumerate() {
            if d.is_some() {
                tiles.push((r, c));
            }
        }
    }
    tiles
}

/// A robot's compartment relative to its start: each reachable tile as
/// `(dr, dc, is_shelter)`. Robots with equal signatures move identically.
fn signature(region: &Region, robot: Pos) -> Vec<(isize, isize, bool)> {
    let mut sig: Vec<_> = compartment(&region.grid, robot)
        .into_iter()
        .map(|(r, c)| {
            let dr = r as isize - robot.0 as isize;
            let dc = c as isize - robot.1 as isize;
            (dr, dc, region.grid[r][c] == b'S')
        })
        .collect();
    sig.sort();
    sig
}

/// Instruction directions: up, down, left, right.
const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// One robot's compartment as a small state machine.
struct Machine {
    /// `next[s][d]`: the state after instruction `d` from state `s`.
    next: Vec<[u16; 4]>,
    /// Fewest steps from each state to the nearest shelter (`u32::MAX` if none).
    to_shelter: Vec<u32>,
    start: u16,
}

/// Builds the state machine for the robot starting at `robot`.
///
/// States are the tiles of its compartment; a blocked move keeps the state.
fn machine(region: &Region, robot: Pos) -> Machine {
    let tiles = compartment(&region.grid, robot);
    let index: HashMap<Pos, u16> = tiles
        .iter()
        .enumerate()
        .map(|(i, &p)| (p, i as u16))
        .collect();
    let next: Vec<[u16; 4]> = tiles
        .iter()
        .enumerate()
        .map(|(i, &(r, c))| {
            DIRS.map(|(dr, dc)| {
                let to = (r.wrapping_add_signed(dr), c.wrapping_add_signed(dc));
                index.get(&to).copied().unwrap_or(i as u16)
            })
        })
        .collect();

    let mut to_shelter = vec![u32::MAX; tiles.len()];
    let mut queue = VecDeque::new();
    for (i, &(r, c)) in tiles.iter().enumerate() {
        if region.grid[r][c] == b'S' {
            to_shelter[i] = 0;
            queue.push_back(i);
        }
    }
    while let Some(s) = queue.pop_front() {
        for &t in &next[s] {
            let t = t as usize;
            if to_shelter[t] == u32::MAX {
                to_shelter[t] = to_shelter[s] + 1;
                queue.push_back(t);
            }
        }
    }
    Machine {
        next,
        to_shelter,
        start: index[&robot],
    }
}

/// Fewest broadcast instructions until every robot sits in a shelter at once.
///
/// Each robot is a [`Machine`]; robots with identical compartments are
/// searched only once. A* search over the combined state, using the farthest
/// robot's distance to a shelter as the (never overestimating) heuristic.
///
/// Panics if robots share a compartment, the state doesn't fit in a `u128`,
/// or the robots can never all be sheltered.
fn broadcast_cost(region: &Region) -> u32 {
    for &a in &region.robots {
        let comp = compartment(&region.grid, a);
        assert!(
            region.robots.iter().all(|&b| b == a || !comp.contains(&b)),
            "robots share a compartment"
        );
    }

    let mut seen_sigs = HashSet::new();
    let machines: Vec<Machine> = region
        .robots
        .iter()
        .copied()
        .filter(|&r| seen_sigs.insert(signature(region, r)))
        .map(|r| machine(region, r))
        .collect();

    let bits = machines
        .iter()
        .map(|m| usize::BITS - (m.next.len() - 1).leading_zeros())
        .max()
        .unwrap_or(1)
        .max(1);
    assert!(
        machines.len() as u32 * bits <= 128,
        "state doesn't fit in a u128"
    );
    let key = |s: &[u16]| s.iter().fold(0u128, |k, &x| (k << bits) | x as u128);
    let guess = |s: &[u16]| {
        s.iter()
            .zip(&machines)
            .map(|(&x, m)| m.to_shelter[x as usize])
            .max()
            .unwrap_or(0)
    };

    let start: Vec<u16> = machines.iter().map(|m| m.start).collect();
    let mut best = HashMap::from([(key(&start), 0u32)]);
    let mut heap = BinaryHeap::from([Reverse((guess(&start), 0u32, start))]);
    while let Some(Reverse((_, steps, state))) = heap.pop() {
        if guess(&state) == 0 {
            return steps;
        }
        if best[&key(&state)] < steps {
            continue;
        }
        for d in 0..4 {
            let next: Vec<u16> = state
                .iter()
                .zip(&machines)
                .map(|(&x, m)| m.next[x as usize][d])
                .collect();
            let k = key(&next);
            if best.get(&k).is_none_or(|&old| steps + 1 < old) {
                best.insert(k, steps + 1);
                let priority = (steps + 1).saturating_add(guess(&next));
                heap.push(Reverse((priority, steps + 1, next)));
            }
        }
    }
    panic!("robots can never all be sheltered at once");
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let regions = parse(&input);
    println!("Part 1: {}", product(&regions, region_cost));
    println!("Part 2: {}", product(&regions, broadcast_cost));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn parse_regions() {
        let regions = parse(EXAMPLE);
        let counts: Vec<_> = regions
            .iter()
            .map(|r| (r.robots.len(), r.shelters.len()))
            .collect();
        assert_eq!(counts, vec![(3, 3), (4, 4), (3, 3)]);
    }

    #[test]
    fn walk_to_shelter() {
        let region = &parse(EXAMPLE)[0];
        let d = distances(&region.grid, region.robots[0]);
        assert_eq!(d[5][5], Some(8)); // DDDDRRRR
    }

    #[test]
    fn greedy_trap() {
        let cost = vec![vec![Some(1), Some(2)], vec![Some(1), Some(100)]];
        assert_eq!(min_assignment(&cost), Some(3)); // not 101
    }

    #[test]
    fn region_costs() {
        let costs: Vec<u32> = parse(EXAMPLE).iter().map(region_cost).collect();
        assert_eq!(costs, vec![28, 36, 48]);
    }

    #[test]
    fn machine_blocks_at_crystal() {
        let region = &parse(EXAMPLE)[0];
        let m = machine(region, region.robots[0]);
        let right = 3;
        assert_eq!(m.next[m.start as usize][right], m.start); // crystal to the right
        assert_eq!(m.to_shelter[m.start as usize], 8);
    }

    #[test]
    fn broadcast_costs() {
        let costs: Vec<u32> = parse(EXAMPLE).iter().map(broadcast_cost).collect();
        assert_eq!(costs, vec![21, 16, 34]);
    }

    #[test]
    fn example_products() {
        let regions = parse(EXAMPLE);
        assert_eq!(product(&regions, region_cost), 48384);
        assert_eq!(product(&regions, broadcast_cost), 11424);
    }
}
