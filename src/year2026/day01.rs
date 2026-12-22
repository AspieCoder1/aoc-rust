//! Advent of Code 2026 Day 1
//!
//! Link: <https://adventofcode.com/2026/day/1>

use anyhow::{Context, Result};
use std::cmp::Reverse;
use rustc_hash::FxHashMap;

pub fn main(input: &str) -> Result<(u64, u64)> {
    let input = parse_input(input)?;

    Ok((part1(&input), part2(&input)))
}

fn parse_input(input: &str) -> Result<Vec<u64>> {
    input
        .lines()
        .map(|line| line.parse().with_context(|| format!("Invalid ID {line:?}")))
        .collect()
}

fn counts(input: &[u64]) -> FxHashMap<u64, u32> {
    let mut counts = FxHashMap::default();
    for &id in input {
        *counts.entry(id).or_insert(0) += 1;
    }
    counts
}

/// Product of the 3 most frequent IDs.
fn part1(input: &[u64]) -> u64 {
    let mut by_count: Vec<_> = counts(input).into_iter().collect();
    by_count.sort_unstable_by_key(|&(_, count)| Reverse(count));
    by_count.iter().take(3).map(|&(id, _)| id).product()
}

/// Product of the 3 least frequent IDs.
fn part2(input: &[u64]) -> u64 {
    let mut by_count: Vec<_> = counts(input).into_iter().collect();
    by_count.sort_unstable_by_key(|&(_, count)| count);
    by_count.iter().take(3).map(|&(id, _)| id).product()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        let input: Vec<u64> = parse_input(EXAMPLE).unwrap();
        assert_eq!(part1(&input), 186276);
    }

    #[test]
    fn test_part2() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part2(&input), 193050);
    }
}
