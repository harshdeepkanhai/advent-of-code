fn fits(barcode: &[u8], p: usize) -> bool {
    let mut slot = vec![b'?'; p]; // one slot per instruction
    for (i, &ch) in barcode.iter().enumerate() {
        if ch == b'?' {
            continue;
        }
        let s = &mut slot[i % p];
        if *s == b'?' {
            *s = ch;
        } else if *s != ch {
            return false;
        }
    }
    true
}

fn min_period(barcode: &[u8]) -> usize {
    (1..=barcode.len()).find(|&p| fits(barcode, p)).unwrap()
}

fn sum_min_periods(input: &str) -> usize {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| min_period(line.as_bytes()))
        .sum()
}

fn joined_min_periods(input: &str) -> usize {
    let joined: String = input.lines().map(str::trim).collect();
    min_period(joined.as_bytes())
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    println!("Part 1: {}", sum_min_periods(&input));
    println!("Part 2: {}", joined_min_periods(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_cases() {
        assert!(fits(b"rgbrgbrgbr", 3));
        assert!(!fits(b"rgbrgbrgbr", 2));
        assert!(!fits(b"o?v", 1)); // the transitivity trap
        assert!(fits(b"??bg?v??", 4));
        assert!(!fits(b"??bg?v??", 3)); // b vs v
        assert!(fits(b"???", 1));
    }

    #[test]
    fn min_period_examples() {
        let cases = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];
        for (code, want) in cases {
            assert_eq!(min_period(code.as_bytes()), want, "failed on {code}");
        }
    }

    #[test]
    fn sum_min_periods_example() {
        let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";
        assert_eq!(sum_min_periods(input), 16);
    }

    #[test]
    fn joined_min_periods_example() {
        let input = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n";
        assert_eq!(joined_min_periods(input), 16);
    }
}
