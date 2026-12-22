//! Advent of Code 2024 Day 6
//!
//! Link: <https://adventofcode.com/2024/day/6>

use crate::utils::grid::Grid;
use crate::utils::point::Point;
use anyhow::Result;
use rayon::prelude::*;
use rustc_hash::FxHashSet;
use std::str::FromStr;

pub fn main(input_data: &str) -> Result<(usize, usize)> {
    let input = Grid::<char>::from_str(input_data)?;

    Ok((part1(&input), part2(&input)))
}

/// Number of distinct positions the guard visits before leaving the map.
fn part1(input: &Grid<char>) -> usize {
    let start_pos = input.find_pos(|&c| c == '^').expect("Guard not found");
    get_visited_locations(input, start_pos).len()
}

/// Simulates the guard's path and returns all visited unique positions.
fn get_visited_locations(input: &Grid<char>, start_pos: Point) -> FxHashSet<Point> {
    let mut visited = FxHashSet::default();
    let mut curr = start_pos;
    let mut dir = Point::UP; // North

    loop {
        visited.insert(curr);
        let next = curr + dir;

        if !input.in_bounds(next) {
            break;
        }

        if input[next] == '#' {
            dir = dir.rotate_right_90();
        } else {
            curr = next;
        }
    }
    visited
}

/// Maps a cardinal direction to a 0-3 index, for a flat visited-state array.
fn direction_index(dir: Point) -> usize {
    match (dir.x, dir.y) {
        (0, -1) => 0, // Up
        (1, 0) => 1,  // Right
        (0, 1) => 2,  // Down
        (-1, 0) => 3, // Left
        _ => unreachable!("guard direction is always one of the four cardinal directions"),
    }
}

/// Checks if placing an obstacle at `extra_obstacle` causes the guard to loop.
///
/// `seen` is a flat `(position, direction)` visited-state array reused
/// across calls (one per candidate obstacle position) instead of hashing
/// `(Point, Point)` pairs into a fresh `FxHashSet` each time - the grid is a
/// small fixed domain, so direct indexing is both cheaper to allocate once
/// and cheaper to clear than hashing, mirroring the approach in day14.
fn check_does_loop(
    input: &Grid<char>,
    start_pos: Point,
    extra_obstacle: Point,
    seen: &mut [bool],
) -> bool {
    seen.fill(false);
    let mut curr = start_pos;
    let mut dir = Point::UP;

    loop {
        // If we've been at this position facing this way before, it's a loop
        let idx = (curr.y as usize * input.width + curr.x as usize) * 4 + direction_index(dir);
        if seen[idx] {
            return true;
        }
        seen[idx] = true;

        let next = curr + dir;

        if !input.in_bounds(next) {
            return false;
        }

        // Check original obstacles OR the new one we're testing
        if input[next] == '#' || next == extra_obstacle {
            dir = dir.rotate_right_90();
        } else {
            curr = next;
        }
    }
}

/// Number of positions where a single new obstruction would trap the guard
/// in a loop. Only positions on the original path are tried, since an
/// obstruction anywhere else is never reached.
fn part2(input: &Grid<char>) -> usize {
    let start_pos = input.find_pos(|&c| c == '^').expect("Guard not found");

    // Optimisation: Only test positions that the guard actually visits in Part 1.
    // An obstacle elsewhere cannot possibly affect the path.
    let original_path = get_visited_locations(input, start_pos);
    let n_states = input.width * input.height * 4;

    original_path
        .into_par_iter()
        .filter(|&pos| pos != start_pos)
        .map_init(
            || vec![false; n_states],
            |seen, pos| check_does_loop(input, start_pos, pos, seen),
        )
        .filter(|&does_loop| does_loop)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
....#.....
.........#
..........
..#.......
.......#..
..........
.#..^.....
........#.
#.........
......#...";

    #[test]
    fn test_part1() {
        let input = Grid::<char>::from_str(EXAMPLE).unwrap();
        assert_eq!(part1(&input), 41);
    }

    #[test]
    fn test_part2() {
        let input = Grid::<char>::from_str(EXAMPLE).unwrap();
        assert_eq!(part2(&input), 6);
    }
}
