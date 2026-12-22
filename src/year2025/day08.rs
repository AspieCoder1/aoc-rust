//! Advent of Code 2025 Day 8
//!
//! Link: <https://adventofcode.com/2025/day/8>

use crate::utils::disjointset::DisjointSet;
use anyhow::{Context, Error, Result};
use std::collections::BinaryHeap;
use std::str::FromStr;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let input = parse_input(input)?;
    Ok((part1(&input), part2(&input)))
}

pub fn parse_input(input: &str) -> Result<Input> {
    input.parse::<Input>()
}

/// Product of the three largest circuit sizes after connecting the
/// `num_pairs` closest pairs of junction boxes.
pub fn part1(input: &Input) -> usize {
    let n = input.points.len();
    let mut ds = DisjointSet::new(n);

    // Construct DSU from the top N closest pairs
    for (i, j) in closest_pairs(&input.points, input.num_pairs) {
        ds.union(i, j);
    }

    // To find the top 3 largest sets:
    // Identify all roots and collect their sizes
    let mut root_sizes = Vec::new();
    for i in 0..n {
        // Only consider the element if it's the representative of its set
        if ds.find(i) == i {
            root_sizes.push(ds.size_of(i));
        }
    }

    root_sizes.sort_unstable_by(|a, b| b.cmp(a)); // Sort descending
    root_sizes.iter().take(3).product()
}

/// Multiplies the `x` coordinates of the pair whose connection finally joins
/// every point into one circuit.
///
/// Connecting pairs closest first until everything is joined is Kruskal's
/// algorithm, and the last pair it connects is the largest edge of the
/// minimum spanning tree. Any MST algorithm finds the same tree, so this uses
/// dense Prim's algorithm, which needs no sorted list of all ~n²/2 pairs.
pub fn part2(input: &Input) -> usize {
    let (a, b) = largest_mst_edge(&input.points);
    input.points[a].x * input.points[b].x
}

/// The largest edge of the minimum spanning tree over `points`, found with
/// Prim's algorithm in O(n²) time: grow the tree from point 0, each step
/// adding the outside point closest to it.
fn largest_mst_edge(points: &[Point]) -> (usize, usize) {
    // Points not yet in the tree, each with its closest distance to the tree
    // and the tree point that distance is to.
    let mut outside: Vec<(usize, usize, usize)> = (1..points.len())
        .map(|i| (i, points[0].euclidean_distance(points[i]), 0))
        .collect();
    let mut largest = (0, (0, 0));

    while !outside.is_empty() {
        let (nearest, _) = outside
            .iter()
            .enumerate()
            .min_by_key(|&(_, &(_, dist, _))| dist)
            .expect("outside is not empty");
        let (added, dist, from) = outside.swap_remove(nearest);
        if dist >= largest.0 {
            largest = (dist, (from, added));
        }

        for (point, best_dist, best_from) in &mut outside {
            let dist = points[added].euclidean_distance(points[*point]);
            if dist < *best_dist {
                *best_dist = dist;
                *best_from = added;
            }
        }
    }

    largest.1
}

/// The `count` closest pairs of points, in no particular order (the order
/// they're connected in doesn't change which circuits form).
///
/// Keeps a max-heap of the closest pairs seen so far instead of storing and
/// sorting all ~n²/2 of them: once it's full, almost every pair is rejected
/// by one comparison with the farthest pair kept.
fn closest_pairs(points: &[Point], count: usize) -> Vec<(usize, usize)> {
    let mut closest: BinaryHeap<(usize, usize, usize)> = BinaryHeap::with_capacity(count + 1);
    for (i, p1) in points.iter().enumerate() {
        for (j, p2) in points.iter().enumerate().skip(i + 1) {
            let dist = p1.euclidean_distance(*p2);
            if closest.len() < count {
                closest.push((dist, i, j));
            } else if closest.peek().is_some_and(|&(farthest, _, _)| dist < farthest) {
                closest.pop();
                closest.push((dist, i, j));
            }
        }
    }

    closest.into_iter().map(|(_, i, j)| (i, j)).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: usize,
    pub y: usize,
    pub z: usize,
}

impl Point {
    pub fn euclidean_distance(self, other: Self) -> usize {
        let dx = self.x.abs_diff(other.x);
        let dy = self.y.abs_diff(other.y);
        let dz = self.z.abs_diff(other.z);
        dx * dx + dy * dy + dz * dz
    }
}

impl FromStr for Point {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut split = s.split(',');
        let x = split.next().context("Missing x")?.trim().parse()?;
        let y = split.next().context("Missing y")?.trim().parse()?;
        let z = split.next().context("Missing z")?.trim().parse()?;
        Ok(Self { x, y, z })
    }
}

#[derive(Debug, Clone)]
pub struct Input {
    num_pairs: usize,
    points: Vec<Point>,
}

impl FromStr for Input {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.lines();
        let first_line = lines.next().context("Empty input")?;
        let num_pairs = first_line
            .split('=')
            .next_back()
            .context("Invalid header")?
            .parse()?;
        let points = lines.map(str::parse).collect::<Result<Vec<_>>>()?;
        Ok(Self { num_pairs, points })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
num_neighbours=10
162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689";

    #[test]
    fn test_part1() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part1(&input), 40);
    }

    #[test]
    fn test_part2() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part2(&input), 25272);
    }
}
