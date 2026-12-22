//! Advent of Code 2026 Day 10
//!
//! Link: <https://adventofcode.com/2026/day/10>

use crate::utils::grid::Grid;
use crate::utils::point::Point;
use anyhow::{Context, Result, ensure};
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use std::collections::VecDeque;
use std::str::FromStr;

type Input = Vec<Grid<char>>;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let input = parse_input(input)?;

    Ok((part1(&input), part2(&input)))
}

fn parse_input(input: &str) -> Result<Input> {
    input
        .split("\n\n")
        .enumerate()
        .map(|(i, s)| {
            let grid =
                Grid::from_str(s).with_context(|| format!("Failed to parse grid {i}"))?;
            ensure!(
                grid.g.len() <= usize::from(u16::MAX),
                "Grid {i} is too large for u16 cell indices"
            );
            let robots = grid.g.iter().filter(|&&c| c == '@').count();
            let bits = robots * bits_per_cell(&grid) as usize;
            ensure!(
                bits <= State::BITS as usize,
                "Grid {i}'s {robots} robots need {bits} bits, more than a {}-bit state",
                State::BITS
            );
            Ok(grid)
        })
        .collect()
}

/// Product of each grid's total shortest-path distance from every start
/// to its shelter.
fn part1(input: &Input) -> usize {
    input
        .iter()
        .map(|grid| {
            let shelters: Vec<Point> = grid.all_positions(|&c| c == 'S').collect();
            let dist = dist_to_nearest_shelter(grid, &shelters);
            grid.all_positions(|&c| c == '@')
                .map(|start| dist[start])
                .sum::<usize>()
        })
        .product()
}

/// A search state: every robot's cell index (`y * width + x`), packed
/// side by side into one integer with `bits_per_cell` bits each, so states
/// hash and compare as a single number.
type State = u128;

/// Bits needed to store any cell index of `grid`.
fn bits_per_cell(grid: &Grid<char>) -> u32 {
    (usize::BITS - (grid.g.len() - 1).leading_zeros()).max(1)
}

/// The A* open set as buckets indexed by `f` score.
///
/// Moves cost 1 and the heuristic is consistent, so `f` never decreases
/// along a path and only a small range of values ever occurs: popping from
/// the lowest non-empty bucket is O(1) instead of a heap's O(log n). Each
/// bucket is a stack, so among equally promising states the most recently
/// pushed, and so usually the deepest, is expanded first.
struct BucketQueue {
    buckets: Vec<Vec<(usize, State)>>,
    lowest: usize,
}

impl BucketQueue {
    fn new() -> Self {
        Self {
            buckets: Vec::new(),
            lowest: 0,
        }
    }

    fn push(&mut self, f_score: usize, g_score: usize, state: State) {
        if f_score >= self.buckets.len() {
            self.buckets.resize_with(f_score + 1, Vec::new);
        }
        self.buckets[f_score].push((g_score, state));
        self.lowest = self.lowest.min(f_score);
    }

    /// The `(g_score, state)` with the lowest `f` score.
    fn pop(&mut self) -> Option<(usize, State)> {
        while let Some(bucket) = self.buckets.get_mut(self.lowest) {
            if let Some(entry) = bucket.pop() {
                return Some(entry);
            }
            self.lowest += 1;
        }
        None
    }
}

/// Product of each grid's fewest broadcast instructions needed to move
/// every robot onto a shelter, with the grids searched in parallel.
fn part2(input: &Input) -> usize {
    input.par_iter().map(a_star).product()
}

/// Shortest number of broadcast instructions needed to move every robot
/// onto a shelter, found via A* search over the joint positions of all
/// robots.
///
/// Each robot is walled into its own compartment with its own shelter, so
/// robots never meet and no collision check is needed.
fn a_star(grid: &Grid<char>) -> usize {
    let cell = |p: Point| p.y as usize * grid.width + p.x as usize;
    let bits = bits_per_cell(grid);
    let mask: State = (1 << bits) - 1;
    let robot = |state: State, i: usize| ((state >> (i as u32 * bits)) & mask) as usize;
    let pack = |cells: &mut dyn Iterator<Item = usize>| {
        cells
            .enumerate()
            .fold(0, |state, (i, c)| state | (c as State) << (i as u32 * bits))
    };

    let shelters: Vec<Point> = grid.all_positions(|&c| c == 'S').collect();
    let dist = dist_to_nearest_shelter(grid, &shelters);
    let moves = move_table(grid);

    let robot_count = grid.all_positions(|&c| c == '@').count();
    let start = pack(&mut grid.all_positions(|&c| c == '@').map(cell));
    let goal = pack(&mut shelters.iter().map(|&p| cell(p)));

    // Admissible heuristic: the slowest robot's distance to its nearest
    // shelter, since the group isn't done until every robot has arrived.
    // `None` if a robot can't reach any shelter, so the state is a dead end.
    let heuristic = |state: State| {
        (0..robot_count)
            .map(|i| Some(dist.g[robot(state, i)]).filter(|&d| d != usize::MAX))
            .try_fold(0, |worst, d| Some(worst.max(d?)))
    };

    let mut g_score: FxHashMap<State, usize> = FxHashMap::default();
    g_score.insert(start, 0);
    let mut open_set = BucketQueue::new();
    if let Some(h) = heuristic(start) {
        open_set.push(h, 0, start);
    }

    while let Some((g, state)) = open_set.pop() {
        if state == goal {
            return g;
        }
        if g_score[&state] < g {
            continue;
        }

        // Up, down, left and right, in move_table's order.
        for dir in [0, 1, 2, 3] {
            let next = pack(&mut (0..robot_count).map(|i| usize::from(moves[robot(state, i)][dir])));

            let next_g = g + 1;
            let best = g_score.entry(next).or_insert(usize::MAX);
            if next_g < *best
                && let Some(h) = heuristic(next)
            {
                *best = next_g;
                open_set.push(next_g + h, next_g, next);
            }
        }
    }
    0
}

/// For every cell index, where a robot there ends up after moving up, down,
/// left or right: the neighbouring cell, or the same cell if a wall or the
/// grid's edge is in the way.
fn move_table(grid: &Grid<char>) -> Vec<[u16; 4]> {
    let cell = |p: Point| (p.y as usize * grid.width + p.x as usize) as u16;
    (0..grid.g.len())
        .map(|i| {
            let p = Point::new((i % grid.width) as i32, (i / grid.width) as i32);
            [Point::UP, Point::DOWN, Point::LEFT, Point::RIGHT].map(|dir| {
                let next = p + dir;
                if grid.in_bounds(next) && grid[next] != '#' {
                    cell(next)
                } else {
                    cell(p)
                }
            })
        })
        .collect()
}

/// Distance from every cell to its nearest shelter, computed in a single BFS
/// seeded from all shelters at once rather than one BFS per shelter.
fn dist_to_nearest_shelter(grid: &Grid<char>, shelters: &[Point]) -> Grid<usize> {
    let mut dist = Grid::new(usize::MAX, grid.width, grid.height);
    let mut queue = VecDeque::new();

    for &shelter in shelters {
        dist[shelter] = 0;
        queue.push_back(shelter);
    }

    while let Some(pos) = queue.pop_front() {
        let d = dist[pos];
        for next in grid.cardinal_neighbours(pos) {
            if grid[next] != '#' && dist[next] == usize::MAX {
                dist[next] = d + 1;
                queue.push_back(next);
            }
        }
    }

    dist
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn test_parse_input() {
        let input = parse_input(EXAMPLE).unwrap();

        assert_eq!(input.len(), 3);
        assert_eq!((input[0].width, input[0].height), (19, 7));
        assert_eq!((input[1].width, input[1].height), (25, 7));
        assert_eq!((input[2].width, input[2].height), (25, 9));
    }

    #[test]
    fn test_parse_input_reports_which_grid_failed() {
        let malformed = "#.#\n#.#\n\n###\n#.#\n##";

        let err = parse_input(malformed).unwrap_err();

        assert_eq!(err.to_string(), "Failed to parse grid 1");
    }

    #[test]
    fn test_parse_input_rejects_states_too_large_to_pack() {
        // 40 robots in 40 cells need 6 bits each: 240 bits, more than 128.
        let err = parse_input(&"@".repeat(40)).unwrap_err();

        assert!(err.to_string().contains("need 240 bits"), "{err}");
    }

    #[test]
    fn test_part1() {
        let input = parse_input(EXAMPLE).unwrap();

        assert_eq!(part1(&input), 48384);
    }

    #[test]
    fn test_part2() {
        let input = parse_input(EXAMPLE).unwrap();

        assert_eq!(part2(&input), 11424);
    }
}
