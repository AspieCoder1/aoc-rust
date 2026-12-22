//! Advent of Code 2024 Day 19
//!
//! Link: <https://adventofcode.com/2024/day/19>

use anyhow::{Context, Result};
use rustc_hash::{FxHashMap, FxHashSet};

pub fn main(input: &str) -> Result<(usize, usize)> {
    let (towels, designs) = parse_input(input)?;

    Ok(solve(&towels, &designs))
}

/// Parses the available towel patterns and the desired designs.
fn parse_input(input: &str) -> Result<(Vec<&str>, Vec<&str>)> {
    let (towels, designs) = input
        .split_once("\n\n")
        .context("Expected a blank line between towels and designs")?;
    let towels = towels.split(", ").collect();
    let designs = designs.lines().collect();

    Ok((towels, designs))
}

/// Answers both parts from a single count per design: part 1 is the number of
/// designs that can be made at all, and part 2 is the total number of ways to
/// make them.
fn solve(towels: &[&str], designs: &[&str]) -> (usize, usize) {
    let ways = count_all_ways(towels, designs);
    let possible = ways.iter().filter(|&&count| count > 0).count();

    (possible, ways.iter().sum())
}

/// Counts the ways to make each design, in order.
///
/// The towels go into a set so that each step only looks up prefixes up to the
/// longest towel's length, rather than trying every towel.
fn count_all_ways(towels: &[&str], designs: &[&str]) -> Vec<usize> {
    let longest = towels.iter().map(|towel| towel.len()).max().unwrap_or(0);
    let towels: FxHashSet<&str> = towels.iter().copied().collect();

    designs
        .iter()
        .map(|design| count_ways(design, &towels, longest, &mut FxHashMap::default()))
        .collect()
}

/// Counts the ways to make `design` by joining towels end to end. `cache` maps
/// each remaining suffix of the design to its number of ways.
fn count_ways<'a>(
    design: &'a str,
    towels: &FxHashSet<&str>,
    longest: usize,
    cache: &mut FxHashMap<&'a str, usize>,
) -> usize {
    // Base case: there is one way to build nothing
    if design.is_empty() {
        return 1;
    }

    // Already solved
    if let Some(&ways) = cache.get(design) {
        return ways;
    }

    // Inductive step: add up the ways to finish after each towel that fits
    let ways = (1..=longest)
        .filter_map(|len| design.split_at_checked(len))
        .filter(|(towel, _)| towels.contains(towel))
        .map(|(_, remainder)| count_ways(remainder, towels, longest, cache))
        .sum();
    cache.insert(design, ways);
    ways
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
r, wr, b, g, bwu, rb, gb, br

brwrr
bggr
gbbr
rrbgbr
ubwu
bwurrg
brgr
bbrgwb";

    #[test]
    fn test_parse_input() {
        let (towels, designs) = parse_input(EXAMPLE).unwrap();
        assert_eq!(towels, ["r", "wr", "b", "g", "bwu", "rb", "gb", "br"]);
        assert_eq!(designs.len(), 8);
        assert_eq!(designs[0], "brwrr");
        assert_eq!(designs[7], "bbrgwb");
    }

    #[test]
    fn test_count_all_ways() {
        let (towels, designs) = parse_input(EXAMPLE).unwrap();
        let ways = count_all_ways(&towels, &designs);
        assert_eq!(ways, [2, 1, 4, 6, 0, 1, 2, 0]);
    }

    #[test]
    fn test_solve() {
        let (towels, designs) = parse_input(EXAMPLE).unwrap();
        assert_eq!(solve(&towels, &designs), (6, 16));
    }
}
