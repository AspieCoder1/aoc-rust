//! Advent of Code 2024 Day 13
//!
//! Link: <https://adventofcode.com/2024/day/13>

use anyhow::{Error, Result, bail};
use std::str::FromStr;

/// Part 2's prizes are this much further away on both axes.
const PRIZE_OFFSET: i64 = 10_000_000_000_000;
/// Part 1's limit on presses of each button.
const MAX_PRESSES: i64 = 100;

pub fn main(input: &str) -> Result<(i64, i64)> {
    let input = parse_input(input)?;
    Ok((part1(&input), part2(&input)))
}

fn parse_input(input: &str) -> Result<Vec<ClawMachine>> {
    input.split("\n\n").map(ClawMachine::from_str).collect()
}

/// Tokens needed to win every winnable prize, pressing each button at most
/// 100 times.
fn part1(input: &[ClawMachine]) -> i64 {
    input
        .iter()
        .filter_map(|machine| machine.presses(machine.prize))
        .filter(|&(a, b)| a <= MAX_PRESSES && b <= MAX_PRESSES)
        .map(cost)
        .sum()
}

/// Tokens needed to win every winnable prize, with the prizes moved
/// `PRIZE_OFFSET` further away and no press limit.
fn part2(input: &[ClawMachine]) -> i64 {
    input
        .iter()
        .filter_map(|machine| machine.presses(machine.prize.map(|p| p + PRIZE_OFFSET)))
        .map(cost)
        .sum()
}

/// Token cost of pressing A `a` times (3 tokens each) and B `b` times (1
/// token each).
fn cost((a, b): (i64, i64)) -> i64 {
    3 * a + b
}

#[derive(Debug)]
struct ClawMachine {
    button_a: [i64; 2],
    button_b: [i64; 2],
    prize: [i64; 2],
}

impl ClawMachine {
    /// The presses `(a, b)` of buttons A and B that land exactly on `prize`,
    /// if a whole, non-negative solution exists.
    ///
    /// `a * A + b * B = prize` is two equations in two unknowns, so there's
    /// at most one solution, given by Cramer's rule. That makes "fewest
    /// tokens" automatic: there's nothing to choose between.
    fn presses(&self, prize: [i64; 2]) -> Option<(i64, i64)> {
        let [ax, ay] = self.button_a;
        let [bx, by] = self.button_b;
        let [px, py] = prize;

        let det = ax * by - ay * bx;
        // Parallel buttons would allow many (or no) solutions; AoC inputs
        // never have them, so such a machine is treated as unwinnable.
        if det == 0 {
            return None;
        }

        let a_numerator = px * by - py * bx;
        let b_numerator = ax * py - ay * px;
        if a_numerator % det != 0 || b_numerator % det != 0 {
            return None;
        }

        let (a, b) = (a_numerator / det, b_numerator / det);
        (a >= 0 && b >= 0).then_some((a, b))
    }
}

impl FromStr for ClawMachine {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let nums: Vec<i64> = s
            .split(|c: char| !c.is_ascii_digit())
            .filter(|token| !token.is_empty())
            .map(str::parse)
            .collect::<Result<_, _>>()?;

        let [ax, ay, bx, by, px, py] = nums[..] else {
            bail!("Claw machine should have 6 numbers: {s:?}");
        };

        Ok(Self {
            button_a: [ax, ay],
            button_b: [bx, by],
            prize: [px, py],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
Button A: X+94, Y+34
Button B: X+22, Y+67
Prize: X=8400, Y=5400

Button A: X+26, Y+66
Button B: X+67, Y+21
Prize: X=12748, Y=12176

Button A: X+17, Y+86
Button B: X+84, Y+37
Prize: X=7870, Y=6450

Button A: X+69, Y+23
Button B: X+27, Y+71
Prize: X=18641, Y=10279";

    #[test]
    fn test_parse_input() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(input.len(), 4);
    }

    #[test]
    fn test_presses() {
        let input = parse_input(EXAMPLE).unwrap();

        // From the puzzle: the first machine is won with 80 A and 40 B
        // presses, and the second can't be won.
        assert_eq!(input[0].presses(input[0].prize), Some((80, 40)));
        assert_eq!(input[1].presses(input[1].prize), None);
    }

    #[test]
    fn test_parse_input_rejects_missing_numbers() {
        assert!(parse_input("Button A: X+94, Y+34\nButton B: X+22").is_err());
    }

    #[test]
    fn test_part1() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part1(&input), 480);
    }

    #[test]
    fn test_part2() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part2(&input), 875318608908);
    }
}
