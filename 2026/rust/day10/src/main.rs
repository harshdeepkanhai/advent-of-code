//! Day 10: Icy Expanse.
//!
//! Each region is a maze. Robots are identical, so the answer per region is
//! the cheapest way to give every robot its own shelter, using maze distances.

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
                    row.iter().enumerate().filter(move |&(_, &b)| b == ch).map(move |(c, _)| (r, c))
                })
                .collect()
        };
        let (robots, shelters) = (find(b'@'), find(b'S'));
        Region { grid, robots, shelters }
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

fn main() {}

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
        let counts: Vec<_> = regions.iter().map(|r| (r.robots.len(), r.shelters.len())).collect();
        assert_eq!(counts, vec![(3, 3), (4, 4), (3, 3)]);
    }
}