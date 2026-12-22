//! Advent of Code 2025 Day 11
//!
//! Link: <https://adventofcode.com/2025/day/11>

use anyhow::{Context, Result};
use rustc_hash::{FxHashMap, FxHashSet};

type Graph<'a> = FxHashMap<&'a str, Vec<&'a str>>;
pub fn main(input: &str) -> Result<(usize, usize)> {
    let input = parse_input(input)?;
    Ok((part1(&input), part2(&input)))
}

fn parse_input(input: &str) -> Result<Graph<'_>> {
    input
        .lines()
        .map(|line| {
            let (source_node, target_nodes) = line
                .split_once(": ")
                .with_context(|| format!("Invalid line {line:?}"))?;
            Ok((source_node, target_nodes.split(' ').collect()))
        })
        .collect()
}

/// Number of paths from `you` to `out`.
fn part1(input: &Graph) -> usize {
    let topo_order = topological_sort(input);
    count_num_paths(input, &topo_order, "you", "out", FxHashSet::default())
}

/// Number of paths from `svr` to `out` that pass through both `fft` and
/// `dac`, in either order.
fn part2(input: &Graph) -> usize {
    // The graph itself doesn't change between these 6 queries, so the
    // topological order is computed once here and shared, rather than
    // recomputed from scratch inside every count_num_paths call.
    let topo_order = topological_sort(input);

    let svr_to_fft = count_num_paths(input, &topo_order, "svr", "fft", FxHashSet::from_iter(["dac"]));
    let fft_to_dac = count_num_paths(input, &topo_order, "fft", "dac", FxHashSet::default());
    let dac_to_out = count_num_paths(input, &topo_order, "dac", "out", FxHashSet::from_iter(["fft"]));

    let svr_to_dac = count_num_paths(input, &topo_order, "svr", "dac", FxHashSet::from_iter(["fft"]));
    let dac_to_fft = count_num_paths(input, &topo_order, "dac", "fft", FxHashSet::default());
    let fft_to_out = count_num_paths(input, &topo_order, "fft", "out", FxHashSet::from_iter(["dac"]));

    svr_to_fft * fft_to_dac * dac_to_out + svr_to_dac * dac_to_fft * fft_to_out
}

// Count the number of paths from a start node to an end node using a DP + topological sort approach.
fn count_num_paths(
    input: &Graph,
    topo_order: &[&str],
    start: &str,
    end: &str,
    avoid: FxHashSet<&str>,
) -> usize {
    let mut paths = topo_order
        .iter()
        .map(|&node| (node, 0_usize))
        .collect::<FxHashMap<_, _>>();
    paths.insert(start, 1_usize);

    for &u in topo_order {
        if avoid.contains(&u) {
            continue;
        }
        if paths.get(&u).unwrap_or(&0) > &0 {
            let paths_to_u = *paths.get(&u).unwrap_or(&0);
            for v in input.get(&u).unwrap_or(&Vec::<&str>::new()) {
                paths.entry(v).and_modify(|v| *v += paths_to_u);
            }
        }
    }
    *paths.get(end).unwrap_or(&0)
}

/// Perform topological sort on the graph using Kahn's algorithm.
///
/// In-degrees are tracked incrementally in a map rather than by rescanning
/// every remaining edge after each node is removed, which is what made the
/// original O(V*E) version expensive to call repeatedly.
fn topological_sort<'a>(graph: &FxHashMap<&'a str, Vec<&'a str>>) -> Vec<&'a str> {
    let mut in_degree: FxHashMap<&'a str, usize> = FxHashMap::default();
    for (&node, targets) in graph {
        in_degree.entry(node).or_insert(0);
        for &target in targets {
            *in_degree.entry(target).or_insert(0) += 1;
        }
    }

    let mut zero_indegree_nodes: Vec<&str> = in_degree
        .iter()
        .filter(|&(_, &degree)| degree == 0)
        .map(|(&node, _)| node)
        .collect();

    let mut topological_order = Vec::new();

    while let Some(node) = zero_indegree_nodes.pop() {
        topological_order.push(node);

        for &target in graph.get(&node).map(Vec::as_slice).unwrap_or(&[]) {
            let degree = in_degree
                .get_mut(&target)
                .expect("every node has an in-degree");
            *degree -= 1;
            if *degree == 0 {
                zero_indegree_nodes.push(target);
            }
        }
    }

    if topological_order.len() != in_degree.len() {
        panic!("Graph is not acyclic!");
    }
    topological_order
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out";
    const EXAMPLE_PART2: &str = "\
svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out";

    #[test]
    fn test_parse_input() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(
            input,
            FxHashMap::from_iter([
                ("aaa", vec!["you", "hhh"]),
                ("you", vec!["bbb", "ccc"]),
                ("bbb", vec!["ddd", "eee"]),
                ("ccc", vec!["ddd", "eee", "fff"]),
                ("ddd", vec!["ggg"]),
                ("eee", vec!["out"]),
                ("fff", vec!["out"]),
                ("ggg", vec!["out"]),
                ("hhh", vec!["ccc", "fff", "iii"]),
                ("iii", vec!["out"])
            ])
        );
    }

    #[test]
    fn test_part1() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part1(&input), 5);
    }

    #[test]
    fn test_part2() {
        let input = parse_input(EXAMPLE_PART2).unwrap();
        assert_eq!(part2(&input), 2);
    }

    #[test]
    fn test_topological_order() {
        let input = parse_input(EXAMPLE).unwrap();
        topological_sort(&input);
    }
}
