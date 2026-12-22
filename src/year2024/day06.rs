//! Advent of Code 2024 Day 6
//!
//! Link: <https://adventofcode.com/2024/day/6>

use crate::utils::grid::Grid;
use anyhow::{Context, Result};
use std::str::FromStr;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let grid = Grid::<char>::from_str(input)?;
    let lab = Lab::new(&grid)?;

    Ok((part1(&lab), part2(&lab)))
}

/// Directions are numbered clockwise from up, so turning right is `+ 1`.
const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;

fn turn_right(dir: usize) -> usize {
    (dir + 1) % 4
}

/// The guard's map, with cells referred to by index (`y * width + x`).
struct Lab {
    width: usize,
    height: usize,
    walls: Vec<bool>,
    start: usize,
    /// For each `cell * 4 + dir`: where the guard stops walking straight from
    /// `cell` in `dir`, in front of the next wall, or `None` if it walks off
    /// the map first.
    jumps: Vec<Option<usize>>,
}

impl Lab {
    fn new(grid: &Grid<char>) -> Result<Self> {
        let (width, height) = (grid.width, grid.height);
        let walls: Vec<bool> = grid.g.iter().map(|&c| c == '#').collect();
        let start = grid.g.iter().position(|&c| c == '^').context("Guard not found")?;

        let mut jumps = vec![None; walls.len() * 4];
        let cell = |x: usize, y: usize| y * width + x;
        // Sweep each column and row towards the walls: `stop` is where a
        // guard heading that way would currently end up.
        for x in 0..width {
            let mut stop = None;
            for y in 0..height {
                if walls[cell(x, y)] {
                    stop = (y + 1 < height).then(|| cell(x, y + 1));
                } else {
                    jumps[cell(x, y) * 4 + UP] = stop;
                }
            }
            let mut stop = None;
            for y in (0..height).rev() {
                if walls[cell(x, y)] {
                    stop = y.checked_sub(1).map(|y| cell(x, y));
                } else {
                    jumps[cell(x, y) * 4 + DOWN] = stop;
                }
            }
        }
        for y in 0..height {
            let mut stop = None;
            for x in 0..width {
                if walls[cell(x, y)] {
                    stop = (x + 1 < width).then(|| cell(x + 1, y));
                } else {
                    jumps[cell(x, y) * 4 + LEFT] = stop;
                }
            }
            let mut stop = None;
            for x in (0..width).rev() {
                if walls[cell(x, y)] {
                    stop = x.checked_sub(1).map(|x| cell(x, y));
                } else {
                    jumps[cell(x, y) * 4 + RIGHT] = stop;
                }
            }
        }

        Ok(Self {
            width,
            height,
            walls,
            start,
            jumps,
        })
    }

    /// The cell one step from `cell` in `dir`, or `None` off the map.
    fn step(&self, cell: usize, dir: usize) -> Option<usize> {
        let (x, y) = (cell % self.width, cell / self.width);
        match dir {
            UP => (y > 0).then(|| cell - self.width),
            RIGHT => (x + 1 < self.width).then(|| cell + 1),
            DOWN => (y + 1 < self.height).then(|| cell + self.width),
            LEFT => (x > 0).then(|| cell - 1),
            _ => unreachable!("there are only four directions"),
        }
    }

    /// Walks the original path, returning each cell the guard visits after
    /// the start, the first time it reaches it, along with the state
    /// `(cell, dir)` it steps onto that cell from.
    fn first_visits(&self) -> Vec<FirstVisit> {
        let mut visited = vec![false; self.walls.len()];
        visited[self.start] = true;
        let mut visits = Vec::new();
        let (mut cell, mut dir) = (self.start, UP);

        while let Some(next) = self.step(cell, dir) {
            if self.walls[next] {
                dir = turn_right(dir);
                continue;
            }
            if !visited[next] {
                visited[next] = true;
                visits.push(FirstVisit {
                    cell: next,
                    from: cell,
                    dir,
                });
            }
            cell = next;
        }

        visits
    }

    /// Whether the guard, walking from `cell` facing `dir` with an extra
    /// wall at `obstacle`, ends up in a loop rather than leaving the map.
    ///
    /// The guard jumps straight to each stop using `jumps`, only shortening
    /// a jump when `obstacle` is in the way. Only the states at stops are
    /// recorded: a loop must repeat one of them.
    fn loops_with(&self, mut cell: usize, mut dir: usize, obstacle: usize, seen: &mut Seen) -> bool {
        seen.clear();
        loop {
            let stop = match self.obstacle_distance(cell, dir, obstacle) {
                // The obstacle is ahead and comes before (or replaces) the
                // stop in front of the next wall.
                Some(dist) if self.jumps[cell * 4 + dir].is_none_or(|stop| dist <= self.distance(cell, stop)) => {
                    self.step(obstacle, turn_right(turn_right(dir)))
                        .expect("the cell before the obstacle is on the map")
                }
                _ => match self.jumps[cell * 4 + dir] {
                    Some(stop) => stop,
                    None => return false,
                },
            };

            if !seen.insert(stop * 4 + dir) {
                return true;
            }
            cell = stop;
            dir = turn_right(dir);
        }
    }

    /// How many steps ahead `obstacle` is from `cell` facing `dir`, if it's
    /// on that line at all.
    fn obstacle_distance(&self, cell: usize, dir: usize, obstacle: usize) -> Option<usize> {
        let (x, y) = (cell % self.width, cell / self.width);
        let (ox, oy) = (obstacle % self.width, obstacle / self.width);
        match dir {
            UP => (ox == x && oy < y).then(|| y - oy),
            DOWN => (ox == x && oy > y).then(|| oy - y),
            LEFT => (oy == y && ox < x).then(|| x - ox),
            RIGHT => (oy == y && ox > x).then(|| ox - x),
            _ => unreachable!("there are only four directions"),
        }
    }

    /// Steps between two cells on the same row or column.
    fn distance(&self, a: usize, b: usize) -> usize {
        let (ax, ay) = (a % self.width, a / self.width);
        let (bx, by) = (b % self.width, b / self.width);
        ax.abs_diff(bx) + ay.abs_diff(by)
    }
}

/// The first time the guard reaches `cell`, stepping onto it from `from`
/// while facing `dir`.
struct FirstVisit {
    cell: usize,
    from: usize,
    dir: usize,
}

/// A set of `cell * 4 + dir` states that clears in constant time: a state is
/// in the set if its stamp matches the current generation.
struct Seen {
    stamps: Vec<u32>,
    generation: u32,
}

impl Seen {
    fn new(states: usize) -> Self {
        Self {
            stamps: vec![0; states],
            generation: 0,
        }
    }

    fn clear(&mut self) {
        self.generation += 1;
    }

    /// Adds `state`, returning `false` if it was already in the set.
    fn insert(&mut self, state: usize) -> bool {
        let new = self.stamps[state] != self.generation;
        self.stamps[state] = self.generation;
        new
    }
}

/// Number of distinct positions the guard visits before leaving the map.
fn part1(lab: &Lab) -> usize {
    lab.first_visits().len() + 1 // plus the starting position
}

/// Number of positions where a single new obstruction would trap the guard
/// in a loop.
///
/// Only cells on the original path can matter, since an obstruction anywhere
/// else is never reached. And the path up to an obstruction is unchanged by
/// it, so each check starts from the state just before the guard first
/// reaches that cell, rather than from the start.
fn part2(lab: &Lab) -> usize {
    let mut seen = Seen::new(lab.walls.len() * 4);
    lab.first_visits()
        .iter()
        .filter(|visit| lab.loops_with(visit.from, visit.dir, visit.cell, &mut seen))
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

    fn lab() -> Lab {
        Lab::new(&Grid::<char>::from_str(EXAMPLE).unwrap()).unwrap()
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&lab()), 41);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&lab()), 6);
    }

    /// Reference loop check: step one cell at a time from the start.
    fn loops_step_by_step(lab: &Lab, obstacle: usize) -> bool {
        let mut seen = vec![false; lab.walls.len() * 4];
        let (mut cell, mut dir) = (lab.start, UP);
        loop {
            if std::mem::replace(&mut seen[cell * 4 + dir], true) {
                return true;
            }
            match lab.step(cell, dir) {
                None => return false,
                Some(next) if lab.walls[next] || next == obstacle => dir = turn_right(dir),
                Some(next) => cell = next,
            }
        }
    }

    #[test]
    fn test_loops_with_matches_step_by_step() {
        let lab = lab();
        let mut seen = Seen::new(lab.walls.len() * 4);
        for visit in lab.first_visits() {
            assert_eq!(
                lab.loops_with(visit.from, visit.dir, visit.cell, &mut seen),
                loops_step_by_step(&lab, visit.cell),
                "obstacle at cell {}",
                visit.cell
            );
        }
    }

    #[test]
    fn test_jumps() {
        let lab = lab();
        let cell = |x: usize, y: usize| y * lab.width + x;

        // From the guard's start (4, 6), up stops below the wall at (4, 0).
        assert_eq!(lab.start, cell(4, 6));
        assert_eq!(lab.jumps[lab.start * 4 + UP], Some(cell(4, 1)));
        // Right along row 6 walks off the map.
        assert_eq!(lab.jumps[lab.start * 4 + RIGHT], None);
    }

    #[test]
    fn test_missing_guard_is_an_error() {
        let grid = Grid::<char>::from_str("..#\n...").unwrap();
        assert!(Lab::new(&grid).is_err());
    }
}
