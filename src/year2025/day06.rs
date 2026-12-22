//! Advent of Code 2025 Day 6
//!
//! Link: <https://adventofcode.com/2025/day/6>

use anyhow::{Context, Result, ensure};

pub fn main(input: &str) -> Result<(u64, u64)> {
    let input = parse_input(input)?;

    Ok((part1(&input), part2(&input)))
}

pub fn parse_input(input: &str) -> Result<Vec<Calculation>> {
    let max_length = input.lines().map(str::len).max().context("Empty input")?;
    let mut data = input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    for row in &mut data {
        if row.len() < max_length {
            row.extend(vec![' '; max_length - row.len()]);
        }
    }

    let mut operator_idx = data
        .last()
        .expect("input has at least one line")
        .iter()
        .enumerate()
        .filter(|&(_, &op)| op == '+' || op == '*')
        .map(|(idx, _)| idx)
        .collect::<Vec<_>>();
    operator_idx.push(max_length + 1);

    let mut calculations = Vec::new();
    for w in operator_idx.windows(2).map(|w| (w[0], w[1] - 1)) {
        let mut numbers = Vec::new();
        for row in &data {
            numbers.push(row[w.0..w.1].to_vec());
        }

        let op = match numbers.last().expect("every calculation has an operator row")[0] {
            '+' => Operation::Add,
            '*' => Operation::Multiply,
            _ => unreachable!("Invalid operation"),
        };
        numbers.pop();
        ensure!(
            numbers.iter().flatten().all(|&c| c.is_ascii_digit() || c == ' '),
            "Calculation should only contain digits and spaces: {numbers:?}"
        );

        calculations.push(Calculation {
            numbers,
            operation: op,
        });
    }
    Ok(calculations)
}

/// Grand total of the worksheet's problems, reading each number across its
/// row.
pub fn part1(input: &[Calculation]) -> u64 {
    let mut acc = 0;
    for calculation in input {
        let terms: Vec<u64> = calculation
            .numbers
            .iter()
            .map(String::from_iter)
            .map(|s| s.trim().parse().expect("parse_input checks numbers are digits"))
            .collect();
        acc += match calculation.operation {
            Operation::Add => terms.iter().sum::<u64>(),
            Operation::Multiply => terms.iter().product::<u64>(),
        }
    }
    acc
}

/// Grand total of the worksheet's problems, reading each number down its
/// column, right to left.
pub fn part2(input: &[Calculation]) -> u64 {
    let mut acc = 0;
    for calculation in input {
        let mut terms: Vec<u64> = Vec::new();
        for c in (0..calculation.numbers[0].len()).rev() {
            let term = String::from_iter(calculation.numbers.iter().map(|row| row[c].to_string()))
                .trim()
                .parse::<u64>()
                .expect("parse_input checks numbers are digits");
            terms.push(term);
        }

        acc += match calculation.operation {
            Operation::Add => terms.iter().sum::<u64>(),
            Operation::Multiply => terms.iter().product::<u64>(),
        }
    }
    acc
}

#[derive(Debug, Clone, Copy)]
enum Operation {
    Add,
    Multiply,
}

#[derive(Debug, Clone)]
pub struct Calculation {
    numbers: Vec<Vec<char>>,
    operation: Operation,
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
123 328  51 64
 45 64  387 23
  6 98  215 314
*   +   *   +  ";

    #[test]
    fn test_part1() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part1(&input), 4277556);
    }

    #[test]
    fn test_part2() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part2(&input), 3263827);
    }
}
