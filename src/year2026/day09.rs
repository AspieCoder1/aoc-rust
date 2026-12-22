//! Advent of Code 2026 Day 9
//!
//! Link: <https://adventofcode.com/2026/day/9>

use crate::utils::disjointset::DisjointSet;
use crate::utils::grid::Grid;
use anyhow::Result;
use std::collections::VecDeque;
use std::str::FromStr;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let grid = Grid::<char>::from_str(input)?;

    Ok((part1(&grid), part2(&grid)))
}

// Tiles are referred to by their index into `grid.g` (`y * width + x`)
// rather than by `Point`, so per-tile state lives in flat vectors and the
// disjoint-set needs no hashing.

/// Per-direction knowledge for each still-undetermined `.` tile, indexed by
/// tile: whether it's known to connect that way (`Some(true)`), known not
/// to (`Some(false)`), or not yet known (`None`). Tiles that aren't pending
/// (fixed shapes, obstructions, already-resolved tiles) are `None`.
type Known = Vec<Option<[Option<bool>; 4]>>;

/// The index of the tile next to `tile` in direction `DIRS[dir]`, or `None`
/// at the edge of the board.
fn neighbour(grid: &Grid<char>, tile: usize, dir: usize) -> Option<usize> {
    let (x, y) = (tile % grid.width, tile / grid.width);
    match dir {
        0 => (y > 0).then(|| tile - grid.width),
        1 => (y + 1 < grid.height).then(|| tile + grid.width),
        2 => (x > 0).then(|| tile - 1),
        3 => (x + 1 < grid.width).then(|| tile + 1),
        _ => unreachable!("there are only four directions"),
    }
}

/// `sum(base_cost(shape) * (1 + row + 1000*col))` over every tile with a
/// known shape; obstructions and still-undetermined `.` tiles contribute
/// nothing. Used by both parts, which only differ in how much of the board
/// they manage to resolve first.
fn total_cost(grid: &Grid<char>) -> usize {
    grid.g
        .iter()
        .enumerate()
        .filter_map(|(tile, &c)| {
            let (x, y) = (tile % grid.width, tile / grid.width);
            Some(base_cost(c)? * (1 + y + 1000 * x))
        })
        .sum()
}

/// Directions are numbered 0 to 3 as up, down, left, right. They pair up as
/// (up, down) and (left, right), so `BACK[dir]` is the reverse of `dir`.
const DIRS: [usize; 4] = [0, 1, 2, 3];
const BACK: [usize; 4] = [1, 0, 3, 2];

/// Builds the per-`.`-tile "known directions" map, closing off whichever
/// directions point off the board, and seeds a queue with every
/// originally-fixed tile.
fn init_known(grid: &Grid<char>) -> (Known, VecDeque<usize>) {
    let mut known = vec![None; grid.g.len()];
    let mut queue = VecDeque::new();

    for (tile, &c) in grid.g.iter().enumerate() {
        if c == '.' {
            // The edge of the board never connects.
            known[tile] = Some(DIRS.map(|dir| neighbour(grid, tile, dir).is_none().then_some(false)));
        } else {
            queue.push_back(tile);
        }
    }

    (known, queue)
}

/// Every still-undetermined tile.
fn pending(known: &Known) -> Vec<usize> {
    (0..known.len()).filter(|&tile| known[tile].is_some()).collect()
}

/// The four tiles a fixed shape connects to, in `DIRS` order. `#` connects
/// to none; `.` is never fixed, so it's never passed in here.
fn connections(tile: char) -> [bool; 4] {
    match tile {
        '|' => [true, true, false, false],
        '-' => [false, false, true, true],
        'F' => [false, true, false, true],
        '7' => [false, true, true, false],
        'L' => [true, false, false, true],
        'J' => [true, false, true, false],
        '#' => [false, false, false, false],
        _ => unreachable!("not a fixed tile: {tile}"),
    }
}

/// The inverse of [`connections`]: the one shape with exactly these two
/// connections open.
fn shape_from_connections(conns: [bool; 4]) -> char {
    match conns {
        [true, true, false, false] => '|',
        [false, false, true, true] => '-',
        [false, true, false, true] => 'F',
        [false, true, true, false] => '7',
        [true, false, false, true] => 'L',
        [true, false, true, false] => 'J',
        _ => unreachable!("every tile has exactly two connections"),
    }
}

fn base_cost(tile: char) -> Option<usize> {
    match tile {
        '|' => Some(2),
        '-' => Some(3),
        'F' => Some(5),
        '7' => Some(7),
        'L' => Some(11),
        'J' => Some(13),
        _ => None, // obstructions and never-deduced `.` tiles contribute nothing
    }
}

/// Deduces every damaged trace's shape that can be deduced, via worklist
/// propagation.
///
/// Each undetermined `.` tile tracks, per direction, whether it's known to
/// connect that way (`Some(true)`), known not to (`Some(false)`), or not yet
/// known (`None`) — learned from whichever of its neighbours are already
/// fixed, or the edge of the board (always closed). The moment two of a
/// tile's four directions become known (either two opens, pinning its
/// shape, or two closed, forcing the other two open), it's fully
/// determined and is pushed onto the queue so its own neighbours can learn
/// from it in turn. The queue starts with every originally-fixed tile and
/// empties once nothing more can be deduced.
fn resolve(grid: &Grid<char>) -> Grid<char> {
    let mut grid = grid.clone();
    let (mut known, mut queue) = init_known(&grid);

    // A tile next to two board edges (e.g. a corner) can already be fully
    // determined before any fixed neighbour has had a chance to inform it.
    for tile in pending(&known) {
        try_resolve(tile, &mut grid, &mut known, &mut queue);
    }

    while let Some(tile) = queue.pop_front() {
        let conns = connections(grid.g[tile]);
        for dir in DIRS {
            let Some(next) = neighbour(&grid, tile, dir) else {
                continue;
            };
            let Some(entry) = known[next].as_mut() else {
                continue; // not an undetermined `.` tile
            };
            if entry[BACK[dir]].is_none() {
                entry[BACK[dir]] = Some(conns[dir]);
                try_resolve(next, &mut grid, &mut known, &mut queue);
            }
        }
    }

    grid
}

/// Once 2 directions are known open (or known closed), the rest are forced
/// closed (or open) by the "exactly two connections" rule - returns what
/// to fill the remaining unknown directions with, or `None` if `k` isn't
/// determined yet.
fn decide_fill(k: [Option<bool>; 4]) -> Option<bool> {
    let open = k.iter().filter(|s| **s == Some(true)).count();
    let closed = k.iter().filter(|s| **s == Some(false)).count();

    if open == 2 {
        Some(false)
    } else if closed == 2 {
        Some(true)
    } else {
        None
    }
}

fn try_resolve(tile: usize, grid: &mut Grid<char>, known: &mut Known, queue: &mut VecDeque<usize>) {
    let k = known[tile].expect("only pending tiles are resolved");
    let Some(fill) = decide_fill(k) else {
        return;
    };

    grid.g[tile] = shape_from_connections(k.map(|s| s.unwrap_or(fill)));
    known[tile] = None;
    queue.push_back(tile);
}

/// Total cost of every trace whose shape can be deduced from its
/// neighbours alone.
fn part1(grid: &Grid<char>) -> usize {
    total_cost(&resolve(grid))
}

/// Finishes what [`resolve`] couldn't, using the part two rule that every
/// trace must end up part of one single loop spanning the whole board.
///
/// This reuses `resolve`'s "two directions known -> the rest follow" logic,
/// plus one more elimination: a direction is also forced closed if its
/// neighbour is *already* connected to this tile by some other path and
/// that shared path doesn't yet cover every tile - opening it would seal
/// off a sub-loop before the whole board is included, which isn't allowed
/// until the very last edge. A disjoint-set over confirmed-connected tiles
/// tracks this cheaply: two tiles are "already connected" exactly when
/// they share a root, and a path "covers everything" once its component's
/// size equals the total number of non-obstruction tiles.
///
/// A tile's confirmed-open edges are unioned at the exact same moment its
/// neighbour is informed of them (one direction at a time, in the queue
/// loop below) - never eagerly for all four directions at once. Doing it
/// eagerly would let the disjoint-set register an edge as "already
/// connected by some other path" before the neighbour's own `known` entry
/// records that edge at all, which is really just this same edge seen too
/// early, not a separate path - and the elimination below would wrongly
/// treat that as a premature loop closure.
///
/// A merge elsewhere can make the elimination newly applicable to a tile
/// that was checked and left undetermined earlier, so once the queue of
/// direct updates drains, every still-undetermined tile gets swept again;
/// this repeats until a full sweep makes no further progress.
fn complete_loop(grid: &Grid<char>) -> Grid<char> {
    let mut grid = grid.clone();
    let total = grid.g.iter().filter(|&&c| c != '#').count();
    let (mut known, mut queue) = init_known(&grid);
    let mut dsu = DisjointSet::new(grid.g.len());

    // A tile next to two board edges (e.g. a corner) can already be fully
    // determined before any fixed neighbour has had a chance to inform it.
    for tile in pending(&known) {
        if try_resolve_loop(tile, &mut grid, &mut known, &mut dsu, total) {
            queue.push_back(tile);
        }
    }

    loop {
        while let Some(tile) = queue.pop_front() {
            let conns = connections(grid.g[tile]);
            for dir in DIRS {
                let Some(next) = neighbour(&grid, tile, dir) else {
                    continue;
                };
                if conns[dir] {
                    dsu.union(tile, next);
                }
                let Some(entry) = known[next].as_mut() else {
                    continue; // not an undetermined `.` tile
                };
                if entry[BACK[dir]].is_none() {
                    entry[BACK[dir]] = Some(conns[dir]);
                    if try_resolve_loop(next, &mut grid, &mut known, &mut dsu, total) {
                        queue.push_back(next);
                    }
                }
            }
        }

        let mut progressed = false;
        for tile in pending(&known) {
            if known[tile].is_some()
                && try_resolve_loop(tile, &mut grid, &mut known, &mut dsu, total)
            {
                queue.push_back(tile);
                progressed = true;
            }
        }
        if !progressed {
            break;
        }
    }

    grid
}

fn try_resolve_loop(
    tile: usize,
    grid: &mut Grid<char>,
    known: &mut Known,
    dsu: &mut DisjointSet,
    total: usize,
) -> bool {
    let mut k = known[tile].expect("only pending tiles are resolved");

    for dir in DIRS {
        if k[dir].is_none()
            && let Some(next) = neighbour(grid, tile, dir)
            && dsu.find(tile) == dsu.find(next)
            && dsu.size_of(tile) < total
        {
            k[dir] = Some(false);
        }
    }

    let Some(fill) = decide_fill(k) else {
        known[tile] = Some(k);
        return false;
    };

    grid.g[tile] = shape_from_connections(k.map(|s| s.unwrap_or(fill)));
    known[tile] = None;
    true
}

/// Total cost once every trace is deduced, using the rule that all traces
/// form one single loop.
fn part2(grid: &Grid<char>) -> usize {
    total_cost(&complete_loop(grid))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
...#..
......
F...F.
L..7..
......
...#..";

    #[test]
    fn test_parse_input() {
        let grid = Grid::<char>::from_str(EXAMPLE).unwrap();

        assert_eq!(grid.width, 6);
        assert_eq!(grid.height, 6);
    }

    #[test]
    fn test_resolve() {
        let grid = Grid::<char>::from_str(EXAMPLE).unwrap();
        let resolved = resolve(&grid);

        let expected = Grid::<char>::from_str(
            "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ",
        )
        .unwrap();
        assert_eq!(resolved, expected);
    }

    #[test]
    fn test_part1() {
        let grid = Grid::<char>::from_str(EXAMPLE).unwrap();
        assert_eq!(part1(&grid), 290521);
    }

    #[test]
    fn test_complete_loop() {
        let grid = Grid::<char>::from_str(EXAMPLE).unwrap();
        let completed = complete_loop(&grid);

        let expected = Grid::<char>::from_str(
            "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ",
        )
        .unwrap();
        assert_eq!(completed, expected);
    }

    #[test]
    fn test_part2() {
        let grid = Grid::<char>::from_str(EXAMPLE).unwrap();
        assert_eq!(part2(&grid), 662985);
    }

    const LARGER_EXAMPLE: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn test_part2_larger_example() {
        let grid = Grid::<char>::from_str(LARGER_EXAMPLE).unwrap();
        assert_eq!(part2(&grid), 2663193);
    }
}
