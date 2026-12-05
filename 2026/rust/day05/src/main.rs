use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq)]
enum Button {
    Append(String),
    Mul(u128),
    Div(u128),
    Replace(String, String),
    Oct,
    Bksp,
}

const MAX_DISPLAY: u128 = 9999;

fn parse_button(token: &str) -> Button {
    let inner = token.trim_start_matches('[').trim_end_matches(']');
    if inner == "oct" {
        Button::Oct
    } else if inner == "bksp" {
        Button::Bksp
    } else if let Some(n) = inner.strip_prefix('*') {
        Button::Mul(n.parse().unwrap())
    } else if let Some(n) = inner.strip_prefix('/') {
        Button::Div(n.parse().unwrap())
    } else if let Some((a, b)) = inner.split_once("->") {
        Button::Replace(a.to_string(), b.to_string())
    } else {
        Button::Append(inner.to_string())
    }
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input.split_whitespace().map(parse_button).collect()
}

fn reachable(buttons: &[Button], presses: usize) -> HashSet<u128> {
    let mut seen = HashSet::from([0u128]);
    let mut frontier = vec![0u128];
    for _ in 0..presses {
        let mut next = Vec::new();
        for &value in &frontier {
            for button in buttons {
                let n = press(value, button);
                if seen.insert(n) {
                    next.push(n);
                }
            }
        }
        frontier = next;
    }
    seen
}

fn press(value: u128, button: &Button) -> u128 {
    match button {
        Button::Append(a) => format!("{value}{a}").parse().unwrap(),
        Button::Mul(a) => value * a,
        Button::Div(a) => value / a,
        Button::Replace(a, b) => value
            .to_string()
            .replace(a.as_str(), b.as_str())
            .parse()
            .unwrap(),
        Button::Oct => format!("{value:o}").parse().unwrap(),
        Button::Bksp => value / 10,
    }
}

fn press_capped(value: u128, button: &Button) -> u128 {
    let n = press(value, button);
    if n > MAX_DISPLAY {
        value
    } else {
        n
    }
}

fn all_reachable(buttons: &[Button]) -> HashSet<u128> {
    let mut seen = HashSet::from([0u128]);
    let mut frontier = vec![0u128];
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for &value in &frontier {
            for button in buttons {
                let n = press_capped(value, button);
                if seen.insert(n) {
                    next.push(n);
                }
            }
        }
        frontier = next;
    }
    seen
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let buttons = parse_buttons(&input);
    let total: u128 = reachable(&buttons, 3).iter().sum();
    let all_total: u128 = all_reachable(&buttons).iter().sum();
    println!("Part 1: {total}");
    println!("Part 2: {all_total}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_example() {
        let b = parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(
            b,
            vec![
                Button::Append("9".into()),
                Button::Mul(9),
                Button::Div(2),
                Button::Replace("1".into(), "9".into()),
                Button::Oct,
                Button::Bksp,
            ]
        );
    }

    #[test]
    fn press_examples() {
        use Button::*;
        let cases = [
            (0, Append("3".into()), 3),
            (3, Append("3".into()), 33),
            (0, Mul(11), 0),
            (123, Mul(11), 1353),
            (118, Div(7), 16),
            (16, Div(7), 2),
            (101, Replace("1".into(), "8".into()), 808),
            (0, Replace("0".into(), "8".into()), 8),
            (123, Oct, 173),
            (173, Oct, 255),
            (26, Bksp, 2),
            (2, Bksp, 0),
            (0, Bksp, 0),
        ];
        for (start, button, want) in cases {
            assert_eq!(press(start, &button), want, "{start} {button:?}");
        }
    }

    #[test]
    fn reachable_example() {
        let buttons = parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]");
        let found = reachable(&buttons, 3);
        assert_eq!(found.len(), 22);
        assert_eq!(found.iter().sum::<u128>(), 4268);
    }

    #[test]
    fn press_capped_examples() {
        assert_eq!(press_capped(4096, &Button::Mul(2)), 8192);
        assert_eq!(press_capped(8192, &Button::Mul(2)), 8192); // blocked
    }

    #[test]
    fn all_reachable_example() {
        let buttons = parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]");
        let total: u128 = all_reachable(&buttons).iter().sum();
        assert_eq!(total, 35332647);
    }
}
