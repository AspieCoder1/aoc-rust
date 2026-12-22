//! Advent of Code 2024 Day 5
//!
//! Link: <https://adventofcode.com/2024/day/5>

use anyhow::{Context, Error, Result};
use itertools::Itertools;
use std::cmp::Ordering;
use rustc_hash::{FxHashMap, FxHashSet};
use std::str::FromStr;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let input = parse_input(input)?;
    Ok((part1(&input), part2(&input)))
}

fn parse_input(input: &str) -> Result<Input> {
    input.parse()
}

/// Sum of the middle page of every update already in a valid order.
fn part1(input: &Input) -> usize {
    let mut acc = 0;
    for update in &input.updates {
        if !input.is_valid_update(update) {
            continue;
        }
        acc += update.get((update.len()) / 2).unwrap_or(&0);
    }
    acc
}

/// Sum of the middle page of every invalid update, once sorted into a valid
/// order.
fn part2(input: &Input) -> usize {
    let mut acc = 0;
    for update in &input.updates {
        if !input.is_valid_update(update) {
            acc += update
                .iter()
                .sorted_by(|&a, &b| input.compare_page_ordering(a, b))
                .nth(update.len() / 2)
                .unwrap_or(&0);
        }
    }
    acc
}

#[derive(Debug, PartialEq)]
struct Input {
    ordering: FxHashMap<usize, FxHashSet<usize>>,
    updates: Vec<Vec<usize>>,
}

impl Input {
    fn is_valid_update(&self, update: &[usize]) -> bool {
        for i in 0..update.len() {
            for j in i + 1..update.len() {
                if let Some(value) = self.ordering.get(&update[j])
                    && value.contains(&update[i])
                {
                    return false;
                }
            }
        }
        true
    }

    fn compare_page_ordering(&self, page_a: &usize, page_b: &usize) -> Ordering {
        if let Some(ordering) = self.ordering.get(page_a)
            && ordering.contains(page_b)
        {
            Ordering::Less
        } else if let Some(ordering) = self.ordering.get(page_b)
            && ordering.contains(page_a)
        {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    }
}

impl FromStr for Input {
    type Err = Error;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let (orderings, updates) = input
            .split_once("\n\n")
            .context("Missing blank line between orderings and updates")?;
        let mut ordering: FxHashMap<usize, FxHashSet<usize>> = FxHashMap::default();

        for comparison in orderings.lines() {
            let (left, right) = comparison
                .split_once('|')
                .with_context(|| format!("Invalid ordering {comparison:?}"))?;
            ordering
                .entry(left.trim().parse()?)
                .or_default()
                .insert(right.trim().parse()?);
        }

        let updates = updates
            .lines()
            .map(|line| {
                line.split(',')
                    .map(|num| {
                        num.parse()
                            .with_context(|| format!("Invalid page {num:?} in {line:?}"))
                    })
                    .collect()
            })
            .collect::<Result<_>>()?;

        Ok(Self { ordering, updates })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
47|53
97|13
97|61
97|47
75|29
61|13
75|53
29|13
97|29
53|29
61|53
97|53
61|29
47|13
75|47
97|75
47|61
75|61
47|29
75|13
53|13

75,47,61,53,29
97,61,53,29,13
75,29,13
75,97,47,61,53
61,13,29
97,13,75,29,47";

    #[test]
    fn test_parse_input() {
        let input = parse_input(EXAMPLE).unwrap();
        let expected_ordering: FxHashMap<usize, FxHashSet<usize>> = FxHashMap::from_iter([
            (47, FxHashSet::from_iter([53, 13, 61, 29])),
            (97, FxHashSet::from_iter([13, 61, 47, 29, 53, 75])),
            (75, FxHashSet::from_iter([29, 53, 47, 61, 13])),
            (61, FxHashSet::from_iter([13, 53, 29])),
            (29, FxHashSet::from_iter([13])),
            (53, FxHashSet::from_iter([29, 13])),
        ]);
        let expected_updates = vec![
            vec![75, 47, 61, 53, 29],
            vec![97, 61, 53, 29, 13],
            vec![75, 29, 13],
            vec![75, 97, 47, 61, 53],
            vec![61, 13, 29],
            vec![97, 13, 75, 29, 47],
        ];
        let expected_input = Input {
            ordering: expected_ordering,
            updates: expected_updates,
        };

        assert_eq!(input, expected_input);
    }

    #[test]
    fn test_compare_page_ordering() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(input.compare_page_ordering(&47, &53), Ordering::Less);
        assert_eq!(input.compare_page_ordering(&47, &29), Ordering::Less);
        assert_eq!(input.compare_page_ordering(&47, &13), Ordering::Less);
        assert_eq!(input.compare_page_ordering(&53, &61), Ordering::Greater);
    }

    #[test]
    fn test_part1() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part1(&input), 143);
    }

    #[test]
    fn test_part2() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part2(&input), 123);
    }
}
