use std::collections::VecDeque;

use hashbrown::HashSet;
use regex::Regex;

advent_of_code::solution!(5);

#[derive(Debug)]
enum Button {
    App(u64),
    Mul(u64),
    Div(u64),
    Repl(u64, u64),
    Oct,
    Bksp,
}

fn parse_input(input: &str) -> Vec<Button> {
    let regex = Regex::new(
        r"\[(?:(?<app>[0-9])|\*(?<mul>[0-9])|/(?<div>[0-9])|(?<repl_from>[0-9])->(?<repl_to>[0-9])|(?<oct>oct)|(?<bksp>bksp))\]",
    )
    .unwrap();

    regex
        .captures_iter(input)
        .map(|captures| {
            if let Some(value) = captures.name("app") {
                Button::App(value.as_str().parse().unwrap())
            } else if let Some(value) = captures.name("mul") {
                Button::Mul(value.as_str().parse().unwrap())
            } else if let Some(value) = captures.name("div") {
                Button::Div(value.as_str().parse().unwrap())
            } else if let Some(from) = captures.name("repl_from") {
                let to = captures.name("repl_to").unwrap();
                Button::Repl(from.as_str().parse().unwrap(), to.as_str().parse().unwrap())
            } else if captures.name("oct").is_some() {
                Button::Oct
            } else {
                Button::Bksp
            }
        })
        .collect()
}

fn apply_button(button: &Button, old_value: u64) -> u64 {
    match button {
        Button::App(n) => old_value * 10 + n,
        Button::Mul(n) => old_value * n,
        Button::Div(n) => old_value / n,
        Button::Repl(a, b) => {
            let string = old_value.to_string();
            let new_string = string.replace(&a.to_string(), &b.to_string());
            new_string.parse().unwrap()
        }
        Button::Oct => {
            let new_string = format!("{:o}", old_value);
            new_string.parse().unwrap()
        }
        Button::Bksp => old_value / 10,
    }
}

fn bfs(buttons: &[Button], max_depth: usize) -> u64 {
    let mut visited = HashSet::new();
    let mut frontier = VecDeque::new();
    frontier.push_back((0, 0));

    while let Some((value, depth)) = frontier.pop_front() {
        if visited.contains(&value) {
            continue;
        }

        visited.insert(value);

        for button in buttons {
            let new_value = apply_button(button, value);
            if depth < max_depth && new_value < 10_000 {
                frontier.push_back((new_value, depth + 1));
            }
        }
    }

    visited.into_iter().sum()
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = parse_input(input);
    let result = bfs(&buttons, 3);

    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = parse_input(input);
    let result = bfs(&buttons, usize::MAX);

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
