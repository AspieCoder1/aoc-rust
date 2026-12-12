//! Advent of Code 2026 Day 3
//! Link: <https://adventofcode.com/2026/day/3>
//!

use crate::utils::grid::Grid;
use crate::utils::point::Point;
use anyhow::Result;
use rayon::prelude::*;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let grid: Grid<char> = input.parse()?;

    Ok((part1(&grid), part2(&grid)))
}

fn trees(grid: &Grid<char>) -> Vec<Point> {
    grid.all_positions(|&c| c == '#').collect()
}

/// Counts axis-aligned squares with all four corners on a `#`.
///
/// Axis-aligned squares always have their top edge within a single row, so
/// only pairing columns that share a row (rather than all O(T^2) tree
/// pairs) is enough to find every square.
fn part1(grid: &Grid<char>) -> usize {
    let mut rows: Vec<Vec<i32>> = vec![Vec::new(); grid.height];
    for p in trees(grid) {
        rows[p.y as usize].push(p.x);
    }

    rows.par_iter()
        .enumerate()
        .map(|(y, cols)| {
            let y = y as i32;
            let mut count = 0;
            for (i, &c1) in cols.iter().enumerate() {
                for &c2 in &cols[i + 1..] {
                    let side = c2 - c1;
                    let bottom_left = Point::new(c1, y + side);
                    let bottom_right = Point::new(c2, y + side);
                    if is_corner_pair(grid, bottom_left, bottom_right) {
                        count += 1;
                    }
                }
            }
            count
        })
        .sum()
}

/// Counts squares of any rotation with all four corners on a `#`.
///
/// Every pair of trees is treated as one edge of a candidate square; the
/// other two corners are found by rotating the edge vector 90 degrees in
/// either direction. Each real square gets found once per edge (4 times),
/// so the running total is divided by 4 at the end.
fn part2(grid: &Grid<char>) -> usize {
    let trees = trees(grid);

    let total: usize = trees
        .par_iter()
        .enumerate()
        .map(|(i, &p)| {
            let mut count = 0;
            for &q in &trees[i + 1..] {
                let d = q - p;
                let rot_d = Point::new(-d.y, d.x);
                let (r, s) = (p + rot_d, q + rot_d);
                let (r1, s1) = (p - rot_d, q - rot_d);

                if is_corner_pair(grid, r, s) {
                    count += 1;
                }
                if is_corner_pair(grid, r1, s1) {
                    count += 1;
                }
            }
            count
        })
        .sum();

    total / 4
}

fn is_corner_pair(grid: &Grid<char>, a: Point, b: Point) -> bool {
    grid.in_bounds(a) && grid.in_bounds(b) && grid[a] == '#' && grid[b] == '#'
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_part1() {
        let cases: &[(&str, usize)] = &[
            // Single squares (one each)
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#..#\n.....\n.....\n.#..#\n.....", 1),
            (".....\n.....\n.##..\n.##..\n.....", 1),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1),
            // Two squares each
            ("#..#\n.##.\n.##.\n#..#", 2),
            ("#...#\n.....\n..#.#\n.....\n#.#.#", 2),
            (
                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
                2,
            ),
            (".##..\n.##.#\n.....\n#.##.\n..##.", 2),
            // Five squares (four small, one large)
            ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
            // Thirty squares
            ("#####\n#####\n#####\n#####\n#####", 30),
        ];

        for (input, expected) in cases {
            let grid: Grid<char> = input.parse().unwrap();
            assert_eq!(part1(&grid), *expected, "part1 failed for input: {input:?}");
        }
    }

    #[test]
    fn test_part2() {
        let cases: &[(&str, usize)] = &[
            // Rotated/axis "one square" each
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#...\n....#\n.....\n#....\n...#.", 1),
            ("..#..\n.....\n#...#\n.....\n..#..", 1),
            (
                "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
                1,
            ),
            // 3x3 lattices (axis-aligned and rotated), each 6 squares
            (
                "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
                6,
            ),
            (
                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
                6,
            ),
            // Five squares (allowing rotation)
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
            // 196 squares
            (
                "#######\n#######\n#######\n#######\n#######\n#######\n#######",
                196,
            ),
        ];

        for (input, expected) in cases {
            let grid: Grid<char> = input.parse().unwrap();
            assert_eq!(part2(&grid), *expected, "part2 failed for input: {input:?}");
        }
    }
}
