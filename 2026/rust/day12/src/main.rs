//! Day 12: Unfathomable Workshop.
//!
//! A self-similar map: room templates expand recursively, then every room
//! becomes a small mundane tile with one door per side. The full map is far
//! too big to build, so tiles are reduced to their doors and located by digits.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

/// One room type: its recursive template and its mundane tile.
struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<u8>>,
}

/// Splits text into blocks of consecutive non-empty lines.
fn paragraphs(input: &str) -> Vec<Vec<&str>> {
    let mut out = vec![];
    let mut current = vec![];
    for line in input.lines().map(str::trim_end).chain(std::iter::once("")) {
        if line.is_empty() {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
        } else {
            current.push(line);
        }
    }
    out
}

/// Parses every `Room "X":` section into its recursive and mundane diagrams.
fn parse(input: &str) -> HashMap<char, Room> {
    let paras = paragraphs(input);
    let mut rooms = HashMap::new();
    let mut i = 0;
    while i < paras.len() {
        let name = paras[i][0]
            .strip_prefix("Room \"")
            .and_then(|s| s.chars().next())
            .expect("expected a room header");
        let (recursive, mundane, used) = if paras[i].len() > 1 {
            (&paras[i][1..], paras[i + 1].as_slice(), 2)
        } else {
            (paras[i + 1].as_slice(), paras[i + 2].as_slice(), 3)
        };
        rooms.insert(
            name,
            Room {
                recursive: recursive.iter().map(|l| l.chars().collect()).collect(),
                mundane: mundane.iter().map(|l| l.as_bytes().to_vec()).collect(),
            },
        );
        i += used;
    }
    rooms
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

    #[test]
    fn parse_rooms() {
        let rooms = parse(EXAMPLE);
        assert_eq!(rooms.len(), 4);
        assert_eq!(
            rooms[&'T'].recursive[2],
            "TTt2T".chars().collect::<Vec<_>>()
        );
        assert_eq!(rooms[&'2'].mundane[1], b"#..##".to_vec());
    }
}
