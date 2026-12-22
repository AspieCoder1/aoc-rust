//! Advent of Code 2025 Day 7
//!
//! Link: <https://adventofcode.com/2025/day/7>

use anyhow::{Result, ensure};
use rustc_hash::FxHashSet;

pub fn main(input: &str) -> Result<(u32, u64)> {
    let input = parse_input(input)?;
    let part1 = part1(&input);
    let part2 = part2(&input);

    Ok((part1, part2))
}

pub fn parse_input(input: &str) -> Result<Vec<Vec<char>>> {
    let grid: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect();
    ensure!(
        grid.first().is_some_and(|row| row.contains(&'S')),
        "The first row should contain the start 'S'"
    );
    Ok(grid)
}

/// For this implementation we can perform a simple DFS of the manifold.
pub fn part1(input: &[Vec<char>]) -> u32 {
    let start = input[0]
        .iter()
        .position(|&c| c == 'S')
        .expect("parse_input checks the first row has 'S'");
    let mut visited: FxHashSet<(usize, usize)> = FxHashSet::default();
    let mut stack: Vec<(usize, usize)> = vec![(0, start)];
    let mut acc = 0;

    while let Some((y, x)) = stack.pop() {
        if visited.contains(&(y, x)) {
            continue;
        }

        visited.insert((y, x));
        match input[y][x] {
            '.' | 'S' => {
                if y < input.len() - 1 {
                    stack.push((y + 1, x));
                }
            }
            '^' => {
                stack.extend(vec![(y, x + 1), (y, x - 1)]);
                acc += 1;
            }
            _ => unreachable!("Invalid char: {:?}", input[y][x]),
        }
    }
    acc
}

/// Part 2 can be performed using dynamic programming.
pub fn part2(input: &[Vec<char>]) -> u64 {
    let mut dp: Vec<Vec<u64>> = vec![vec![0; input[0].len()]; input.len()];
    let start = input[0]
        .iter()
        .position(|&c| c == 'S')
        .expect("parse_input checks the first row has 'S'");
    dp[0][start] = 1;
    for (y, row) in input.iter().enumerate().skip(1) {
        for x in 0..row.len() {
            if input[y - 1][x] != '^' {
                dp[y][x] = dp[y - 1][x];
            }
            if x > 0 && input[y][x - 1] == '^' {
                dp[y][x] += dp[y - 1][x - 1];
            }
            if x < row.len() - 1 && input[y][x + 1] == '^' {
                dp[y][x] += dp[y - 1][x + 1];
            }
        }
    }
    dp.last().expect("parse_input checks the grid has rows").iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
.......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";

    #[test]
    fn test_part1() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part1(&input), 21);
    }

    #[test]
    fn test_part2() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part2(&input), 40);
    }
}
