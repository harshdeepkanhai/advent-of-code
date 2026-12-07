use std::collections::HashMap;

type Point = (i64, i64);

#[derive(Debug, Clone, PartialEq)]
enum Rule {
    At(Point),
    Offset(Point, String),
    Between(String, String),
}

fn parse_pair(s: &str) -> Point {
    let (x, y) = s.split_once(',').unwrap();
    (x.trim().parse().unwrap(), y.trim().parse().unwrap())
}

fn parse(input: &str) -> HashMap<String, Rule> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let (name, rest) = line.split_once(" is ").unwrap();
            let rule = if let Some(p) = rest.strip_prefix("at ") {
                Rule::At(parse_pair(p))
            } else if let Some(pair) = rest.strip_prefix("between ") {
                let (a, b) = pair.split_once(" and ").unwrap();
                Rule::Between(a.to_string(), b.to_string())
            } else {
                let (delta, from) = rest.split_once(" from ").unwrap();
                Rule::Offset(parse_pair(delta), from.to_string())
            };
            (name.to_string(), rule)
        })
        .collect()
}

fn locate(name: &str, rules: &HashMap<String, Rule>, known: &mut HashMap<String, Point>) -> Point {
    if let Some(&p) = known.get(name) {
        return p;
    }
    let p = match &rules[name] {
        Rule::At(p) => *p,
        Rule::Offset((dx, dy), from) => {
            let (x, y) = locate(from, rules, known);
            (x + dx, y + dy)
        }
        Rule::Between(a, b) => {
            let (ax, ay) = locate(a, rules, known);
            let (bx, by) = locate(b, rules, known);
            assert!(
                (ax + bx) % 2 == 0 && (ay + by) % 2 == 0,
                "{name} is not on a whole coordinate"
            );
            ((ax + bx) / 2, (ay + by) / 2)
        }
    };
    known.insert(name.to_string(), p);
    p
}

fn try_locate(
    name: &str,
    rules: &HashMap<String, Rule>,
    known: &mut HashMap<String, Option<Point>>,
) -> Option<Point> {
    if let Some(&p) = known.get(name) {
        return p;
    }
    known.insert(name.to_string(), None); // mark "in progress": a loop back here gets None
    let p = match rules.get(name) {
        None => None, // undefined name
        Some(Rule::At(p)) => Some(*p),
        Some(Rule::Offset((dx, dy), from)) => {
            try_locate(from, rules, known).map(|(x, y)| (x + dx, y + dy))
        }
        Some(Rule::Between(a, b)) => {
            match (try_locate(a, rules, known), try_locate(b, rules, known)) {
                (Some((ax, ay)), Some((bx, by))) => Some(((ax + bx) / 2, (ay + by) / 2)),
                _ => None,
            }
        }
    };
    known.insert(name.to_string(), p);
    p
}

fn all_points(rules: &HashMap<String, Rule>) -> HashMap<String, Point> {
    let mut known = HashMap::new();
    rules
        .keys()
        .filter_map(|name| try_locate(name, rules, &mut known).map(|p| (name.clone(), p)))
        .collect()
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let rules = parse(&input);
    let mut known = HashMap::new();
    let (x, y) = locate("SHOVEL", &rules, &mut known);
    println!("Part 1: {x},{y}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn parse_example() {
        let rules = parse(EXAMPLE);
        assert_eq!(rules.len(), 8);
        assert_eq!(rules["A"], Rule::At((10606, 13707)));
        assert_eq!(rules["B"], Rule::Offset((17, -161), "A".into()));
        assert_eq!(rules["SHOVEL"], Rule::Between("F".into(), "C".into()));
    }

    #[test]
    fn chain_example() {
        let rules = parse(EXAMPLE);
        let mut known = HashMap::new();
        assert_eq!(locate("B", &rules, &mut known), (10623, 13546));
        assert_eq!(locate("D", &rules, &mut known), (10501, 13717));
        assert_eq!(locate("C", &rules, &mut known), (10410, 13777));
    }

    #[test]
    fn shovel_example() {
        let rules = parse(EXAMPLE);
        let mut known = HashMap::new();
        assert_eq!(locate("SHOVEL", &rules, &mut known), (10185, 13797));
        assert!(!known.contains_key("G")); // never touched the trap 🫥
    }

    #[test]
    fn all_points_skips_broken() {
        let pts = all_points(&parse(EXAMPLE));
        assert_eq!(pts["SHOVEL"], (10185, 13797));
        assert!(!pts.contains_key("G")); // H doesn't exist
    }
}
