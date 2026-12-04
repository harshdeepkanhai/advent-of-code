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

fn main() {
    println!("Hello, world!");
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
}
