//! Day 7: Lava Flows.
//!
//! Each clue relates named 2D locations. A name may have several clues, and
//! clues can be read in either direction, so the whole input is treated as a
//! system of linear equations on each axis.

use std::collections::HashMap;

type Point = (i64, i64);

/// One linear equation on one axis: `Σ coef · unknown = rhs`.
/// Unknowns are column numbers.
type Equation = (Vec<(usize, i128)>, i128);

/// One clue about a location.
#[derive(Debug, Clone, PartialEq)]
enum Rule {
    /// `N is at x,y`
    At(Point),
    /// `N is dx,dy from F`
    Offset(Point, String),
    /// `N is between A and B`
    Between(String, String),
}

/// Parses `"x,y"`; a leading `+` or `-` is allowed on each number.
fn parse_pair(s: &str) -> Point {
    let (x, y) = s.split_once(',').unwrap();
    (x.trim().parse().unwrap(), y.trim().parse().unwrap())
}

/// Parses one clue, e.g. `B is +17,-161 from A`.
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

/// Parses every clue in order. Repeated names are kept, never overwritten.
fn parse(input: &str) -> Vec<(String, Rule)> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(parse_line)
        .collect()
}

/// Records `p` as the position of `name`.
///
/// Returns `true` if this is new information. If `name` was already known
/// with a different position, `conflicts` is incremented instead.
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

/// The point halfway between `p` and `q`, or `None` if it isn't on whole coordinates.
fn midpoint(p: Point, q: Point) -> Option<Point> {
    let (sx, sy) = (p.0 + q.0, p.1 + q.1);
    (sx % 2 == 0 && sy % 2 == 0).then_some((sx / 2, sy / 2))
}

/// Learns positions by sweeping all clues until a full sweep learns nothing.
///
/// Clues are used in both directions: an offset can recover its source, and a
/// midpoint can recover a missing endpoint. Only clues with a single unknown
/// fire; see [`solve_axis`] for clues that only work together.
///
/// Returns the known positions and the number of conflicting clues.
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

/// One coordinate of a point: `axis` 0 is x, 1 is y.
fn coord(p: Point, axis: usize) -> i128 {
    (if axis == 0 { p.0 } else { p.1 }) as i128
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

/// Divides a row by the gcd of its entries, keeping numbers small during elimination.
fn normalize(row: &mut [i128]) {
    let g = row.iter().fold(0, |g, &v| gcd(g, v));
    if g > 1 {
        row.iter_mut().for_each(|v| *v /= g);
    }
}

/// Gives every name that isn't in `known` its own column number.
fn unknown_columns<'a>(
    lines: &'a [(String, Rule)],
    known: &HashMap<String, Point>,
) -> HashMap<&'a str, usize> {
    let mut index = HashMap::new();
    for (name, rule) in lines {
        let names: Vec<&str> = match rule {
            Rule::At(_) => vec![name],
            Rule::Offset(_, from) => vec![name, from],
            Rule::Between(a, b) => vec![name, a, b],
        };
        for n in names {
            if !known.contains_key(n) && !index.contains_key(n) {
                let next = index.len();
                index.insert(n, next);
            }
        }
    }
    index
}

/// Turns each clue into an [`Equation`] on one axis.
///
/// | Clue | Equation |
/// |---|---|
/// | `N is at p` | `N = p` |
/// | `N is d from F` | `N − F = d` |
/// | `N is between A and B` | `2N − A − B = 0` |
///
/// Known names are moved to the right-hand side. Clues with no unknowns are dropped.
fn equations(
    lines: &[(String, Rule)],
    known: &HashMap<String, Point>,
    index: &HashMap<&str, usize>,
    axis: usize,
) -> Vec<Equation> {
    lines
        .iter()
        .filter_map(|(name, rule)| {
            let (terms, mut rhs): (Vec<(&str, i128)>, i128) = match rule {
                Rule::At(p) => (vec![(name, 1)], coord(*p, axis)),
                Rule::Offset(d, from) => (vec![(name, 1), (from, -1)], coord(*d, axis)),
                Rule::Between(a, b) => (vec![(name, 2), (a, -1), (b, -1)], 0),
            };
            let mut unknown = vec![];
            for (n, c) in terms {
                match known.get(n) {
                    Some(&p) => rhs -= c * coord(p, axis),
                    None => unknown.push((index[n], c)),
                }
            }
            (!unknown.is_empty()).then_some((unknown, rhs))
        })
        .collect()
}

/// Union-find lookup with path compression.
fn root(parent: &mut [usize], x: usize) -> usize {
    if parent[x] != x {
        let r = root(parent, parent[x]);
        parent[x] = r;
    }
    parent[x]
}

/// Keeps only the equations connected to `target`, as dense rows.
///
/// Columns are renumbered `0..n` for the connected unknowns; column `n` holds
/// the right-hand side. Returns the rows and `target`'s new column.
fn component_rows(eqs: &[Equation], unknowns: usize, target: usize) -> (Vec<Vec<i128>>, usize) {
    let mut parent: Vec<usize> = (0..unknowns).collect();
    for (terms, _) in eqs {
        for pair in terms.windows(2) {
            let (a, b) = (root(&mut parent, pair[0].0), root(&mut parent, pair[1].0));
            parent[a] = b;
        }
    }
    let group = root(&mut parent, target);
    let cols: Vec<usize> = (0..unknowns)
        .filter(|&v| root(&mut parent, v) == group)
        .collect();
    let col_of: HashMap<usize, usize> = cols.iter().enumerate().map(|(i, &v)| (v, i)).collect();
    let n = cols.len();

    let rows = eqs
        .iter()
        .filter(|(terms, _)| col_of.contains_key(&terms[0].0))
        .map(|(terms, rhs)| {
            let mut row = vec![0; n + 1];
            for &(v, c) in terms {
                row[col_of[&v]] += c;
            }
            row[n] = *rhs;
            row
        })
        .collect();
    (rows, col_of[&target])
}

/// Gauss-Jordan elimination with exact integer arithmetic (no fractions, no floats).
///
/// Returns, for each column, the row that holds its pivot (or `None` for a free column).
fn eliminate(rows: &mut [Vec<i128>]) -> Vec<Option<usize>> {
    let n = rows.first().map_or(0, |r| r.len() - 1);
    let mut pivot_of = vec![None; n];
    let mut next = 0;
    for col in 0..n {
        let Some(r) = (next..rows.len()).find(|&r| rows[r][col] != 0) else {
            continue;
        };
        rows.swap(next, r);
        let pivot = rows[next].clone();
        for (i, row) in rows.iter_mut().enumerate() {
            if i != next && row[col] != 0 {
                let c = row[col];
                for (v, p) in row.iter_mut().zip(&pivot) {
                    *v = *v * pivot[col] - p * c;
                }
                normalize(row);
            }
        }
        pivot_of[col] = Some(next);
        next += 1;
    }
    pivot_of
}

/// Solves for `target` on one axis by treating all clues as a linear system.
///
/// This catches clues that only determine positions *together*, which
/// [`solve`] can't. Returns `None` if `target` is already known, never
/// mentioned, or not uniquely determined.
fn solve_axis(
    lines: &[(String, Rule)],
    known: &HashMap<String, Point>,
    target: &str,
    axis: usize,
) -> Option<i64> {
    let index = unknown_columns(lines, known);
    let &t = index.get(target)?;
    let eqs = equations(lines, known, &index, axis);
    let (mut rows, tc) = component_rows(&eqs, index.len(), t);
    let pivots = eliminate(&mut rows);

    let row = &rows[pivots.get(tc).copied().flatten()?];
    let rhs = row.len() - 1;
    // Any other non-zero entry is a free variable, so the target isn't pinned down.
    if (0..rhs).any(|k| k != tc && row[k] != 0) {
        return None;
    }
    (row[rhs] % row[tc] == 0).then(|| (row[rhs] / row[tc]) as i64)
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
        assert_eq!(dupes.len(), 2);
    }

    #[test]
    fn example_chain() {
        let (known, conflicts) = solve(&parse(EXAMPLE));
        assert_eq!(known["B"], (10623, 13546));
        assert_eq!(known["D"], (10501, 13717));
        assert_eq!(known["C"], (10410, 13777));
        assert_eq!(known["SHOVEL"], (10185, 13797));
        assert!(!known.contains_key("G"));
        assert_eq!(conflicts, 0);
    }

    #[test]
    fn solves_backwards() {
        let input =
            "M is at 10,10\nM is +3,+4 from Q\nZ is at 5,5\nA is at 0,0\nZ is between A and B\n";
        let (known, conflicts) = solve(&parse(input));
        assert_eq!(known["Q"], (7, 6));
        assert_eq!(known["B"], (10, 10));
        assert_eq!(conflicts, 0);
    }

    #[test]
    fn solves_joint_system() {
        let input = "P is at 10,10\nQ is at 20,20\nR is at 15,15\n\
                     P is between A and B\nQ is between A and C\nR is between B and C\n";
        let lines = parse(input);
        let (known, _) = solve(&lines);
        assert!(!known.contains_key("A"));
        assert_eq!(solve_axis(&lines, &known, "A", 0), Some(15));
        assert_eq!(solve_axis(&lines, &known, "B", 1), Some(5));
        assert_eq!(solve_axis(&lines, &known, "C", 0), Some(25));
    }
}
