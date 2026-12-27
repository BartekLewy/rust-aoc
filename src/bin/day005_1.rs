use std::collections::HashSet;
use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/005.txt").expect("File not found");
    let buttons = input
        .split_whitespace()
        .map(|button| button.trim_matches(['[', ']']))
        .map(Button::parse)
        .collect::<Vec<_>>();

    let mut states = HashSet::from([0u64]);

    loop {
        let mut next_states = HashSet::new();

        for &state in &states {
            for button in &buttons {
                let result = button.apply(state);
                if result <= 9999 && !states.contains(&result) {
                    next_states.insert(result);
                }
            }
        }

        if next_states.is_empty() {
            break;
        }

        states.extend(next_states);
    }

    println!("{}", states.iter().sum::<u64>());
}

#[derive(Debug)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Button {
    fn parse(value: &str) -> Self {
        match value {
            "oct" => Self::Octal,
            "bksp" => Self::Backspace,
            value if value.starts_with('*') => {
                Self::Multiply(value.strip_prefix('*').unwrap().parse::<u64>().unwrap())
            }
            value if value.starts_with('/') => {
                Self::Divide(value.strip_prefix('/').unwrap().parse::<u64>().unwrap())
            }
            value if value.contains("->") => {
                let (from, to) = value.split_once("->").unwrap();
                Self::Replace(from.parse().unwrap(), to.parse().unwrap())
            }
            _ => Self::Append(value.parse().unwrap()),
        }
    }

    fn apply(&self, value: u64) -> u64 {
        match self {
            Self::Multiply(n) => value * n,
            Self::Divide(n) => value / n,
            Self::Backspace => value / 10,
            Self::Octal => {
                let mut value = value;
                let mut result = 0;
                let mut multiplier = 1;

                while value > 0 {
                    result += (value % 8) * multiplier;
                    value /= 8;
                    multiplier *= 10;
                }

                result
            }
            Self::Replace(from, to) => value.to_string().replace(from, to).parse().unwrap(),
            Self::Append(n) => value * 10 + n,
        }
    }
}
