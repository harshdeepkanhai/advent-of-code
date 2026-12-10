//! Day 10: Icy Expanse.
//!
//! Each region is a maze. Robots are identical, so the answer per region is
//! the cheapest way to give every robot its own shelter, using maze distances.

use std::collections::HashSet;
use std::collections::VecDeque;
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

/// Product of every region's minimum instruction count.
fn product(regions: &[Region]) -> u64 {
    regions.iter().map(|r| region_cost(r) as u64).product()
}

/// Moves every robot one step in direction `(dr, dc)` at the same time.
///
/// A robot facing a crystal stays put. A robot that would land on a tile
/// another robot ends up on also stays put.
fn broadcast(grid: &[Vec<u8>], robots: &[Pos], (dr, dc): (isize, isize)) -> Vec<Pos> {
    let open = |(r, c): Pos| {
        grid.get(r)
            .and_then(|row| row.get(c))
            .is_some_and(|&b| b != b'#')
    };
    let mut next: Vec<Pos> = robots
        .iter()
        .map(|&(r, c)| {
            let to = (r.wrapping_add_signed(dr), c.wrapping_add_signed(dc));
            if open(to) {
                to
            } else {
                (r, c)
            }
        })
        .collect();
    loop {
        let mut changed = false;
        for i in 0..next.len() {
            let crowded = next
                .iter()
                .enumerate()
                .any(|(j, &p)| j != i && p == next[i]);
            if crowded && next[i] != robots[i] {
                next[i] = robots[i];
                changed = true;
            }
        }
        if !changed {
            return next;
        }
    }
}

/// Fewest broadcast instructions until every robot sits in a shelter at once.
///
/// Breadth-first search where one state is the positions of all robots.
/// Each state is packed into a `u128` (16 bits per robot) for fast hashing.
///
/// Panics if the region has more than 8 robots or can never be solved.
fn broadcast_cost(region: &Region) -> u32 {
    assert!(
        region.robots.len() <= 8,
        "too many robots to pack into a u128"
    );
    let width = region.grid[0].len();
    let key = |robots: &[Pos]| {
        robots
            .iter()
            .fold(0u128, |k, &(r, c)| (k << 16) | (r * width + c) as u128)
    };
    let shelters: HashSet<Pos> = region.shelters.iter().copied().collect();
    let sheltered = |robots: &[Pos]| robots.iter().all(|p| shelters.contains(p));

    let mut seen = HashSet::from([key(&region.robots)]);
    let mut frontier = vec![region.robots.clone()];
    let mut steps = 0;
    while !frontier.is_empty() {
        if frontier.iter().any(|robots| sheltered(robots)) {
            return steps;
        }
        let mut next = vec![];
        for robots in &frontier {
            for dir in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let moved = broadcast(&region.grid, robots, dir);
                if seen.insert(key(&moved)) {
                    next.push(moved);
                }
            }
        }
        frontier = next;
        steps += 1;
    }
    panic!("robots can never all be sheltered at once");
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    println!("Part 1: {}", product(&parse(&input)));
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
    fn example_product() {
        assert_eq!(product(&parse(EXAMPLE)), 48384);
    }

    #[test]
    fn broadcast_right() {
        let region = &parse(EXAMPLE)[0];
        let moved = broadcast(&region.grid, &region.robots, (0, 1));
        assert_eq!(moved, vec![(1, 1), (1, 8), (1, 14)]); // first robot is blocked by a crystal
    }

    #[test]
    fn broadcast_costs() {
        let costs: Vec<u32> = parse(EXAMPLE).iter().map(broadcast_cost).collect();
        assert_eq!(costs, vec![21, 16, 34]);
    }
}
