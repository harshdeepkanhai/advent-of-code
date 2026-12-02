const COLORS: &str = "roygbv";
const N: usize = COLORS.len();

fn best_next(pos: usize, counts: &[usize; N]) -> Option<usize> {
    (1..=N)
        .rev()
        .map(|j| (pos + j) % N)
        .find(|&c| counts[c] > 0)
}

fn color_index(c: char) -> usize {
    COLORS.find(c).expect("unknown color")
}

fn distance(cur: usize, target: usize) -> usize {
    (target + 5 - cur) % 6 + 1
}

fn travel(program: &str) -> u64 {
    let mut pos = 0;
    let mut total = 0u64;
    for ch in program.trim().chars() {
        let target = color_index(ch);
        total += distance(pos, target) as u64;
        pos = target;
    }
    total
}

fn count_colors(program: &str) -> [usize; N] {
    let mut counts = [0; N];
    for ch in program.trim().chars() {
        counts[color_index(ch)] += 1;
    }
    counts
}

fn travel_greedy(program: &str) -> u64 {
    let mut counts = count_colors(program);
    let mut pos = 0;
    let mut total = 0u64;
    while let Some(target) = best_next(pos, &counts) {
        total += distance(pos, target) as u64;
        counts[target] -= 1;
        pos = target;
    }
    total
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    println!("Part 1: {}", travel(&input));
    println!("Part 1: {}", travel_greedy(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_map_to_indices() {
        assert_eq!(color_index('r'), 0);
        assert_eq!(color_index('v'), 5);
    }

    #[test]
    fn distance_table() {
        assert_eq!(distance(0, 1), 1);
        assert_eq!(distance(4, 1), 3);
        assert_eq!(distance(5, 0), 1);
        assert_eq!(distance(3, 3), 6);
    }

    #[test]
    fn examples() {
        for (prog, want) in [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ] {
            assert_eq!(travel(prog), want, "failed on {prog}");
        }
    }

    #[test]
    fn counts_rybryb() {
        assert_eq!(count_colors("rybryb"), [2, 0, 2, 0, 2, 0]);
    }

    #[test]
    fn compass() {
        assert_eq!(best_next(0, &[2, 0, 2, 0, 2, 0]), Some(0));
        assert_eq!(best_next(0, &[0, 0, 2, 0, 2, 0]), Some(4));
        assert_eq!(best_next(4, &[0, 0, 2, 0, 0, 0]), Some(2));
        assert_eq!(best_next(0, &[0; N]), None);
    }

    #[test]
    fn greedy_examples() {
        for (prog, want) in [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            assert_eq!(travel_greedy(prog), want, "failed on {prog}");
        }
    }
}
