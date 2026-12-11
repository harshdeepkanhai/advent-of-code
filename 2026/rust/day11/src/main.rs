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

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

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
}
