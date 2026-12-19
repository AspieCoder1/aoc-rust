//! Advent of Code 2024 Day 21
//!
//! Link: <https://adventofcode.com/2024/day/21>

use crate::utils::grid::Grid;
use crate::utils::point::Point;
use anyhow::{Context, Result};
use rustc_hash::FxHashMap;
use std::str::FromStr;

/// The keypad on the door. The space is the gap, which no arm may pass over.
const NUMERIC_KEYPAD: &str = "789\n456\n123\n 0A";
/// The keypad used to control a robot. The space is the gap.
const DIRECTIONAL_KEYPAD: &str = " ^A\n<v>";

/// Number of robots typing on directional keypads in part 1.
const PART1_ROBOTS: usize = 2;
/// Number of robots typing on directional keypads in part 2.
const PART2_ROBOTS: usize = 25;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let codes = parse_input(input)?;
    let mut solver = Solver::new();

    Ok((
        solver.total_complexity(&codes, PART1_ROBOTS),
        solver.total_complexity(&codes, PART2_ROBOTS),
    ))
}

/// Parses each code along with its numeric part.
fn parse_input(input: &str) -> Result<Vec<(&str, usize)>> {
    input
        .lines()
        .map(|code| {
            let number = code
                .strip_suffix('A')
                .and_then(|digits| digits.parse().ok())
                .with_context(|| format!("Invalid code {code:?}"))?;
            Ok((code, number))
        })
        .collect()
}

#[derive(Clone, Copy)]
enum Keypad {
    Numeric,
    Directional,
}

/// Works out the fewest presses for codes, sharing one cache between them all.
struct Solver {
    numeric: Grid<char>,
    directional: Grid<char>,
    /// Maps (from, to, robots) to the cost of that move.
    ///
    /// The keypad isn't needed in the key: the only button on both is `A`, and
    /// pressing it again costs the same on either.
    cache: FxHashMap<(char, char, usize), usize>,
}

impl Solver {
    fn new() -> Self {
        Self {
            numeric: Grid::from_str(NUMERIC_KEYPAD).expect("keypad should be valid"),
            directional: Grid::from_str(DIRECTIONAL_KEYPAD).expect("keypad should be valid"),
            cache: FxHashMap::default(),
        }
    }

    /// Adds up the complexities of `codes`: each code's fewest button presses
    /// multiplied by its numeric part.
    fn total_complexity(&mut self, codes: &[(&str, usize)], robots: usize) -> usize {
        codes
            .iter()
            .map(|&(code, number)| number * self.fewest_presses(Keypad::Numeric, code, robots))
            .sum()
    }

    /// Returns the fewest buttons you must press for `keys` to be typed on
    /// `keypad`, with `robots` robots typing on directional keypads in between.
    ///
    /// Every arm nearer to you is back on `A` after each press, so the cost of
    /// each move is independent of the others.
    fn fewest_presses(&mut self, keypad: Keypad, keys: &str, robots: usize) -> usize {
        let mut total = 0;
        let mut from = 'A';

        for to in keys.chars() {
            total += self.move_cost(keypad, from, to, robots);
            from = to;
        }

        total
    }

    /// Returns the fewest buttons you must press to move an arm between two
    /// buttons on `keypad` and press the second one.
    fn move_cost(&mut self, keypad: Keypad, from: char, to: char, robots: usize) -> usize {
        if let Some(&cost) = self.cache.get(&(from, to, robots)) {
            return cost;
        }

        let grid = match keypad {
            Keypad::Numeric => &self.numeric,
            Keypad::Directional => &self.directional,
        };
        let cost = paths(grid, from, to)
            .into_iter()
            .map(|path| {
                let presses = path + "A";
                if robots == 0 {
                    presses.len()
                } else {
                    self.fewest_presses(Keypad::Directional, &presses, robots - 1)
                }
            })
            .min()
            .expect("there should always be a path");

        self.cache.insert((from, to, robots), cost);
        cost
    }
}

/// Returns the paths worth trying between two buttons, as sequences of `^`,
/// `v`, `<` and `>`. There are at most two: all the horizontal moves first, or
/// all the vertical moves first. Neither may pass over the gap.
fn paths(keypad: &Grid<char>, from: char, to: char) -> Vec<String> {
    let find = |button: char| {
        keypad
            .find_pos(|&c| c == button)
            .expect("button should be on the keypad")
    };
    let (start, end) = (find(from), find(to));
    let delta = end - start;

    let horizontal = if delta.x < 0 { "<" } else { ">" }.repeat(delta.x.unsigned_abs() as usize);
    let vertical = if delta.y < 0 { "^" } else { "v" }.repeat(delta.y.unsigned_abs() as usize);

    // A straight line has no corner, so both orders are the same path
    if delta.x == 0 || delta.y == 0 {
        return vec![horizontal + &vertical];
    }

    let mut paths = Vec::new();
    if keypad[Point::new(end.x, start.y)] != ' ' {
        paths.push(format!("{horizontal}{vertical}"));
    }
    if keypad[Point::new(start.x, end.y)] != ' ' {
        paths.push(format!("{vertical}{horizontal}"));
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    const EXAMPLE: &str = "\
029A
980A
179A
456A
379A";

    #[test]
    fn test_parse_input() {
        let codes = parse_input(EXAMPLE).unwrap();
        assert_eq!(codes.len(), 5);
        assert_eq!(codes[0], ("029A", 29));
        assert_eq!(codes[1], ("980A", 980));
    }

    #[test]
    fn test_parse_invalid_code() {
        assert!(parse_input("029").is_err());
        assert!(parse_input("02xA").is_err());
    }

    fn check_paths(keypad: &str, from: char, to: char, expected: &[&str]) {
        let keypad = Grid::from_str(keypad).unwrap();
        let mut actual = paths(&keypad, from, to);
        actual.sort();
        assert_eq!(actual, expected, "paths from {from} to {to}");
    }

    #[test]
    fn test_paths() {
        check_paths(NUMERIC_KEYPAD, '2', '9', &[">^^", "^^>"]);
        // Straight lines and staying put have only one path.
        check_paths(NUMERIC_KEYPAD, '3', '9', &["^^"]);
        check_paths(NUMERIC_KEYPAD, '5', '5', &[""]);
    }

    #[test]
    fn test_paths_avoid_gap() {
        check_paths(NUMERIC_KEYPAD, 'A', '1', &["^<<"]);
        check_paths(NUMERIC_KEYPAD, '7', '0', &[">vvv"]);
        check_paths(DIRECTIONAL_KEYPAD, 'A', '<', &["v<<"]);
        check_paths(DIRECTIONAL_KEYPAD, '<', '^', &[">^"]);
    }

    #[test]
    fn test_fewest_presses_per_robot() {
        for (robots, expected) in [(0, 12), (1, 28), (2, 68)] {
            let presses = Solver::new().fewest_presses(Keypad::Numeric, "029A", robots);
            assert_eq!(presses, expected, "029A with {robots} robots");
        }
    }

    #[test]
    fn test_fewest_presses() {
        let mut solver = Solver::new();
        for (code, expected) in EXAMPLE.lines().zip([68, 60, 68, 64, 64]) {
            let presses = solver.fewest_presses(Keypad::Numeric, code, PART1_ROBOTS);
            assert_eq!(presses, expected, "{code}");
        }
    }

    #[test]
    fn test_part1() {
        let codes = parse_input(EXAMPLE).unwrap();
        assert_eq!(Solver::new().total_complexity(&codes, PART1_ROBOTS), 126384);
    }
}
