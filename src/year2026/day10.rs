//! Advent of Code 2026 Day 10
//! Link: <https://adventofcode.com/2026/day/10>
//!

use crate::utils::grid::Grid;
use crate::utils::point::Point;
use anyhow::{Context, Result};
use rustc_hash::FxHashMap;
use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, VecDeque};
use std::rc::Rc;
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
        .map(|(i, s)| Grid::from_str(s).with_context(|| format!("Failed to parse grid {i}")))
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

#[derive(Eq, PartialEq)]
struct State {
    positions: Rc<[Point]>,
    f_score: usize,
    g_score: usize,
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        self.f_score
            .cmp(&other.f_score)
            .then_with(|| self.g_score.cmp(&other.g_score))
            .then_with(|| self.positions.cmp(&other.positions))
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// We now need to find the shortest distance using broadcast mode where each robot moves using the same instruction
/// Can implement this using A* search. We use the heuristic h(x) where h(x) is the maximum BFS distances of a robot to a shelter.
fn part2(input: &Input) -> usize {
    input.iter().map(a_star).product()
}

/// Shortest number of broadcast instructions needed to move every robot
/// onto a shelter, found via A* search over the joint positions of all
/// robots.
fn a_star(grid: &Grid<char>) -> usize {
    let shelters = grid.all_positions(|&c| c == 'S').collect::<Rc<[Point]>>();
    let dist_to_nearest_shelter = dist_to_nearest_shelter(grid, &shelters);

    let starts: Rc<[Point]> = grid.all_positions(|&c| c == '@').collect();
    let mut open_set: BinaryHeap<Reverse<State>> = BinaryHeap::new();
    let mut g_score: FxHashMap<Rc<[Point]>, usize> = FxHashMap::default();

    g_score.insert(starts.clone(), 0);
    open_set.push(Reverse(State {
        positions: starts.clone(),
        f_score: heuristic(&dist_to_nearest_shelter, &starts),
        g_score: 0,
    }));

    while let Some(Reverse(current)) = open_set.pop() {
        if current.positions == shelters {
            return current.g_score;
        }

        if g_score.get(&current.positions).unwrap() < &current.g_score {
            continue;
        }

        for dir in [Point::UP, Point::DOWN, Point::LEFT, Point::RIGHT] {
            let tentative_g_score = current.g_score + 1;
            let new_pos = current
                .positions
                .iter()
                .map(|&p| {
                    let next_pos = p + dir;
                    if !grid.in_bounds(next_pos) || grid[next_pos] == '#' {
                        return p;
                    }
                    next_pos
                })
                .collect::<Rc<[Point]>>();

            if tentative_g_score < *g_score.get(&new_pos).unwrap_or(&usize::MAX) {
                g_score.insert(new_pos.clone(), tentative_g_score);
                let f_score = tentative_g_score + heuristic(&dist_to_nearest_shelter, &new_pos);

                open_set.push(Reverse(State {
                    positions: new_pos,
                    f_score,
                    g_score: tentative_g_score,
                }));
            }
        }
    }
    0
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
        for next in grid.cardinal_neighbors(pos) {
            if grid[next] != '#' && dist[next] == usize::MAX {
                dist[next] = d + 1;
                queue.push_back(next);
            }
        }
    }

    dist
}

/// Admissible A* heuristic: the slowest robot's distance to its nearest
/// shelter, since the group isn't done until every robot has arrived.
fn heuristic(dist_to_nearest_shelter: &Grid<usize>, positions: &[Point]) -> usize {
    positions
        .iter()
        .map(|&p| dist_to_nearest_shelter[p])
        .max()
        .unwrap_or(usize::MAX)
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
