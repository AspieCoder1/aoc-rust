//! Advent of Code 2026 Day 6
//! Link: <https://adventofcode.com/2026/day/6>
//!

use std::collections::{HashMap, HashSet, VecDeque};
use anyhow::{ Result};
use crate::utils::grid::Grid;

type Graph = HashMap<usize, HashSet<usize>>;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let graph = construct_graph(input)?;

    Ok((part1(&graph), 0))
}

fn part1(graph: &Graph) -> usize {
    let grid = construct_grid(graph);
    // The puzzle guarantees an odd x odd grid, so there's an exact middle cell.
    grid.g[(grid.height / 2) * grid.width + grid.width / 2]
}


fn construct_graph(input: &str) -> Result<Graph> {
    let mut graph = HashMap::new();

    for line in input.lines() {
        let  (lhs, rhs) = line.split_once("-").unwrap();
        let u = lhs.parse()?;
        for node in rhs.split(",") {
            let v = node.parse()?;
            graph.entry(u).or_insert_with(HashSet::new).insert(v);
            graph.entry(v).or_insert_with(HashSet::new).insert(u);
        }
    }

    Ok(graph)
}

/// Shortest-path (BFS) distance from `start` to every other node.
fn bfs_distances(graph: &Graph, start: usize) -> HashMap<usize, usize> {
    let mut dist = HashMap::new();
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

fn construct_grid(graph: &Graph) -> Grid<usize> {
    let corners: Vec<usize> = graph
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&node, _)| node)
        .collect();

    let origin = corners[0];
    let dist_origin = bfs_distances(graph, origin);

    // Of the other three corners, the one furthest from `origin` is diagonally
    // opposite; the remaining two are equally close (n - 1 away) and sit on
    // the same row and same column as `origin` respectively. Which one we
    // call "row" vs "column" doesn't matter: swapping them just transposes
    // the whole grid, which is still a valid layout.
    let mut others: Vec<usize> = corners.into_iter().filter(|&c| c != origin).collect();
    others.sort_by_key(|&c| dist_origin[&c]);
    let (row_corner, col_corner) = (others[0], others[1]);

    let dist_row = bfs_distances(graph, row_corner);
    let dist_col = bfs_distances(graph, col_corner);

    let n = (graph.len() as f64).sqrt().round() as usize;

    // For any node x, dist_origin(x) = row(x) + col(x) (Manhattan distance).
    // Since row_corner sits on the same row as origin but the far column,
    // dist_origin(x) + dist_row(x) = 2*row(x) + (n - 1), and symmetrically
    // for dist_col(x) and col(x).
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
        assert_eq!(graph[&6], HashSet::from([9, 8, 1, 5]));
        assert_eq!(graph[&4], HashSet::from([1, 9]));
        assert_eq!(graph[&7], HashSet::from([8, 5]));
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
        let edge_count: usize = graph.values().map(HashSet::len).sum::<usize>() / 2;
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
}