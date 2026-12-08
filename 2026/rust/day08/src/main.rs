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

/// Length of the string after `k` steps.
fn len_after(seed_len: u64, k: u64) -> u64 {
    seed_len + k * (k + 1) / 2
}

/// The step that wrote 0-based index `i` (requires `i >= seed_len`):
/// the smallest `k` with `len_after(seed_len, k) > i`.
fn step_writing(seed_len: u64, i: u64) -> u64 {
    let mut hi = 1;
    while len_after(seed_len, hi) <= i {
        hi *= 2;
    }
    let mut lo = 1;
    while lo < hi {
        let mid = (lo + hi) / 2;
        if len_after(seed_len, mid) > i {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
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

    #[test]
    fn which_step_wrote() {
        assert_eq!(step_writing(5, 5), 1); // the 'a' added by step 1
        assert_eq!(step_writing(5, 6), 2);
        assert_eq!(step_writing(5, 7), 2);
        assert_eq!(step_writing(5, 8), 3);
        assert_eq!(step_writing(5, 70), 11); // last letter of the example
    }
}
