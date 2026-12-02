const COLORS: &str = "roygbv";

fn color_index(c: char) -> usize {
    COLORS.find(c).expect("unknown color")
}

fn distance(cur: usize, target: usize) -> usize {
    (target + 5 - cur) % 6 + 1
}

fn main() {}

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
}
