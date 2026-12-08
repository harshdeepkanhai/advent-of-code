//! Day 8: Word Pass.
//!
//! A seed grows by repeatedly appending a reversed slice of itself;
//! the password is a window deep inside the grown string.

/// The puzzle input.
#[derive(Debug, PartialEq)]
struct Params {
    seed: String,
    /// 1-based position of the first password letter.
    start: usize,
    /// Number of password letters.
    len: usize,
}

/// Parses `Seed: …`, `Password start: …`, `Password length: …` lines.
fn parse(input: &str) -> Params {
    let mut params = Params {
        seed: String::new(),
        start: 0,
        len: 0,
    };
    for line in input.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "Seed" => params.seed = value.to_string(),
            "Password start" => params.start = value.parse().unwrap(),
            "Password length" => params.len = value.parse().unwrap(),
            _ => {}
        }
    }
    params
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde\nPassword start: 60\nPassword length: 8\n";

    #[test]
    fn parse_example() {
        assert_eq!(
            parse(EXAMPLE),
            Params {
                seed: "abcde".into(),
                start: 60,
                len: 8
            }
        );
    }
}
