//! Advent of Code 2024 Day 20
//!
//! Link: <https://adventofcode.com/2024/day/20>

use crate::utils::grid::Grid;
use crate::utils::point::Point;
use anyhow::{Context, Result};
use rayon::prelude::*;
use std::str::FromStr;

/// Longest cheat allowed in part 1, in picoseconds.
const PART1_CHEAT: i32 = 2;
/// Longest cheat allowed in part 2, in picoseconds.
const PART2_CHEAT: i32 = 20;
/// Fewest picoseconds a cheat must save to be counted.
const MIN_SAVING: usize = 100;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let grid = Grid::<char>::from_str(input)?;
    let dists = track_distances(&grid)?;

    Ok((
        count_cheats(&dists, PART1_CHEAT, MIN_SAVING),
        count_cheats(&dists, PART2_CHEAT, MIN_SAVING),
    ))
}

/// Returns the distance from the start to every cell of the track. Walls are
/// `None`.
fn track_distances(grid: &Grid<char>) -> Result<Grid<Option<usize>>> {
    let start = grid
        .find_pos(|&cell| cell == 'S')
        .context("No starting position")?;

    Ok(grid.bfs(start, |_, &cell| cell != '#'))
}

/// Counts the cheats of at most `max_cheat` picoseconds that save at least
/// `min_saving` picoseconds.
///
/// Each starting cell is independent of the others, so they are checked in
/// parallel.
fn count_cheats(dists: &Grid<Option<usize>>, max_cheat: i32, min_saving: usize) -> usize {
    let track: Vec<_> = dists
        .all_positions(Option::is_some)
        .filter_map(|pos| Some((pos, dists[pos]?)))
        .collect();

    track
        .par_iter()
        .map(|&(from, dist)| count_cheats_from(dists, from, dist + min_saving, max_cheat))
        .sum()
}

/// Counts the cheats starting at `from` that end at least `min_dist` plus the
/// cost of the cheat along the track.
///
/// A cheat ignores walls, so it costs the Manhattan distance between its ends.
/// The cells in reach therefore form a diamond around `from`.
fn count_cheats_from(
    dists: &Grid<Option<usize>>,
    from: Point,
    min_dist: usize,
    max_cheat: i32,
) -> usize {
    let mut count = 0;

    for dy in -max_cheat..=max_cheat {
        let sideways = max_cheat - dy.abs();
        for dx in -sideways..=sideways {
            let to = from + Point::new(dx, dy);
            let cost = (dx.abs() + dy.abs()) as usize;

            let end = dists.get(to).copied().flatten();

            if end.is_some_and(|end| end >= min_dist + cost) {
                count += 1;
            }
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
###############
#...#...#.....#
#.#.#.#.#.###.#
#S#...#.#.#...#
#######.#.#.###
#######.#.#...#
#######.#.###.#
###..E#...#...#
###.#######.###
#...###...#...#
#.#####.#.###.#
#.#...#.#.#...#
#.#.#.#.#.#.###
#...#...#...###
###############";

    /// Checks pairs of (minimum saving, number of cheats saving at least that).
    fn check_cheats(max_cheat: i32, cases: &[(usize, usize)]) {
        let grid = Grid::from_str(EXAMPLE).unwrap();
        let dists = track_distances(&grid).unwrap();
        for &(min_saving, expected) in cases {
            let cheats = count_cheats(&dists, max_cheat, min_saving);
            assert_eq!(cheats, expected, "cheats saving at least {min_saving}");
        }
    }

    #[test]
    fn test_part1() {
        check_cheats(
            PART1_CHEAT,
            &[(2, 44), (4, 30), (12, 8), (20, 5), (64, 1), (65, 0)],
        );
    }

    #[test]
    fn test_part2() {
        check_cheats(
            PART2_CHEAT,
            &[(50, 285), (72, 29), (74, 7), (76, 3), (77, 0)],
        );
    }

    #[test]
    fn test_missing_start() {
        let grid = Grid::from_str("...\n.#.\n..E").unwrap();
        assert!(track_distances(&grid).is_err());
    }
}
