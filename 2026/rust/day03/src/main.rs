fn parse(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| line.trim().chars().map(|ch| ch == '#').collect())
        .filter(|row: &Vec<bool>| !row.is_empty())
        .collect()
}

fn is_square(grid: &[Vec<bool>], r: usize, c: usize, s: usize) -> bool {
    grid[r][c] && grid[r][c + s] && grid[r + s][c] && grid[r + s][c + s]
}

fn count_squares(grid: &[Vec<bool>]) -> usize {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            for s in 1..=(rows - 1 - r).min(cols - 1 - c) {
                if is_square(grid, r, c, s) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn tree_at(grid: &[Vec<bool>], r: i64, c: i64) -> bool {
    if r < 0 || c < 0 {
        return false;
    }
    let (r, c) = (r as usize, c as usize);
    r < grid.len() && c < grid[r].len() && grid[r][c]
}

fn count_rotated(grid: &[Vec<bool>]) -> usize {
    let rows = grid.len() as i64;
    let cols = grid[0].len() as i64;
    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            if !tree_at(grid, r, c) {
                continue;
            }
            for dr in 1..rows {
                for dc in 0..cols {
                    let (wr, wc) = (dc, -dr);
                    if tree_at(grid, r + dr, c + dc)
                        && tree_at(grid, r + wr, c + wc)
                        && tree_at(grid, r + dr + wr, c + dc + wc)
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let grid = parse(&input);
    println!("Part 1: {}", count_squares(&grid));
    println!("Part 2: {}", count_rotated(&grid));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_survives_indentation() {
        let map = "#..#
                   .##.";
        assert_eq!(
            parse(map),
            vec![
                vec![true, false, false, true],
                vec![false, true, true, false],
            ]
        );
    }

    #[test]
    fn examples() {
        let cases = [
            // one square each
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#..#\n.....\n.....\n.#..#\n.....", 1),
            (".....\n.....\n.##..\n.##..\n.....", 1),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1),
            // two squares each
            ("#..#\n.##.\n.##.\n#..#", 2),
            ("#...#\n.....\n..#.#\n.....\n#.#.#", 2),
            (
                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
                2,
            ),
            (".##..\n.##.#\n.....\n#.##.\n..##.", 2),
            // bigger counts
            ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
            ("#####\n#####\n#####\n#####\n#####", 30),
        ];
        for (map, want) in cases {
            assert_eq!(count_squares(&parse(map)), want, "failed on\n{map}");
        }
    }

    #[test]
    fn tree_at_edges() {
        let g = parse("#.\n.#");
        assert!(tree_at(&g, 0, 0));
        assert!(!tree_at(&g, 0, 1));
        assert!(!tree_at(&g, -1, 0));
        assert!(!tree_at(&g, 0, 5));
    }

    #[test]
    fn rotated_examples() {
        let cases = [
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#...\n....#\n.....\n#....\n...#.", 1),
            ("..#..\n.....\n#...#\n.....\n..#..", 1),
            (
                "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
                1,
            ),
            (
                "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
                6,
            ),
            (
                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
                6,
            ),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
            (
                "#######\n#######\n#######\n#######\n#######\n#######\n#######",
                196,
            ),
        ];
        for (map, want) in cases {
            assert_eq!(count_rotated(&parse(map)), want, "failed on\n{map}");
        }
    }
}
