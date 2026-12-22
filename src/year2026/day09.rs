//! Advent of Code 2026 Day 9
//!
//! Link: <https://adventofcode.com/2026/day/9>

use crate::utils::disjointset::MappingDisjointSet;
use crate::utils::grid::Grid;
use crate::utils::point::Point;
use anyhow::Result;
use std::collections::{HashMap, VecDeque};
use std::str::FromStr;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let grid = Grid::<char>::from_str(input)?;

    Ok((part1(&grid), part2(&grid)))
}

// `+ use<>` tells the compiler this iterator borrows nothing from `grid`
// (it only copies out width/height), so callers can still mutate the grid
// while iterating positions derived from it.
fn positions(grid: &Grid<char>) -> impl Iterator<Item = Point> + use<> {
    let (width, height) = (grid.width, grid.height);
    (0..height).flat_map(move |y| (0..width).map(move |x| Point::new(x as i32, y as i32)))
}

/// `sum(base_cost(shape) * (1 + row + 1000*col))` over every tile with a
/// known shape; obstructions and still-undetermined `.` tiles contribute
/// nothing. Used by both parts, which only differ in how much of the board
/// they manage to resolve first.
fn total_cost(grid: &Grid<char>) -> usize {
    positions(grid)
        .filter_map(|p| Some(base_cost(grid[p])? * (1 + p.y as usize + 1000 * p.x as usize)))
        .sum()
}

const DIRS: [Point; 4] = [Point::UP, Point::DOWN, Point::LEFT, Point::RIGHT];
// DIRS pairs up as (UP, DOWN) and (LEFT, RIGHT), so each direction's index
// and its reverse's index always differ by exactly 1.
const BACK: [usize; 4] = [1, 0, 3, 2];

/// Builds the per-`.`-tile "known directions" map, closing off whichever
/// directions point off the board, and seeds a queue with every
/// originally-fixed tile.
fn init_known(grid: &Grid<char>) -> (HashMap<Point, [Option<bool>; 4]>, VecDeque<Point>) {
    let mut known = HashMap::new();
    let mut queue = VecDeque::new();

    for p in positions(grid) {
        if grid[p] == '.' {
            let mut entry = [None; 4];
            for (i, &dir) in DIRS.iter().enumerate() {
                if !grid.in_bounds(p + dir) {
                    entry[i] = Some(false); // the edge of the board never connects
                }
            }
            known.insert(p, entry);
        } else {
            queue.push_back(p);
        }
    }

    (known, queue)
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
    for p in known.keys().copied().collect::<Vec<_>>() {
        try_resolve(p, &mut grid, &mut known, &mut queue);
    }

    while let Some(p) = queue.pop_front() {
        let conns = connections(grid[p]);
        for (i, &dir) in DIRS.iter().enumerate() {
            let neighbour = p + dir;
            if !grid.in_bounds(neighbour) || grid[neighbour] != '.' {
                continue;
            }

            let back = BACK[i];
            let entry = known.get_mut(&neighbour).expect("neighbour was just added");
            if entry[back].is_none() {
                entry[back] = Some(conns[i]);
                try_resolve(neighbour, &mut grid, &mut known, &mut queue);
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

fn try_resolve(
    p: Point,
    grid: &mut Grid<char>,
    known: &mut HashMap<Point, [Option<bool>; 4]>,
    queue: &mut VecDeque<Point>,
) {
    let k = known[&p];
    let Some(fill) = decide_fill(k) else {
        return;
    };

    grid[p] = shape_from_connections(k.map(|s| s.unwrap_or(fill)));
    known.remove(&p);
    queue.push_back(p);
}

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
    let total = positions(&grid).filter(|&p| grid[p] != '#').count();
    let (mut known, mut queue) = init_known(&grid);
    let mut dsu = MappingDisjointSet::new();

    // A tile next to two board edges (e.g. a corner) can already be fully
    // determined before any fixed neighbour has had a chance to inform it.
    for p in known.keys().copied().collect::<Vec<_>>() {
        if try_resolve_loop(p, &mut grid, &mut known, &mut dsu, total) {
            queue.push_back(p);
        }
    }

    loop {
        while let Some(p) = queue.pop_front() {
            let conns = connections(grid[p]);
            for (i, &dir) in DIRS.iter().enumerate() {
                let neighbour = p + dir;
                if !grid.in_bounds(neighbour) {
                    continue;
                }
                if conns[i] {
                    dsu.union(p, neighbour);
                }
                if grid[neighbour] != '.' {
                    continue;
                }

                let entry = known.get_mut(&neighbour).expect("neighbour was just added");
                if entry[BACK[i]].is_none() {
                    entry[BACK[i]] = Some(conns[i]);
                    if try_resolve_loop(neighbour, &mut grid, &mut known, &mut dsu, total) {
                        queue.push_back(neighbour);
                    }
                }
            }
        }

        let pending: Vec<Point> = known.keys().copied().collect();
        let mut progressed = false;
        for p in pending {
            if known.contains_key(&p)
                && try_resolve_loop(p, &mut grid, &mut known, &mut dsu, total)
            {
                queue.push_back(p);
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
    p: Point,
    grid: &mut Grid<char>,
    known: &mut HashMap<Point, [Option<bool>; 4]>,
    dsu: &mut MappingDisjointSet<Point>,
    total: usize,
) -> bool {
    let mut k = known[&p];

    for (i, &dir) in DIRS.iter().enumerate() {
        if k[i].is_none() {
            let neighbour = p + dir;
            if dsu.is_connected(&p, &neighbour) && dsu.size_of(&p) < total {
                k[i] = Some(false);
            }
        }
    }
    known.insert(p, k);

    let Some(fill) = decide_fill(k) else {
        return false;
    };

    grid[p] = shape_from_connections(k.map(|s| s.unwrap_or(fill)));
    known.remove(&p);
    true
}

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
