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

fn main() {}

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
}
