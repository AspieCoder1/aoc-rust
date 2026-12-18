//! Advent of Code 2026 Day 11
//! Link: <https://adventofcode.com/2026/day/11>
//!

use anyhow::{Result, anyhow};
use std::str::FromStr;

type Input = Vec<Instruction>;

pub fn main(input: &str) -> Result<(i64, usize)> {
    let input = parse_input(input)?;

    Ok((part1(&input), part2(&input)))
}

/// One of the two forms an instruction's `acc = ...` body can take. Both are
/// affine in `value` with slope `±1`, which is what makes them invertible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    /// `acc = acc + X`
    Add(i64),
    /// `acc = X - acc`
    SubtractFrom(i64),
}

impl Op {
    /// Runs the op forward: the accumulator value after, given the value before.
    fn apply(&self, value: i64) -> i64 {
        match self {
            Op::Add(amount) => value + amount,
            Op::SubtractFrom(amount) => amount - value,
        }
    }

    /// Runs the op backward: the accumulator value before, given the value after.
    fn invert(&self, value: i64) -> i64 {
        match self {
            Op::Add(amount) => value - amount,
            Op::SubtractFrom(amount) => amount - value,
        }
    }
}

/// An instruction's optional `if acc < Y` / `if acc > Y` guard, checked
/// against the accumulator's value before the instruction runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

impl Condition {
    /// Whether `value` satisfies this condition.
    fn satisfied(&self, value: i64) -> bool {
        match self {
            Condition::LessThan(x) => value < *x,
            Condition::GreaterThan(x) => value > *x,
        }
    }
}

/// A single line of the logistics software: an operation, and the
/// condition (if any) that must hold for it to run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Instruction {
    op: Op,
    condition: Option<Condition>,
}

impl FromStr for Instruction {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let tokens: Vec<&str> = s.split_whitespace().collect();

        let op = match tokens[3] {
            "+" => Op::Add(tokens[4].parse()?),
            "-" => Op::SubtractFrom(tokens[2].parse()?),
            _ => return Err(anyhow!("unrecognised instruction: {s}")),
        };

        let condition = match tokens.get(5) {
            Some(&"if") => {
                let value = tokens[8].parse()?;
                Some(match tokens[7] {
                    "<" => Condition::LessThan(value),
                    ">" => Condition::GreaterThan(value),
                    _ => return Err(anyhow!("unrecognised condition: {s}")),
                })
            }
            _ => None,
        };

        Ok(Instruction { op, condition })
    }
}

impl Instruction {
    /// Runs the instruction forward: applies `op` if there's no condition or
    /// the condition is satisfied, otherwise leaves `value` unchanged.
    fn apply(&self, value: i64) -> i64 {
        match self.condition {
            None => self.op.apply(value),
            Some(condition) => {
                if condition.satisfied(value) {
                    self.op.apply(value)
                } else {
                    value
                }
            }
        }
    }
}

/// Inverts an (ordered) range of "after" values through `op`, producing the
/// ordered range of "before" values that would produce them.
fn invert_range(op: Op, lo: i64, hi: i64) -> (i64, i64) {
    let a = op.invert(lo);
    let b = op.invert(hi);
    (a.min(b), a.max(b))
}

/// Clips `[lo, hi]` to the sub-range where `condition` does (or does not,
/// when `satisfy` is `false`) hold, returning `None` if that sub-range is
/// empty.
fn clip(lo: i64, hi: i64, condition: Condition, satisfy: bool) -> Option<(i64, i64)> {
    let (lo, hi) = match (condition, satisfy) {
        (Condition::LessThan(y), true) => (lo, hi.min(y - 1)),
        (Condition::LessThan(y), false) => (lo.max(y), hi),
        (Condition::GreaterThan(y), true) => (lo.max(y + 1), hi),
        (Condition::GreaterThan(y), false) => (lo, hi.min(y)),
    };
    (lo <= hi).then_some((lo, hi))
}

fn parse_input(input: &str) -> Result<Input> {
    input.lines().map(str::parse).collect()
}

/// Runs the program forward from accumulator value 2026 to find the
/// location ID of the hard copy of pi.
fn part1(input: &Input) -> i64 {
    input
        .iter()
        .fold(2026, |acc, instruction| instruction.apply(acc))
}

/// Counts every starting accumulator value whose forward run through the
/// program ends at 2026.
///
/// Works backward from the known final value, tracking the set of possible
/// accumulator values at each point in the program as a sorted, disjoint
/// list of closed ranges rather than individual integers. Each instruction
/// maps the current ranges back through its inverse (see `invert_range`);
/// a conditional instruction additionally splits each range into the
/// sub-range where it ran and the sub-range where it didn't (see `clip`).
/// Ranges are merged back together wherever they end up touching, which is
/// what keeps the range count from exploding combinatorially across the
/// program's many conditionals.
///
/// `ranges` is kept sorted and merged as an invariant, which avoids ever
/// needing a full sort: `invert_range` is a shift (order-preserving) for
/// `Add` and a reflection (order-reversing) for `SubtractFrom`, so mapping
/// it over an already-sorted list yields another sorted list, at most
/// needing a `reverse()`. A conditional instruction's "ran" and "didn't
/// run" sub-ranges are therefore each already sorted on their own, so
/// combining them is a linear merge rather than a fresh sort.
fn part2(input: &Input) -> usize {
    let mut ranges: Vec<(i64, i64)> = vec![(2026, 2026)];

    for instruction in input.iter().rev() {
        ranges = match instruction.condition {
            None => {
                let mut next: Vec<(i64, i64)> = ranges
                    .iter()
                    .map(|&(lo, hi)| invert_range(instruction.op, lo, hi))
                    .collect();
                if matches!(instruction.op, Op::SubtractFrom(_)) {
                    next.reverse();
                }
                next
            }
            Some(condition) => {
                let mut ran: Vec<(i64, i64)> = ranges
                    .iter()
                    .filter_map(|&(lo, hi)| {
                        let (inv_lo, inv_hi) = invert_range(instruction.op, lo, hi);
                        clip(inv_lo, inv_hi, condition, true)
                    })
                    .collect();
                if matches!(instruction.op, Op::SubtractFrom(_)) {
                    ran.reverse();
                }
                let pass = ranges
                    .iter()
                    .filter_map(|&(lo, hi)| clip(lo, hi, condition, false));

                merge_touching(itertools::merge(ran, pass).collect())
            }
        };
    }

    ranges.iter().map(|&(lo, hi)| (hi - lo + 1) as usize).sum()
}

/// Merges adjacent entries of an already-sorted range list wherever they
/// touch (or overlap).
fn merge_touching(ranges: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    let mut merged: Vec<(i64, i64)> = Vec::with_capacity(ranges.len());
    for (lo, hi) in ranges {
        match merged.last_mut() {
            Some((_, last_hi)) if lo <= *last_hi + 1 => *last_hi = (*last_hi).max(hi),
            _ => merged.push((lo, hi)),
        }
    }
    merged
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test_parse_input() {
        let input = parse_input(EXAMPLE).unwrap();

        assert_eq!(input.len(), 12);
    }

    #[test]
    fn test_instruction_from_str() {
        assert_eq!(
            Instruction::from_str("acc = acc + 48 if acc < 460").unwrap(),
            Instruction {
                op: Op::Add(48),
                condition: Some(Condition::LessThan(460)),
            }
        );
        assert_eq!(
            Instruction::from_str("acc = 1538 - acc").unwrap(),
            Instruction {
                op: Op::SubtractFrom(1538),
                condition: None,
            }
        );
        assert_eq!(
            Instruction::from_str("acc = acc + -8 if acc > 1554").unwrap(),
            Instruction {
                op: Op::Add(-8),
                condition: Some(Condition::GreaterThan(1554)),
            }
        );
    }

    #[test]
    fn test_part1() {
        let input = parse_input(EXAMPLE).unwrap();

        assert_eq!(part1(&input), 3545);
    }

    #[test]
    fn test_part2() {
        let input = parse_input(EXAMPLE).unwrap();

        assert_eq!(part2(&input), 40);
    }
}
