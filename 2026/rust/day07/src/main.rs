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

fn parse_line(line: &str) -> (String, Rule) {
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
}

/// Every clue, in order. A name may appear on several lines.
fn parse(input: &str) -> Vec<(String, Rule)> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(parse_line)
        .collect()
}

/// Record a new fact, or check it agrees with what we already know.
fn learn(known: &mut HashMap<String, Point>, name: &str, p: Point, conflicts: &mut usize) -> bool {
    match known.get(name) {
        Some(&old) => {
            if old != p {
                *conflicts += 1;
            }
            false
        }
        None => {
            known.insert(name.to_string(), p);
            true
        }
    }
}

fn midpoint(p: Point, q: Point) -> Option<Point> {
    let (sx, sy) = (p.0 + q.0, p.1 + q.1);
    (sx % 2 == 0 && sy % 2 == 0).then_some((sx / 2, sy / 2))
}

/// Sweep all clues, learning in both directions, until nothing new appears.
fn solve(lines: &[(String, Rule)]) -> (HashMap<String, Point>, usize) {
    let mut known: HashMap<String, Point> = HashMap::new();
    loop {
        let mut changed = false;
        let mut conflicts = 0;
        for (name, rule) in lines {
            let me = known.get(name).copied();
            match rule {
                Rule::At(p) => changed |= learn(&mut known, name, *p, &mut conflicts),
                Rule::Offset((dx, dy), from) => match (me, known.get(from).copied()) {
                    (_, Some((x, y))) => {
                        changed |= learn(&mut known, name, (x + dx, y + dy), &mut conflicts)
                    }
                    (Some((x, y)), None) => {
                        changed |= learn(&mut known, from, (x - dx, y - dy), &mut conflicts)
                    }
                    _ => {}
                },
                Rule::Between(a, b) => match (me, known.get(a).copied(), known.get(b).copied()) {
                    (_, Some(p), Some(q)) => match midpoint(p, q) {
                        Some(mid) => changed |= learn(&mut known, name, mid, &mut conflicts),
                        None => conflicts += 1,
                    },
                    (Some(z), Some(p), None) => {
                        let other = (2 * z.0 - p.0, 2 * z.1 - p.1);
                        changed |= learn(&mut known, b, other, &mut conflicts)
                    }
                    (Some(z), None, Some(q)) => {
                        let other = (2 * z.0 - q.0, 2 * z.1 - q.1);
                        changed |= learn(&mut known, a, other, &mut conflicts)
                    }
                    _ => {}
                },
            }
        }
        if !changed {
            return (known, conflicts);
        }
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

fn normalize(row: &mut [i128]) {
    let g = row.iter().fold(0, |g, &v| gcd(g, v));
    if g > 1 {
        row.iter_mut().for_each(|v| *v /= g);
    }
}

/// Solve the clues as a linear system on one axis (0 = x, 1 = y).
/// Returns the target's value if the system pins it down exactly.
fn solve_axis(
    lines: &[(String, Rule)],
    known: &HashMap<String, Point>,
    target: &str,
    axis: usize,
) -> Option<i64> {
    let coord = |p: &Point| if axis == 0 { p.0 } else { p.1 } as i128;

    // 1. Number the unknown names.
    let mut index: HashMap<&str, usize> = HashMap::new();
    for (name, rule) in lines {
        let refs: Vec<&str> = match rule {
            Rule::At(_) => vec![name.as_str()],
            Rule::Offset(_, f) => vec![name.as_str(), f.as_str()],
            Rule::Between(a, b) => vec![name.as_str(), a.as_str(), b.as_str()],
        };
        for n in refs {
            if !known.contains_key(n) && !index.contains_key(n) {
                let next = index.len();
                index.insert(n, next);
            }
        }
    }
    let &t = index.get(target)?;

    // 2. Each clue becomes: sum(coef * unknown) = rhs. Known names move to the rhs.
    let mut eqs: Vec<(Vec<(usize, i128)>, i128)> = Vec::new();
    for (name, rule) in lines {
        let mut terms: Vec<(&str, i128)> = vec![];
        let mut rhs: i128 = 0;
        match rule {
            Rule::At(p) => {
                terms.push((name, 1));
                rhs = coord(p);
            }
            Rule::Offset(d, f) => {
                terms.push((name, 1));
                terms.push((f, -1));
                rhs = coord(d);
            }
            Rule::Between(a, b) => {
                terms.push((name, 2));
                terms.push((a, -1));
                terms.push((b, -1));
            }
        }
        let mut sparse = vec![];
        for (n, c) in terms {
            match known.get(n) {
                Some(p) => rhs -= c * coord(p),
                None => sparse.push((index[n], c)),
            }
        }
        if !sparse.is_empty() {
            eqs.push((sparse, rhs));
        }
    }

    // 3. Keep only the equations connected to the target (union-find).
    let mut parent: Vec<usize> = (0..index.len()).collect();
    fn find(p: &mut Vec<usize>, x: usize) -> usize {
        if p[x] != x {
            let r = find(p, p[x]);
            p[x] = r;
        }
        p[x]
    }
    for (sparse, _) in &eqs {
        for w in sparse.windows(2) {
            let (a, b) = (find(&mut parent, w[0].0), find(&mut parent, w[1].0));
            parent[a] = b;
        }
    }
    let root = find(&mut parent, t);
    let mut cols: Vec<usize> = (0..index.len())
        .filter(|&v| find(&mut parent, v) == root)
        .collect();
    cols.sort();
    let col_of: HashMap<usize, usize> = cols.iter().enumerate().map(|(i, &v)| (v, i)).collect();
    let n = cols.len();

    let mut rows: Vec<Vec<i128>> = eqs
        .iter()
        .filter(|(s, _)| col_of.contains_key(&s[0].0))
        .map(|(s, rhs)| {
            let mut row = vec![0i128; n + 1];
            for &(v, c) in s {
                row[col_of[&v]] += c;
            }
            row[n] = *rhs;
            row
        })
        .collect();

    // 4. Gauss-Jordan elimination with exact integers.
    let mut pivot_row = 0;
    let mut pivot_of = vec![None; n];
    for col in 0..n {
        let Some(r) = (pivot_row..rows.len()).find(|&r| rows[r][col] != 0) else {
            continue;
        };
        rows.swap(pivot_row, r);
        let pr = rows[pivot_row].clone();
        for (i, row) in rows.iter_mut().enumerate() {
            if i != pivot_row && row[col] != 0 {
                let c = row[col];
                for k in 0..=n {
                    row[k] = row[k] * pr[col] - pr[k] * c;
                }
                normalize(row);
            }
        }
        pivot_of[col] = Some(pivot_row);
        pivot_row += 1;
    }

    // 5. The target is pinned down only if its row has no free variables left.
    let tc = col_of[&t];
    let row = &rows[pivot_of[tc]?];
    if (0..n).any(|k| k != tc && row[k] != 0) {
        return None;
    }
    (row[n] % row[tc] == 0).then(|| (row[n] / row[tc]) as i64)
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let lines = parse(&input);
    let (known, conflicts) = solve(&lines);
    if conflicts > 0 {
        eprintln!("warning: {conflicts} conflicting clues");
    }

    let show = |name: &str| match known.get(name) {
        Some((x, y)) => format!("{x},{y}"),
        None => "unknown".to_string(),
    };
    println!("Part 1: {}", show("SHOVEL"));

    let x = solve_axis(&lines, &known, "X", 0);
    let y = solve_axis(&lines, &known, "X", 1);
    match (x, y) {
        (Some(x), Some(y)) => println!("Part 2: {x},{y}"),
        _ => println!("Part 2: X is not pinned down ({x:?}, {y:?})"),
    }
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
    fn parse_keeps_every_line() {
        let lines = parse(EXAMPLE);
        assert_eq!(lines.len(), 8);
        assert_eq!(lines[0], ("A".into(), Rule::At((10606, 13707))));
        assert_eq!(lines[1], ("B".into(), Rule::Offset((17, -161), "A".into())));
        assert_eq!(
            lines[5],
            ("SHOVEL".into(), Rule::Between("F".into(), "C".into()))
        );

        let dupes = parse("A is at 1,1\nA is +0,+0 from B\n");
        assert_eq!(dupes.len(), 2); // nothing overwritten
    }

    #[test]
    fn example_chain() {
        let (known, conflicts) = solve(&parse(EXAMPLE));
        assert_eq!(known["B"], (10623, 13546));
        assert_eq!(known["D"], (10501, 13717));
        assert_eq!(known["C"], (10410, 13777));
        assert_eq!(known["SHOVEL"], (10185, 13797));
        assert!(!known.contains_key("G")); // H is never defined
        assert_eq!(conflicts, 0);
    }

    #[test]
    fn solves_backwards() {
        let input =
            "M is at 10,10\nM is +3,+4 from Q\nZ is at 5,5\nA is at 0,0\nZ is between A and B\n";
        let (known, conflicts) = solve(&parse(input));
        assert_eq!(known["Q"], (7, 6)); // offset solved backwards
        assert_eq!(known["B"], (10, 10)); // between solved for an endpoint
        assert_eq!(conflicts, 0);
    }

    #[test]
    fn solves_joint_system() {
        let input = "P is at 10,10\nQ is at 20,20\nR is at 15,15\n\
                 P is between A and B\nQ is between A and C\nR is between B and C\n";
        let lines = parse(input);
        let (known, _) = solve(&lines);
        assert!(!known.contains_key("A")); // propagation alone is stuck
        assert_eq!(solve_axis(&lines, &known, "A", 0), Some(15));
        assert_eq!(solve_axis(&lines, &known, "B", 1), Some(5));
        assert_eq!(solve_axis(&lines, &known, "C", 0), Some(25));
    }
}
