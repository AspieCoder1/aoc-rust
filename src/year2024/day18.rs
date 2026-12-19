//! Advent of Code 2024 Day 18
//!
//! Link: <https://adventofcode.com/2024/day/18>

use crate::utils::disjointset::DisjointSet;
use crate::utils::grid::Grid;
use crate::utils::point::Point;
use anyhow::{Context, Result, ensure};

/// Width and height of the memory space.
const SIZE: usize = 71;
/// Number of bytes that have fallen by the time part 1 is measured.
const BYTES: usize = 1024;

pub fn main(input: &str) -> Result<(usize, String)> {
    let points = parse_input(input)?;
    let grid = build_grid(&points, SIZE, BYTES)?;
    let part1 = shortest_path(&grid).context("No path to the exit")?;
    let blocker = first_blocking_byte(&points, SIZE)?.context("The exit is never blocked")?;

    Ok((part1, format!("{},{}", blocker.x, blocker.y)))
}

/// Parses every falling byte's position, in the order they fall.
fn parse_input(input: &str) -> Result<Vec<Point>> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (x, y) = line
                .split_once(',')
                .with_context(|| format!("Expected `x,y`, got {line:?}"))?;
            Ok(Point::new(
                x.trim()
                    .parse()
                    .with_context(|| format!("Invalid x in {line:?}"))?,
                y.trim()
                    .parse()
                    .with_context(|| format!("Invalid y in {line:?}"))?,
            ))
        })
        .collect()
}

/// Builds a `size` x `size` grid in which the first `bytes` points are
/// corrupted (`true`).
fn build_grid(points: &[Point], size: usize, bytes: usize) -> Result<Grid<bool>> {
    let mut grid = Grid::new(false, size, size);
    for &point in points.iter().take(bytes) {
        ensure!(grid.in_bounds(point), "Point out of bounds: {point:?}");
        grid[point] = true;
    }
    Ok(grid)
}

/// Returns the fewest steps from the top-left to the bottom-right corner, or
/// `None` if the exit is unreachable.
fn shortest_path(grid: &Grid<bool>) -> Option<usize> {
    let exit = Point::new(grid.width as i32 - 1, grid.height as i32 - 1);
    let dists = grid.bfs(Point::new(0, 0), |_, &corrupted| !corrupted);
    dists.get(&exit).copied()
}

/// Returns the first byte to cut the exit off from the start, or `None` if the
/// exit is still reachable once every byte has fallen.
///
/// Works backwards from the fully corrupted grid, as a disjoint set can merge
/// regions but not split them. The first byte whose removal connects the start
/// to the exit is the one that blocked it.
fn first_blocking_byte(points: &[Point], size: usize) -> Result<Option<Point>> {
    let mut grid = build_grid(points, size, points.len())?;
    let mut regions = DisjointSet::new(size * size);
    let (start, exit) = (0, size * size - 1);

    for cell in grid.all_positions(|&corrupted| !corrupted) {
        merge_open_neighbours(&mut regions, &grid, cell);
    }
    if regions.find(start) == regions.find(exit) {
        return Ok(None);
    }

    for &byte in points.iter().rev() {
        grid[byte] = false;
        merge_open_neighbours(&mut regions, &grid, byte);

        if regions.find(start) == regions.find(exit) {
            return Ok(Some(byte));
        }
    }
    Ok(None)
}

/// Merges the region containing `cell` with those of its open neighbours.
fn merge_open_neighbours(regions: &mut DisjointSet, grid: &Grid<bool>, cell: Point) {
    for neighbour in grid.cardinal_neighbors(cell) {
        if !grid[neighbour] {
            regions.union(grid.to_idx(cell), grid.to_idx(neighbour));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
5,4
4,2
4,5
3,0
2,1
6,3
2,4
1,5
0,6
3,3
2,6
5,1
1,2
5,5
2,5
6,5
1,4
0,4
6,4
1,1
6,1
1,0
0,5
1,6
2,0
";

    #[test]
    fn test_part1() {
        let points = parse_input(EXAMPLE).unwrap();
        let grid = build_grid(&points, 7, 12).unwrap();
        assert_eq!(shortest_path(&grid), Some(22));
    }

    #[test]
    fn test_part2() {
        let points = parse_input(EXAMPLE).unwrap();
        let blocker = first_blocking_byte(&points, 7).unwrap();
        assert_eq!(blocker, Some(Point::new(6, 1)));
    }

    #[test]
    fn test_exit_never_blocked() {
        let points = parse_input(EXAMPLE).unwrap();
        assert_eq!(first_blocking_byte(&points[..12], 7).unwrap(), None);
    }

    #[test]
    fn test_unreachable_exit() {
        let points = parse_input("1,0\n0,1").unwrap();
        let grid = build_grid(&points, 3, 2).unwrap();
        assert_eq!(shortest_path(&grid), None);
    }

    #[test]
    fn test_invalid_input() {
        assert!(parse_input("1;2").is_err());
        assert!(parse_input("1,a").is_err());
        assert!(build_grid(&[Point::new(7, 0)], 7, 1).is_err());
    }
}
