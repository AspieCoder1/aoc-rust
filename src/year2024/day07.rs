//! Advent of Code 2024 Day 7
//!
//! Link: <https://adventofcode.com/2024/day/7>

use anyhow::{Context, Result};
use std::str::FromStr;
pub fn main(input_data: &str) -> Result<(usize, usize)> {
    let input = parse_input(input_data)?;
    Ok((part1(&input), part2(&input)))
}

fn parse_input(input_data: &str) -> Result<Vec<Calibration>> {
    input_data.lines().map(Calibration::from_str).collect()
}

/// Arithmetic digit-concatenation (e.g. `concat(12, 34) == 1234`), avoiding
/// the far more expensive `to_string` + re-`parse` round trip.
fn concat(a: usize, b: usize) -> usize {
    let digits = if b == 0 { 1 } else { b.ilog10() + 1 };
    a * 10_usize.pow(digits) + b
}

/// Expands `vals` by one operand, discarding any result that already
/// exceeds `target`: every operator here (+, *, and `||` concatenation) is
/// monotonically non-decreasing on positive operands, so a value that's
/// already too big can never shrink back down as the remaining operands are
/// applied, and is safe to prune.
fn expand<const WITH_CONCAT: bool>(vals: Vec<usize>, value: usize, target: usize) -> Vec<usize> {
    let mut next_vals = Vec::with_capacity(vals.len() * if WITH_CONCAT { 3 } else { 2 });
    for val in vals {
        let sum = val + value;
        if sum <= target {
            next_vals.push(sum);
        }
        let product = val * value;
        if product <= target {
            next_vals.push(product);
        }
        if WITH_CONCAT {
            let concatenated = concat(val, value);
            if concatenated <= target {
                next_vals.push(concatenated);
            }
        }
    }
    next_vals
}

fn part1(input: &[Calibration]) -> usize {
    let mut acc = 0;
    for calibration in input {
        let mut vals = vec![calibration.equation[0]];
        for &value in calibration.equation.iter().skip(1) {
            vals = expand::<false>(vals, value, calibration.value);
        }
        if vals.contains(&calibration.value) {
            acc += calibration.value;
        }
    }
    acc
}

fn part2(input: &[Calibration]) -> usize {
    let mut acc = 0;
    for calibration in input {
        let mut vals = vec![calibration.equation[0]];
        for &value in calibration.equation.iter().skip(1) {
            vals = expand::<true>(vals, value, calibration.value);
        }
        if vals.contains(&calibration.value) {
            acc += calibration.value;
        }
    }
    acc
}

struct Calibration {
    value: usize,
    equation: Vec<usize>,
}

impl FromStr for Calibration {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (value, equation) = s
            .split_once(": ")
            .with_context(|| format!("Invalid calibration {s:?}"))?;
        let equation = equation
            .split(' ')
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            value: value.parse()?,
            equation,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
190: 10 19
3267: 81 40 27
83: 17 5
156: 15 6
7290: 6 8 6 15
161011: 16 10 13
192: 17 8 14
21037: 9 7 18 13
292: 11 6 16 20";

    #[test]
    fn test_part1() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part1(&input), 3749);
    }

    #[test]
    fn test_part2() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part2(&input), 11387);
    }

    #[test]
    fn test_concat() {
        assert_eq!(concat(15, 6), 156);
        assert_eq!(concat(12, 34), 1234);
        assert_eq!(concat(5, 0), 50);
        assert_eq!(concat(0, 0), 0);
    }
}
