//! Advent of Code 2025 Day 5
//!
//! Link: <https://adventofcode.com/2025/day/5>

use anyhow::{Context, Error, Result};
use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;
use std::str::FromStr;

pub fn main(input: &str) -> Result<(u32, u64)> {
    let input = parse_input(input)?;
    Ok((part1(&input), part2(&input)))
}

pub fn parse_input(input: &str) -> Result<Input> {
    input.parse()
}

/// Number of available ingredient IDs that fall in a fresh range.
pub fn part1(input: &Input) -> u32 {
    let intervals = merge_intervals(&input.intervals);
    let mut acc = 0;

    for ingredient_id in &input.ingredient_ids {
        for interval in &intervals {
            if ingredient_id >= &interval.start && ingredient_id <= &interval.end {
                acc += 1;
            }
        }
    }
    acc
}

/// Number of distinct IDs covered by the fresh ranges, after merging
/// overlapping ones.
pub fn part2(input: &Input) -> u64 {
    let intervals = merge_intervals(&input.intervals);
    let mut acc = 0;

    for interval in &intervals {
        acc += interval.end - interval.start + 1;
    }
    acc
}

fn merge_intervals(intervals: &[Interval]) -> Vec<Interval> {
    // Add intervals to the heap
    let mut min_heap = BinaryHeap::new();
    for interval in intervals.iter().copied() {
        min_heap.push(Reverse(interval));
    }

    if let Some(Reverse(initial_interval)) = min_heap.pop() {
        let mut merged_intervals = vec![initial_interval];

        while let Some(Reverse(interval)) = min_heap.pop() {
            let previous_interval = merged_intervals
                .last_mut()
                .expect("merged_intervals starts with the first interval");
            if interval.start <= previous_interval.end {
                previous_interval.end = u64::max(previous_interval.end, interval.end);
            } else {
                merged_intervals.push(interval);
            }
        }
        merged_intervals
    } else {
        intervals.to_vec()
    }
}

#[derive(Debug, Clone, Copy)]
struct Interval {
    start: u64,
    end: u64,
}

#[derive(Debug, Clone)]
pub struct Input {
    intervals: Vec<Interval>,
    ingredient_ids: Vec<u64>,
}

impl FromStr for Input {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (intervals, ingredient_ids) = s
            .split_once("\n\n")
            .context("Missing blank line between intervals and ingredient IDs")?;
        let intervals = intervals
            .lines()
            .map(|line| {
                let (a, b) = line
                    .split_once('-')
                    .with_context(|| format!("Invalid interval {line:?}"))?;
                Ok(Interval {
                    start: a.parse()?,
                    end: b.parse()?,
                })
            })
            .collect::<Result<_>>()?;
        let ingredient_ids = ingredient_ids
            .lines()
            .map(|line| {
                line.parse()
                    .with_context(|| format!("Invalid ingredient ID {line:?}"))
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            intervals,
            ingredient_ids,
        })
    }
}

impl Eq for Interval {}

impl PartialEq<Self> for Interval {
    fn eq(&self, other: &Self) -> bool {
        self.start == self.end && other.start == other.end
    }
}

impl PartialOrd<Self> for Interval {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Interval {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.start.cmp(&other.start)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
3-5
10-14
16-20
12-18

1
5
8
11
17
32";

    #[test]
    fn test_part1() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part1(&input), 3);
    }

    #[test]
    fn test_part2() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part2(&input), 14);
    }
}
