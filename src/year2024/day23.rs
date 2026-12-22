//! Advent of Code 2024 Day 23
//!
//! Link: <https://adventofcode.com/2024/day/23>

use anyhow::{Context, Result};
use rustc_hash::{FxHashMap, FxHashSet};

/// Maps each computer to the computers it's directly connected to.
type Network<'a> = FxHashMap<&'a str, FxHashSet<&'a str>>;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let network = parse_input(input)?;

    // TODO: part 2 once it's unlocked.
    Ok((count_t_triangles(&network), 0))
}

/// Parses one connection per line, such as `kh-tc`. Connections go both ways,
/// so each computer is added to the other's set.
fn parse_input(input: &str) -> Result<Network<'_>> {
    let mut network = Network::default();
    for line in input.lines() {
        let (a, b) = line
            .split_once('-')
            .with_context(|| format!("Invalid connection {line:?}"))?;
        network.entry(a).or_default().insert(b);
        network.entry(b).or_default().insert(a);
    }
    Ok(network)
}

/// Returns every set of three computers that are all connected to each other.
///
/// Each set is found once, from its alphabetically first computer: the other
/// two must come after it, in order. That also means each set comes out sorted.
fn triangles<'a>(network: &Network<'a>) -> Vec<[&'a str; 3]> {
    let mut results = Vec::new();
    for (&a, a_neighbours) in network {
        for b in a_neighbours.iter().copied().filter(|&b| b > a) {
            for c in network[b].iter().copied().filter(|&c| c > b) {
                if a_neighbours.contains(c) {
                    results.push([a, b, c]);
                }
            }
        }
    }
    results
}

/// Counts the sets of three connected computers where at least one name
/// starts with `t`.
fn count_t_triangles(network: &Network) -> usize {
    triangles(network)
        .iter()
        .filter(|triangle| triangle.iter().any(|name| name.starts_with('t')))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
kh-tc
qp-kh
de-cg
ka-co
yn-aq
qp-ub
cg-tb
vc-aq
tb-ka
wh-tc
yn-cg
kh-ub
ta-co
de-co
tc-td
tb-wq
wh-td
ta-ka
td-qp
aq-cg
wq-ub
ub-vc
de-ta
wq-aq
wq-vc
wh-yn
ka-de
kh-ta
co-tc
wh-qp
tb-vc
td-yn";

    #[test]
    fn parses_connections_both_ways() {
        let network = parse_input("kh-tc\nqp-kh").unwrap();
        assert_eq!(network.len(), 3);
        assert!(network["kh"].contains("tc"));
        assert!(network["tc"].contains("kh"));
        assert_eq!(network["kh"].len(), 2);
    }

    #[test]
    fn rejects_invalid_connection() {
        assert!(parse_input("kh-tc\nkhtc").is_err());
    }

    #[test]
    fn finds_all_triangles() {
        let network = parse_input(EXAMPLE).unwrap();
        let mut found = triangles(&network);
        found.sort_unstable();
        let expected = [
            ["aq", "cg", "yn"],
            ["aq", "vc", "wq"],
            ["co", "de", "ka"],
            ["co", "de", "ta"],
            ["co", "ka", "ta"],
            ["de", "ka", "ta"],
            ["kh", "qp", "ub"],
            ["qp", "td", "wh"],
            ["tb", "vc", "wq"],
            ["tc", "td", "wh"],
            ["td", "wh", "yn"],
            ["ub", "vc", "wq"],
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn part1_example() {
        let network = parse_input(EXAMPLE).unwrap();
        assert_eq!(count_t_triangles(&network), 7);
    }
}
