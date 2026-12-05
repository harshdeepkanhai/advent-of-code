#[derive(Debug, Clone, PartialEq)]
enum Button {
    Append(String),
    Mul(u128),
    Div(u128),
    Replace(String, String),
    Oct,
    Bksp,
}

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

fn main() {}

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
}
