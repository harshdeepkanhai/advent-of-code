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
}
