use std::collections::{HashMap, HashSet, VecDeque};

type Graph = HashMap<u32, HashSet<u32>>;

fn parse(input: &str) -> Graph {
    let mut g: Graph = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (id, rest) = line.split_once('-').unwrap();
        let id: u32 = id.parse().unwrap();
        for other in rest.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let other: u32 = other.parse().unwrap();
            g.entry(id).or_default().insert(other);
            g.entry(other).or_default().insert(id);
        }
    }
    g
}

fn distances(g: &Graph, start: u32) -> HashMap<u32, usize> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        let d = dist[&node];
        for &next in &g[&node] {
            if !dist.contains_key(&next) {
                dist.insert(next, d + 1);
                queue.push_back(next);
            }
        }
    }
    dist
}

fn middle(g: &Graph) -> u32 {
    let corners: Vec<u32> = g
        .iter()
        .filter(|(_, wires)| wires.len() == 2)
        .map(|(&id, _)| id)
        .collect();
    assert_eq!(corners.len(), 4, "a square grid has 4 corners");

    let from_corners: Vec<_> = corners.iter().map(|&c| distances(g, c)).collect();
    *g.keys()
        .find(|id| from_corners.iter().all(|d| d[*id] == from_corners[0][*id]))
        .expect("no light is equally far from all corners")
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let g = parse(&input);
    println!("Part 1: {}", middle(&g));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    #[test]
    fn wire_counts() {
        let g = parse(EXAMPLE);
        assert_eq!(g.len(), 9);
        assert_eq!(g[&4].len(), 2); // corner
        assert_eq!(g[&9].len(), 3); // edge
        assert_eq!(g[&6].len(), 4); // middle
    }

    #[test]
    fn steps_from_corner() {
        let g = parse(EXAMPLE);
        let d = distances(&g, 4);
        assert_eq!(d[&4], 0);
        assert_eq!(d[&6], 2);
        assert_eq!(d[&7], 4); // opposite corner
    }

    #[test]
    fn example_middle() {
        assert_eq!(middle(&parse(EXAMPLE)), 6);
    }
}
