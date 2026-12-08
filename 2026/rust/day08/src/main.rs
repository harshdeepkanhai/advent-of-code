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

/// Performs step `n` (1-based): copies the `n` letters starting at the
/// `n`th letter, reversed, onto the end.
///
/// Panics if the string is shorter than `2n − 1` letters.
fn step(s: &mut Vec<u8>, n: usize) {
    let old_len = s.len();
    s.extend_from_within(n - 1..2 * n - 1);
    s[old_len..].reverse();
}

/// Grows the seed just until it contains the password, then reads it.
fn password(p: &Params) -> String {
    let end = p.start - 1 + p.len;
    let mut s = p.seed.as_bytes().to_vec();
    let mut n = 1;
    while s.len() < end {
        step(&mut s, n);
        n += 1;
    }
    String::from_utf8(s[p.start - 1..end].to_vec()).unwrap()
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let params = parse(&input);
    println!("Part 1: {}", password(&params));
}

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

    #[test]
    fn steps_match_example() {
        let mut s = b"abcde".to_vec();
        for n in 1..=3 {
            step(&mut s, n);
        }
        assert_eq!(s, b"abcdeacbedc");

        for n in 4..=11 {
            step(&mut s, n);
        }
        assert_eq!(
            s,
            b"abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc".to_vec()
        );
    }

    #[test]
    fn example_password() {
        assert_eq!(password(&parse(EXAMPLE)), "dceacbed");
    }
}
