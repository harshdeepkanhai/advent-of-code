//! Day 9: Peaceful Parlor.
//!
//! Damaged traces are deduced by constraint propagation: two neighboring
//! tiles must agree on whether the wire between them exists.

/// Connection directions as bits.
const N: u8 = 1;
const E: u8 = 2;
const S: u8 = 4;
const W: u8 = 8;

/// Every trace shape: symbol, directions it connects, base print time.
const SHAPES: [(char, u8, u64); 6] = [
    ('|', N | S, 2),
    ('-', E | W, 3),
    ('F', S | E, 5),
    ('7', S | W, 7),
    ('L', N | E, 11),
    ('J', N | W, 13),
];

/// A tile: `None` is an obstruction; `Some(shapes)` lists the shapes still possible.
type Board = Vec<Vec<Option<Vec<u8>>>>;

/// Parses the sketch. `.` starts with all six shapes possible.
fn parse(input: &str) -> Board {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            line.chars()
                .map(|ch| match ch {
                    '#' => None,
                    '.' => Some(SHAPES.iter().map(|s| s.1).collect()),
                    _ => Some(vec![
                        SHAPES.iter().find(|s| s.0 == ch).expect("unknown tile").1,
                    ]),
                })
                .collect()
        })
        .collect()
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    const TINY: &str = "F-7\n|#|\nL-J\n";

    #[test]
    fn parse_tiles() {
        let b = parse(TINY);
        assert_eq!(b[0][0], Some(vec![S | E])); // F
        assert_eq!(b[1][1], None); // #
        assert_eq!(parse(".")[0][0].as_ref().unwrap().len(), 6);
    }
}
