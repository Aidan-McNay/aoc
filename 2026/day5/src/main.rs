use std::{collections::HashSet, str::FromStr};
use utils::FileReader;

#[derive(Debug)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, num: usize) -> usize {
        match self {
            Self::Append(val) => (num * 10) + val,
            Self::Multiply(val) => num * val,
            Self::Divide(val) => num / val,
            Self::Replace(a, b) => num
                .to_string()
                .replace(a.as_str(), b.as_str())
                .parse()
                .unwrap(),
            Self::Octal => format!("{num:o}").parse().unwrap(),
            Self::Backspace => num / 10,
        }
    }
}

impl FromStr for Button {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let data = s.trim_matches(|c| c == '[' || c == ']');
        if data.contains("->") {
            let components = data.split("->").collect::<Vec<_>>();
            return Ok(Self::Replace(
                components[0].to_owned(),
                components[1].to_owned(),
            ));
        };
        match data {
            "oct" => {
                return Ok(Self::Octal);
            }
            "bksp" => {
                return Ok(Self::Backspace);
            }
            _ => (),
        }
        match data.chars().next().unwrap() {
            '*' => Ok(Self::Multiply(data[1..].parse().unwrap())),
            '/' => Ok(Self::Divide(data[1..].parse().unwrap())),
            _ => Ok(Self::Append(data.parse().unwrap())),
        }
    }
}

fn main() {
    let file_name = std::env::args().nth(1).expect("Usage: <binary> input.txt");
    let buttons = FileReader::new(file_name.as_str())
        .flat_map(|line| {
            line.split_whitespace()
                .map(|s| s.parse::<Button>().unwrap())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let mut possible_numbers = HashSet::from([0usize]);
    for _ in 0..3 {
        possible_numbers = possible_numbers
            .iter()
            .flat_map(|num| buttons.iter().map(|b| b.apply(*num)))
            .chain(possible_numbers.clone().into_iter())
            .collect();
    }
    println!(
        "Part 1: Sum of all possible 3-button values is {}",
        possible_numbers.iter().sum::<usize>()
    );
    possible_numbers = HashSet::from([0usize]); // Could contain large numbers
    loop {
        let new_values = possible_numbers
            .iter()
            .flat_map(|num| buttons.iter().map(|b| b.apply(*num)))
            .filter(|val| !possible_numbers.contains(val) && *val < 10000)
            .collect::<Vec<_>>();
        if new_values.is_empty() {
            break;
        } else {
            possible_numbers.extend(new_values);
        }
    }
    println!(
        "Part 2: Sum of all possible values is {}",
        possible_numbers.iter().sum::<usize>()
    );
}
