//! Advent of Code 2024 Day 1
//!
//! Link: <https://adventofcode.com/2024/day/1>

use anyhow::{Context, Error, Result};
use rustc_hash::FxHashMap;
use std::str::FromStr;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let input = parse_input(input)?;
    Ok((part1(&input), part2(&input)))
}

fn parse_input(input: &str) -> Result<Input> {
    input.parse()
}

/// Total distance between the lists: pair the smallest left ID with the
/// smallest right ID, and so on, and sum the differences.
fn part1(input: &Input) -> usize {
    let mut left = input.left_list.clone();
    let mut right = input.right_list.clone();
    left.sort_unstable();
    right.sort_unstable();

    left.iter().zip(&right).map(|(&l, &r)| l.abs_diff(r)).sum()
}

/// Similarity score: each left ID multiplied by how often it appears in the
/// right list, summed.
fn part2(input: &Input) -> usize {
    let mut counts = FxHashMap::default();

    for right_id in &input.right_list {
        *counts.entry(right_id).or_default() += 1;
    }

    input
        .left_list
        .iter()
        .map(|&l| l * counts.get(&l).unwrap_or(&0))
        .sum()
}

#[derive(Debug, PartialEq)]
struct Input {
    left_list: Vec<usize>,
    right_list: Vec<usize>,
}

impl FromStr for Input {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut left_list = Vec::new();
        let mut right_list = Vec::new();

        for line in s.lines() {
            let (left, right) = line
                .split_once("   ")
                .with_context(|| format!("Invalid line {line:?}"))?;
            left_list.push(left.parse::<usize>()?);
            right_list.push(right.parse::<usize>()?);
        }

        Ok(Self {
            left_list,
            right_list,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
3   4
4   3
2   5
1   3
3   9
3   3";

    #[test]
    fn test_parse_input() {
        let input = parse_input(EXAMPLE).unwrap();
        let expected = Input {
            left_list: vec![3, 4, 2, 1, 3, 3],
            right_list: vec![4, 3, 5, 3, 9, 3],
        };

        assert_eq!(input, expected);
    }

    #[test]
    fn test_part1() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part1(&input), 11);
    }

    #[test]
    fn test_part2() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part2(&input), 31);
    }
}
