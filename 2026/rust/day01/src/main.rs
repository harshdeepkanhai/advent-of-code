use std::collections::HashMap;

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let mut counts: HashMap<u64, u32> = HashMap::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let id: u64 = line.parse().unwrap();
        *counts.entry(id).or_insert(0) += 1;
    }
    let mut v: Vec<(u64, u32)> = counts.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let part1: u64 = v.iter().take(3).map(|x| x.0).product();
    let part2: u64 = v.iter().rev().take(3).map(|x| x.0).product();
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
