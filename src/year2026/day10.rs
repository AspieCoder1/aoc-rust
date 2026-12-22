//! Advent of Code 2026 Day 10
//!
//! Link: <https://adventofcode.com/2026/day/10>

use crate::utils::grid::Grid;
use crate::utils::point::Point;
use anyhow::{Context, Result, ensure};
use rustc_hash::FxHashMap;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};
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
            let robots = grid.g.iter().filter(|&&c| c == '@').count();
            ensure!(
                robots <= MAX_ROBOTS,
                "Grid {i} has {robots} robots, more than the {MAX_ROBOTS} supported"
            );
            ensure!(
                grid.g.len() <= usize::from(u16::MAX),
                "Grid {i} is too large for u16 cell indices"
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

/// Most robots a single grid may contain, so a search state fits in a
/// fixed-size array instead of a heap allocation.
const MAX_ROBOTS: usize = 16;

/// Each robot's cell index (`y * width + x`). Only the first `robot_count`
/// entries are used; the rest stay zero.
type Robots = [u16; MAX_ROBOTS];

/// An open-set entry for the A* search, ordered by its scores alone: lowest
/// `f` first, then highest `g`, since among equally promising states the
/// deepest is closest to the goal. Leaving the robots out of the ordering
/// avoids comparing whole arrays on every tie.
struct Entry {
    f_score: usize,
    g_score: usize,
    robots: Robots,
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        // BinaryHeap is a max-heap, so the lower f_score must compare greater.
        other
            .f_score
            .cmp(&self.f_score)
            .then_with(|| self.g_score.cmp(&other.g_score))
    }
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Entry {}

/// Product of each grid's fewest broadcast instructions needed to move
/// every robot onto a shelter.
fn part2(input: &Input) -> usize {
    input.iter().map(a_star).product()
}

/// Shortest number of broadcast instructions needed to move every robot
/// onto a shelter, found via A* search over the joint positions of all
/// robots.
///
/// Each robot is walled into its own compartment with its own shelter, so
/// robots never meet and no collision check is needed.
fn a_star(grid: &Grid<char>) -> usize {
    let cell = |p: Point| (p.y as usize * grid.width + p.x as usize) as u16;
    let to_robots = |cells: &mut dyn Iterator<Item = u16>| {
        let mut robots = [0; MAX_ROBOTS];
        for (slot, c) in robots.iter_mut().zip(cells) {
            *slot = c;
        }
        robots
    };

    let shelters: Vec<Point> = grid.all_positions(|&c| c == 'S').collect();
    let dist: Vec<u16> = dist_to_nearest_shelter(grid, &shelters)
        .g
        .iter()
        .map(|&d| u16::try_from(d).unwrap_or(u16::MAX))
        .collect();
    let moves = move_table(grid);

    let robot_count = grid.all_positions(|&c| c == '@').count();
    let start = to_robots(&mut grid.all_positions(|&c| c == '@').map(cell));
    let goal = to_robots(&mut shelters.iter().map(|&p| cell(p)));

    // Admissible heuristic: the slowest robot's distance to its nearest
    // shelter, since the group isn't done until every robot has arrived.
    let heuristic = |robots: &Robots| {
        robots[..robot_count]
            .iter()
            .map(|&c| usize::from(dist[usize::from(c)]))
            .max()
            .unwrap_or(0)
    };

    let mut g_score: FxHashMap<Robots, usize> = FxHashMap::default();
    g_score.insert(start, 0);
    let mut open_set = BinaryHeap::from([Entry {
        f_score: heuristic(&start),
        g_score: 0,
        robots: start,
    }]);

    while let Some(Entry {
        g_score: g, robots, ..
    }) = open_set.pop()
    {
        if robots == goal {
            return g;
        }
        if g_score[&robots] < g {
            continue;
        }

        // Up, down, left and right, in move_table's order.
        for dir in [0, 1, 2, 3] {
            let mut next = robots;
            for c in &mut next[..robot_count] {
                *c = moves[usize::from(*c)][dir];
            }

            let next_g = g + 1;
            let best = g_score.entry(next).or_insert(usize::MAX);
            if next_g < *best {
                *best = next_g;
                open_set.push(Entry {
                    f_score: next_g + heuristic(&next),
                    g_score: next_g,
                    robots: next,
                });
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
