//! Advent of Code 2026 Day 8
//! Link: <https://adventofcode.com/2026/day/8>
//!

use anyhow::{Result, anyhow};
use std::str::FromStr;

/// Part two asks for the password 100,000,000,000,000 characters further
/// into the (effectively infinite) generated string than part one.
const PART_TWO_OFFSET: usize = 100_000_000_000_000;

pub fn main(input: &str) -> Result<(String, String)> {
    let mut input = Input::from_str(input)?;
    let part1 = solve(&input);
    input.start += PART_TWO_OFFSET;
    let part2 = solve(&input);
    Ok((part1, part2))
}

/// Returns `n`th triangular number, `n * (n + 1) / 2`.
fn triangular_number(n: usize) -> usize {
    // Divide the even term first to prevent unnecessary intermediate overflow
    if n.is_multiple_of(2) {
        (n / 2) * (n + 1)
    } else {
        n * (n + 1).div_ceil(2)
    }
}

/// Resolves each character of the password without ever materialising the
/// generated string, which would be astronomically long for part two.
///
/// Step `n` appends `n` characters (a reversed copy of positions `n..2n-1`),
/// so the string's length after step `n` is `l + Tri(n)`, where `l` is the
/// seed's length and `Tri` is the triangular number function. For a position
/// `i` past the seed, we work backwards: find the step `n` that must have
/// added it (the smallest `n` with `Tri(n) >= i - l`), then follow that
/// step's reversal to the earlier position it was copied from, and repeat
/// until the position lands inside the original seed.
fn solve(input: &Input) -> String {
    let seed = input.seed.as_bytes();
    let mut result = String::new();

    for pos in input.start..input.start + input.length {
        let mut i = pos;

        while i > seed.len() {
            // n satisfies n^2 + n - 2*(i - l) >= 0; solving via the quadratic
            // formula gives n = [-1 + sqrt(1 + 8*(i - l))] / 2. The block's
            // k-th character (k = (i-l) - Tri(n-1)) came from position
            // 2n - k, which simplifies to n + Tri(n) + l - i.
            let diff = (i - seed.len()) as f64;
            let step_added = f64::ceil((-1.0_f64 + f64::sqrt(1_f64 + 8_f64 * diff)) / 2.0_f64) as usize;

            i = step_added + triangular_number(step_added) + seed.len() - i;
        }
        result.push(seed[i - 1] as char);
    }
    result
}

#[derive(Debug)]
struct Input {
    seed: String,
    start: usize,
    length: usize,
}

impl FromStr for Input {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.trim().lines();

        let seed = lines
            .next()
            .ok_or_else(|| anyhow!("Empty input"))?
            .strip_prefix("Seed: ")
            .ok_or(anyhow!("Invalid seed line"))?
            .to_owned();
        let start = lines
            .next()
            .ok_or_else(|| anyhow!("Missing password start line"))?
            .strip_prefix("Password start: ")
            .ok_or(anyhow!("Invalid password start line"))?
            .parse::<usize>()?;
        let length = lines
            .next()
            .ok_or_else(|| anyhow!("Missing password length line"))?
            .strip_prefix("Password length: ")
            .ok_or(anyhow!("Invalid password length line"))?
            .parse::<usize>()?;

        Ok(Self {
            seed,
            start,
            length,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_parse_input() {
        let result = Input::from_str(EXAMPLE).unwrap();

        assert_eq!(result.seed, "abcde");
        assert_eq!(result.start, 60);
        assert_eq!(result.length, 8);
    }

    #[test]
    fn test_part1() {
        let result = Input::from_str(EXAMPLE).unwrap();

        assert_eq!(solve(&result), "dceacbed");
    }

    #[test]
    fn test_part2() {
        let mut result = Input::from_str(EXAMPLE).unwrap();
        result.start += PART_TWO_OFFSET;

        assert_eq!(solve(&result), "edebcaac");
    }
}
