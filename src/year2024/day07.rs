//! Advent of Code 2024 Day 7
//!
//! Link: <https://adventofcode.com/2024/day/7>

use anyhow::{Context, Result};
use std::str::FromStr;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let input = parse_input(input)?;
    Ok((part1(&input), part2(&input)))
}

fn parse_input(input: &str) -> Result<Vec<Calibration>> {
    input.lines().map(Calibration::from_str).collect()
}

/// Undoes digit concatenation: if `target`'s decimal digits end with
/// `suffix`'s, returns what was concatenated in front of it (e.g.
/// `unconcat(1234, 34) == Some(12)`).
fn unconcat(target: usize, suffix: usize) -> Option<usize> {
    let digits = if suffix == 0 { 1 } else { suffix.ilog10() + 1 };
    let pow = 10_usize.pow(digits);
    (target % pow == suffix).then_some(target / pow)
}

/// Whether `operands`, combined left to right with `+`, `*` and (if
/// `WITH_CONCAT`) `||`, can produce `target`.
///
/// Works backwards from the last operand, undoing each operator. Each undo
/// only applies in specific cases (`*` needs exact division, `||` needs
/// matching trailing digits), so most branches die immediately and the
/// search usually follows a single path, unlike the 2^n or 3^n forward
/// search.
fn can_solve<const WITH_CONCAT: bool>(target: usize, operands: &[usize]) -> bool {
    let Some((&last, rest)) = operands.split_last() else {
        return false;
    };
    if rest.is_empty() {
        return target == last;
    }

    (last != 0 && target.is_multiple_of(last) && can_solve::<WITH_CONCAT>(target / last, rest))
        || (WITH_CONCAT
            && unconcat(target, last).is_some_and(|prefix| can_solve::<WITH_CONCAT>(prefix, rest)))
        || (target >= last && can_solve::<WITH_CONCAT>(target - last, rest))
}

/// Total of the calibrations solvable with `+` and `*`.
fn part1(input: &[Calibration]) -> usize {
    input
        .iter()
        .filter(|calibration| can_solve::<false>(calibration.value, &calibration.equation))
        .map(|calibration| calibration.value)
        .sum()
}

/// Total of the calibrations solvable with `+`, `*` and `||`.
fn part2(input: &[Calibration]) -> usize {
    input
        .iter()
        .filter(|calibration| can_solve::<true>(calibration.value, &calibration.equation))
        .map(|calibration| calibration.value)
        .sum()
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
    fn test_unconcat() {
        assert_eq!(unconcat(156, 6), Some(15));
        assert_eq!(unconcat(1234, 34), Some(12));
        assert_eq!(unconcat(50, 0), Some(5));
        assert_eq!(unconcat(0, 0), Some(0));
        assert_eq!(unconcat(1234, 3), None);
        assert_eq!(unconcat(34, 1234), None);
    }

    #[test]
    fn test_can_solve() {
        // Examples from the puzzle: which lines each operator set can solve.
        assert!(can_solve::<false>(190, &[10, 19]));
        assert!(can_solve::<false>(3267, &[81, 40, 27]));
        assert!(!can_solve::<false>(156, &[15, 6]));
        assert!(can_solve::<true>(156, &[15, 6]));
        assert!(can_solve::<true>(7290, &[6, 8, 6, 15]));
        assert!(!can_solve::<true>(83, &[17, 5]));
        assert!(!can_solve::<true>(5, &[]));
    }
}
