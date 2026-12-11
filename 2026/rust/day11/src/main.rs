//! Day 11: Sprawling Warehouse.
//!
//! A one-register machine. Each instruction either shifts the accumulator
//! (`acc + X`) or mirrors it (`X - acc`), optionally guarded by a comparison.

/// What an instruction does to the accumulator.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    /// `acc = acc + x`
    Add(i64),
    /// `acc = x - acc`
    Reflect(i64),
}

/// When an instruction is allowed to run.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Guard {
    Always,
    /// `if acc < y`
    Less(i64),
    /// `if acc > y`
    Greater(i64),
}

/// One line of the program.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Instr {
    op: Op,
    guard: Guard,
}

/// Parses `acc = acc + X` or `acc = X - acc`, with an optional `if acc < Y` / `if acc > Y`.
fn parse_line(line: &str) -> Instr {
    let (body, guard) = match line.split_once(" if acc ") {
        Some((body, cond)) => {
            let (sym, y) = cond.split_once(' ').expect("malformed condition");
            let y = y.parse().unwrap();
            let guard = match sym {
                "<" => Guard::Less(y),
                ">" => Guard::Greater(y),
                _ => panic!("unknown comparison {sym}"),
            };
            (body, guard)
        }
        None => (line, Guard::Always),
    };
    let expr = body
        .strip_prefix("acc = ")
        .expect("instruction must assign acc");
    let op = if let Some(x) = expr.strip_prefix("acc + ") {
        Op::Add(x.parse().unwrap())
    } else {
        let x = expr.strip_suffix(" - acc").expect("unknown instruction");
        Op::Reflect(x.parse().unwrap())
    };
    Instr { op, guard }
}

/// Parses every non-empty line.
fn parse(input: &str) -> Vec<Instr> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(parse_line)
        .collect()
}

impl Op {
    /// The accumulator after this operation.
    fn apply(self, acc: i64) -> i64 {
        match self {
            Op::Add(x) => acc + x,
            Op::Reflect(x) => x - acc,
        }
    }
}

impl Guard {
    /// Whether the instruction runs for this accumulator value.
    fn allows(self, acc: i64) -> bool {
        match self {
            Guard::Always => true,
            Guard::Less(y) => acc < y,
            Guard::Greater(y) => acc > y,
        }
    }
}

/// Runs every instruction top to bottom, starting from `acc`.
fn run(program: &[Instr], mut acc: i64) -> i64 {
    for instr in program {
        if instr.guard.allows(acc) {
            acc = instr.op.apply(acc);
        }
    }
    acc
}

/// An inclusive range of accumulator values `(lo, hi)`.
type Span = (i64, i64);

/// Narrows a span to `lo..=hi` bounds (either may be absent); `None` if nothing is left.
fn clip((l, h): Span, lo: Option<i64>, hi: Option<i64>) -> Option<Span> {
    let l = lo.map_or(l, |v| l.max(v));
    let h = hi.map_or(h, |v| h.min(v));
    (l <= h).then_some((l, h))
}

/// Every accumulator value that this instruction turns into a value inside `span`.
///
/// Either the instruction ran (undo the operation, keep values the guard allows),
/// or it was skipped (the value was already in `span`, and the guard refused it).
fn preimage(instr: Instr, (l, h): Span) -> Vec<Span> {
    let undone = match instr.op {
        Op::Add(x) => (l - x, h - x),
        Op::Reflect(x) => (x - h, x - l),
    };
    let (ran, skipped) = match instr.guard {
        Guard::Always => (Some(undone), None),
        Guard::Less(y) => (clip(undone, None, Some(y - 1)), clip((l, h), Some(y), None)),
        Guard::Greater(y) => (clip(undone, Some(y + 1), None), clip((l, h), None, Some(y))),
    };
    ran.into_iter().chain(skipped).collect()
}

/// Sorts spans and joins any that overlap or touch.
fn merge(mut spans: Vec<Span>) -> Vec<Span> {
    spans.sort();
    let mut out: Vec<Span> = vec![];
    for (l, h) in spans {
        match out.last_mut() {
            Some(last) if l <= last.1 + 1 => last.1 = last.1.max(h),
            _ => out.push((l, h)),
        }
    }
    out
}

/// Every starting value that the program turns into `target`, as merged spans.
fn sources(program: &[Instr], target: i64) -> Vec<Span> {
    let mut spans = vec![(target, target)];
    for &instr in program.iter().rev() {
        spans = merge(spans.into_iter().flat_map(|s| preimage(instr, s)).collect());
    }
    spans
}

/// How many starting values the program turns into `target`.
fn count_sources(program: &[Instr], target: i64) -> u64 {
    sources(program, target)
        .iter()
        .map(|&(l, h)| (h - l + 1) as u64)
        .sum()
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let program = parse(&input);
    println!("Part 1: {}", run(&program, 2026));
    println!("Part 2: {}", count_sources(&program, 2026));
}

#[cfg(test)]
mod tests {

    use super::*;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn parse_forms() {
        assert_eq!(
            parse_line("acc = acc + -3"),
            Instr {
                op: Op::Add(-3),
                guard: Guard::Always
            }
        );
        assert_eq!(
            parse_line("acc = 93 - acc"),
            Instr {
                op: Op::Reflect(93),
                guard: Guard::Always
            }
        );
        assert_eq!(
            parse_line("acc = acc + 10 if acc < 100"),
            Instr {
                op: Op::Add(10),
                guard: Guard::Less(100)
            }
        );
        assert_eq!(
            parse_line("acc = 2109 - acc if acc > 1055"),
            Instr {
                op: Op::Reflect(2109),
                guard: Guard::Greater(1055)
            }
        );
    }

    #[test]
    fn small_examples() {
        let two = parse("acc = acc + -3\nacc = 93 - acc");
        assert_eq!(run(&two, 11), 85);

        let guarded = parse("acc = acc + 10 if acc < 100");
        assert_eq!(run(&guarded, 90), 100);
        assert_eq!(run(&guarded, 100), 100); // second run does nothing
    }

    #[test]
    fn example_program() {
        assert_eq!(run(&parse(EXAMPLE), 2026), 3545);
    }

    #[test]
    fn preimage_two_sources() {
        let instr = parse_line("acc = acc + 10 if acc < 100");
        assert_eq!(preimage(instr, (105, 105)), vec![(95, 95), (105, 105)]);
        assert_eq!(preimage(instr, (50, 50)), vec![(40, 40)]); // skipping can't leave 50 (50 < 100)
    }

    #[test]
    fn example_sources() {
        let program = parse(EXAMPLE);
        let expected = [
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450,
            455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495,
            496, 497, 498, 503, 504, 507,
        ];
        let found: Vec<i64> = sources(&program, 2026)
            .iter()
            .flat_map(|&(l, h)| l..=h)
            .collect();
        assert_eq!(found, expected);
        assert_eq!(count_sources(&program, 2026), 40);
    }

    #[test]
    fn backwards_agrees_with_forwards() {
        let program = parse(EXAMPLE);
        let spans = sources(&program, 2026);
        let inside = |x: i64| spans.iter().any(|&(l, h)| l <= x && x <= h);
        for x in -5000..10000 {
            assert_eq!(run(&program, x) == 2026, inside(x), "location {x}");
        }
    }
}
