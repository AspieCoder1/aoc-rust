//! Advent of Code 2026 Day 6
//!
//! Link: <https://adventofcode.com/2026/day/6>

use crate::utils::grid::Grid;
use crate::utils::point::Point;
use anyhow::{Context, Result};
use std::collections::VecDeque;
use rustc_hash::{FxHashMap, FxHashSet};

type Graph = FxHashMap<usize, FxHashSet<usize>>;

pub fn main(input: &str) -> Result<(usize, Point)> {
    let graph = construct_graph(input)?;
    let point_mapping = [Point::new(47, 30), Point::new(29, 59), Point::new(56, 35)];

    Ok((part1(&graph), part2(&graph, &point_mapping, 2026)))
}

/// Finds the ID of the light in the exact middle of the grid.
fn part1(graph: &Graph) -> usize {
    let grid = construct_grid(graph);
    // The puzzle guarantees an odd x odd grid, so there's an exact middle cell.
    grid.g[(grid.height / 2) * grid.width + grid.width / 2]
}

/// Finds the physical coordinates of light `target`, given the known physical
/// coordinates of lights 1, 2 and 3 in `point_mapping`.
///
/// The grid's (row, col) layout is only correct up to some unknown rotation,
/// reflection and translation relative to the real installation, so we can't
/// read `target`'s physical position directly from its grid position. Instead
/// every point is expressed as a combination of two basis vectors anchored at
/// light 1:
///
///   u = p2 - p1
///   v = p3 - p1
///   w = p_target - p1
///
/// Assuming u and v are linearly independent, there's a unique (a, b) with
///
///   w = a*u + b*v
///
/// The trick: a and b are just w's coordinates in the (u, v) basis, so they're
/// unaffected by whatever affine transform maps grid-space to physical space.
/// That means the same (a, b) also relate the *physical* versions of u and v
/// (u' = point_mapping[1] - point_mapping[0], v' defined the same way) to
/// target's physical offset from point_mapping[0]:
///
///   target_physical = point_mapping[0] + a*u' + b*v'
///
/// (a, b) come from Cramer's rule on the 2x2 system above, with
/// det(u, v) = u.x*v.y - u.y*v.x:
///
///   a = det(w, v) / det(u, v) = (w.x*v.y - w.y*v.x) / det(u, v)
///   b = det(u, w) / det(u, v) = (w.y*u.x - w.x*u.y) / det(u, v)
fn part2(graph: &Graph, point_mapping: &[Point; 3], target: usize) -> Point {
    let grid = construct_grid(graph);

    let p_target = grid
        .find_pos(|x| *x == target)
        .expect("grid should contain the target node");
    let p1 = grid
        .find_pos(|x| *x == 1)
        .expect("grid should contain node 1");
    let p2 = grid
        .find_pos(|x| *x == 2)
        .expect("grid should contain node 2");
    let p3 = grid
        .find_pos(|x| *x == 3)
        .expect("grid should contain node 3");

    let u = p2 - p1;
    let v = p3 - p1;
    let w = p_target - p1;

    // a and b aren't necessarily whole numbers, so their numerators are kept
    // separate from det_uv and only divided once, after the multiplication by
    // u_transformed/v_transformed below, rather than rounding each of a and b
    // down to an integer first.
    let det_uv = u.x * v.y - u.y * v.x;
    let a_num = w.x * v.y - w.y * v.x;
    let b_num = w.y * u.x - w.x * u.y;

    let u_transformed = point_mapping[1] - point_mapping[0];
    let v_transformed = point_mapping[2] - point_mapping[0];

    let combined = (u_transformed * a_num) + (v_transformed * b_num);
    Point::new(combined.x / det_uv, combined.y / det_uv) + point_mapping[0]
}

/// Parses lines of the form `light-other,other,...` into an undirected
/// adjacency map between light IDs.
fn construct_graph(input: &str) -> Result<Graph> {
    let mut graph: Graph = FxHashMap::default();

    for line in input.lines() {
        let (lhs, rhs) = line
            .split_once('-')
            .with_context(|| format!("Invalid line {line:?}"))?;
        let u = lhs.parse()?;
        for node in rhs.split(',') {
            let v = node.parse()?;
            graph.entry(u).or_default().insert(v);
            graph.entry(v).or_default().insert(u);
        }
    }

    Ok(graph)
}

/// Shortest-path (BFS) distance from `start` to every other node.
fn bfs_distances(graph: &Graph, start: usize) -> FxHashMap<usize, usize> {
    let mut dist = FxHashMap::default();
    let mut queue = VecDeque::new();

    dist.insert(start, 0);
    queue.push_back(start);

    while let Some(node) = queue.pop_front() {
        let d = dist[&node];
        for &next in &graph[&node] {
            if let std::collections::hash_map::Entry::Vacant(entry) = dist.entry(next) {
                entry.insert(d + 1);
                queue.push_back(next);
            }
        }
    }

    dist
}

/// Reconstructs the full `n x n` grid layout from the adjacency graph.
///
/// BFS distance from a single corner `origin` gives `row(x) + col(x)` (the
/// Manhattan distance), but that sum alone can't separate `row` from `col`.
/// So two more corners are used as extra reference points: of the three
/// corners other than `origin`, the one furthest away is diagonally opposite,
/// and the remaining two are equally close (`n - 1` away) - one on the same
/// row as `origin`, the other on the same column. Call their BFS distances
/// `dist_row` and `dist_col`; then for every node x:
///
///   row(x) = (dist_origin(x) + dist_row(x) - (n - 1)) / 2
///   col(x) = (dist_origin(x) + dist_col(x) - (n - 1)) / 2
///
/// Swapping which of the two corners is treated as "row" vs "column" just
/// transposes the whole grid, which is still a valid layout.
fn construct_grid(graph: &Graph) -> Grid<usize> {
    let corners: Vec<usize> = graph
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&node, _)| node)
        .collect();

    let origin = corners[0];
    let dist_origin = bfs_distances(graph, origin);

    let mut others: Vec<usize> = corners.into_iter().filter(|&c| c != origin).collect();
    others.sort_by_key(|&c| dist_origin[&c]);
    let (row_corner, col_corner) = (others[0], others[1]);

    let dist_row = bfs_distances(graph, row_corner);
    let dist_col = bfs_distances(graph, col_corner);

    let n = (graph.len() as f64).sqrt().round() as usize;

    let mut cells = vec![0; n * n];
    for (&node, &d0) in &dist_origin {
        let row = (d0 + dist_row[&node] - (n - 1)) / 2;
        let col = (d0 + dist_col[&node] - (n - 1)) / 2;
        cells[row * n + col] = node;
    }

    Grid::from_vals(cells, n, n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use std::collections::BTreeMap;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_construct_graph() {
        let graph = construct_graph(EXAMPLE).unwrap();

        assert_eq!(graph.len(), 9);
        assert_eq!(graph[&6], FxHashSet::from_iter([9, 8, 1, 5]));
        assert_eq!(graph[&4], FxHashSet::from_iter([1, 9]));
        assert_eq!(graph[&7], FxHashSet::from_iter([8, 5]));
    }

    #[test]
    fn test_bfs_distances() {
        let graph = construct_graph(EXAMPLE).unwrap();
        let dist: BTreeMap<_, _> = bfs_distances(&graph, 4).into_iter().collect();

        let expected = BTreeMap::from([
            (4, 0),
            (1, 1),
            (9, 1),
            (6, 2),
            (3, 2),
            (2, 2),
            (8, 3),
            (5, 3),
            (7, 4),
        ]);

        assert_eq!(dist, expected);
    }

    #[test]
    fn test_construct_grid() {
        let graph = construct_graph(EXAMPLE).unwrap();
        let grid = construct_grid(&graph);

        assert_eq!((grid.width, grid.height), (3, 3));

        // construct_grid can start from any corner, so the exact orientation
        // (rotation/reflection) isn't fixed - check structural correctness
        // instead of specific cell values.
        let mut adjacent_pairs = 0;
        for row in 0..grid.height {
            for col in 0..grid.width {
                let node = grid.g[row * grid.width + col];

                if col + 1 < grid.width {
                    let right = grid.g[row * grid.width + col + 1];
                    assert!(graph[&node].contains(&right));
                    adjacent_pairs += 1;
                }
                if row + 1 < grid.height {
                    let below = grid.g[(row + 1) * grid.width + col];
                    assert!(graph[&node].contains(&below));
                    adjacent_pairs += 1;
                }
            }
        }

        // Every grid-adjacent pair above is a graph edge; matching the total
        // edge count confirms every graph edge is also grid-adjacent.
        let edge_count: usize = graph.values().map(FxHashSet::len).sum::<usize>() / 2;
        assert_eq!(adjacent_pairs, edge_count);

        // The centre is invariant under rotation/reflection, so this holds
        // regardless of which corner construct_grid started from.
        let centre = grid.g[(grid.height / 2) * grid.width + grid.width / 2];
        assert_eq!(centre, 6);
    }

    #[test]
    fn test_part1() {
        let graph = construct_graph(EXAMPLE).unwrap();
        assert_eq!(part1(&graph), 6);
    }

    #[test]
    fn test_part2() {
        let graph = construct_graph(EXAMPLE).unwrap();
        let point_mapping = [Point::new(11, 20), Point::new(10, 22), Point::new(12, 20)];
        assert_eq!(part2(&graph, &point_mapping, 7), Point::new(12, 22));
    }
}
