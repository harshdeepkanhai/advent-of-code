const COLORS: &str = "roygbv";

fn color_index(c: char) -> usize {
    COLORS.find(c).expect("unknown color")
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
}
