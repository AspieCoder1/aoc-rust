//! Advent of Code 2026 Day 5
//!
//! Link: <https://adventofcode.com/2026/day/5>

use anyhow::Result;
use std::collections::VecDeque;
use rustc_hash::FxHashSet;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Backspace,
}

/// Converts `n` to its octal digits, read as a decimal number (e.g. `9` -> `11`,
/// since 9 in octal is "11"). Recurses on the more significant digits first
/// (`n / 8`), then appends the current least-significant digit (`n % 8`).
fn to_octal(n: usize) -> usize {
    if n == 0 {
        0
    } else {
        10 * to_octal(n / 8) + (n % 8)
    }
}

/// Appends `right`'s digits onto the end of `left` (e.g. `prepend(12, 9)` ->
/// `129`), shifting `left` left by however many digits `right` has.
fn prepend(left: usize, right: usize) -> usize {
    let digits = if right == 0 { 1 } else { usize::ilog10(right) + 1 };
    left * 10_usize.pow(digits) + right
}

/// Replaces every occurrence of digit `from` in `val` with `to`.
fn replace_digit(val: usize, from: usize, to: usize) -> usize {
    let (mut n, mut result, mut place) = (val, 0, 1);

    loop {
        let d = n % 10;
        result += (if d == from { to } else { d }) * place;
        n /= 10;
        if n == 0 {
            break;
        }
        place *= 10;
    }

    result
}

impl Button {
    pub fn press(&self, val: usize) -> usize {
        match self {
            Button::Oct => to_octal(val),
            Button::Append(n) => prepend(val, *n),
            Button::Multiply(n) => val * n,
            Button::Divide(n) => val / n,
            Button::Backspace => val / 10_usize,
            Button::Replace(from, to) => replace_digit(val, *from, *to),
        }
    }
}

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s.trim_matches(|c| c == '[' || c == ']');

        match inner {
            "bksp" => Ok(Button::Backspace),
            "oct" => Ok(Button::Oct),
            _ => {
                if let Some(digit) = inner.strip_prefix('*') {
                    Ok(Button::Multiply(digit.parse()?))
                } else if let Some(digit) = inner.strip_prefix('/') {
                    Ok(Button::Divide(digit.parse()?))
                } else if let Some((from, to)) = inner.split_once("->") {
                    Ok(Button::Replace(from.parse()?, to.parse()?))
                } else {
                    Ok(Button::Append(inner.parse()?))
                }
            }
        }
    }
}

pub fn main(input: &str) -> Result<(usize, usize)> {
    let input = parse_input(input)?;

    Ok((part1(&input), part2(&input)))
}

fn parse_input(input: &str) -> Result<Vec<Button>> {
    input.split_whitespace().map(str::parse).collect::<Result<Vec<_>, _>>()
}

/// Sum of every value reachable from 0 within at most 3 button presses.
///
/// Explored level-by-level with a (state, presses) queue so expansion stops
/// once `presses == 3`; `reachable` accumulates every state seen at any
/// level (0, 1, 2 or 3 presses), while `visited` just stops the same
/// (state, presses) pair being queued twice.
fn part1(input: &[Button]) -> usize {
    let mut reachable = FxHashSet::default();
    let mut visited = FxHashSet::default();
    let mut queue = VecDeque::new();

    reachable.insert(0);
    visited.insert((0, 0));
    queue.push_back((0, 0));

    while let Some((state, presses)) = queue.pop_front() {
        if presses == 3 {
            continue;
        }

        for button in input {
            let next_state = button.press(state);
            reachable.insert(next_state);

            if visited.insert((next_state, presses + 1)) {
                queue.push_back((next_state, presses + 1));
            }
        }
    }

    reachable.iter().sum()
}

/// Sum of every value reachable from 0 with any number of button presses,
/// where a press that would push the display past 4 digits does nothing (so
/// it's simply never explored, rather than being an error).
fn part2(input: &[Button]) -> usize {
    let mut visited = FxHashSet::default();
    let mut queue = VecDeque::new();

    visited.insert(0);
    queue.push_back(0);

    while let Some(state) = queue.pop_front() {
        for button in input {
            let next_state = button.press(state);

            let num_digits = if next_state == 0 {1} else {next_state.ilog10() + 1};

            if num_digits <= 4 && visited.insert(next_state) {
                queue.push_back(next_state);
            }
        }
    }

    visited.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_parse_input() {
        let buttons = parse_input(EXAMPLE).unwrap();
        assert_eq!(
            buttons,
            vec![
                Button::Append(9),
                Button::Multiply(9),
                Button::Divide(2),
                Button::Replace(1, 9),
                Button::Oct,
                Button::Backspace,
            ]
        );
    }

    #[test]
    fn test_part1() {
        let buttons = parse_input(EXAMPLE).unwrap();
        assert_eq!(part1(&buttons), 4268);
    }

    #[test]
    fn test_part2() {
        let buttons = parse_input(EXAMPLE).unwrap();
        assert_eq!(part2(&buttons), 35332647);
    }

    #[test]
    fn test_press_append() {
        assert_eq!(Button::Append(9).press(0), 9);
        assert_eq!(Button::Append(9).press(9), 99);
    }

    #[test]
    fn test_press_multiply() {
        assert_eq!(Button::Multiply(9).press(9), 81);
    }

    #[test]
    fn test_press_divide() {
        assert_eq!(Button::Divide(2).press(9), 4);
        assert_eq!(Button::Divide(2).press(4), 2);
    }

    #[test]
    fn test_press_replace() {
        assert_eq!(Button::Replace(1, 9).press(81), 89);
    }

    #[test]
    fn test_press_oct() {
        assert_eq!(Button::Oct.press(9), 11);
        assert_eq!(Button::Oct.press(11), 13);
    }

    #[test]
    fn test_press_backspace() {
        assert_eq!(Button::Backspace.press(81), 8);
        assert_eq!(Button::Backspace.press(9), 0);
    }
}