//! Advent of Code 2024 Day 23
//!
//! Link: <https://adventofcode.com/2024/day/23>

use anyhow::{Context, Result};
use rustc_hash::{FxHashMap, FxHashSet};

/// Maps each computer to the computers it's directly connected to.
type Network<'a> = FxHashMap<&'a str, FxHashSet<&'a str>>;

pub fn main(input: &str) -> Result<(usize, String)> {
    let network = parse_input(input)?;

    Ok((count_t_triangles(&network), password(&network)))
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

/// Returns the largest set of computers that are all connected to each other.
fn largest_party<'a>(network: &'a Network<'a>) -> Vec<&'a str> {
    let mut search = PartySearch {
        network,
        party: Vec::new(),
        best: Vec::new(),
    };
    search.grow(network.keys().copied().collect(), FxHashSet::default());
    search.best
}

/// A search for the largest party, using the Bron–Kerbosch algorithm with a
/// pivot.
struct PartySearch<'a> {
    network: &'a Network<'a>,
    /// The party being built, all connected to each other.
    party: Vec<&'a str>,
    /// The largest party found so far.
    best: Vec<&'a str>,
}

impl<'a> PartySearch<'a> {
    /// Tries every way to grow `party` that could beat `best`.
    ///
    /// `candidates` are connected to everyone in `party`, so each could join
    /// it. `excluded` could also join, but every party they're in has already
    /// been explored, so they're only kept to tell when `party` can't grow.
    fn grow(&mut self, mut candidates: FxHashSet<&'a str>, mut excluded: FxHashSet<&'a str>) {
        // Even adding every candidate couldn't beat the best party so far.
        if self.party.len() + candidates.len() <= self.best.len() {
            return;
        }

        let network = self.network;

        // The pivot is the computer with the most neighbours in `candidates`.
        let Some(pivot) = candidates
            .iter()
            .chain(&excluded)
            .max_by_key(|&&computer| candidates.intersection(&network[computer]).count())
        else {
            // Nothing can join, so `party` can't grow any further. The check
            // above means it's larger than `best`.
            self.best = self.party.clone();
            return;
        };

        // Any party that can't grow must include the pivot or one of its
        // non-neighbours, so only those need trying.
        let to_try: Vec<_> = candidates.difference(&network[pivot]).copied().collect();
        for computer in to_try {
            let neighbours = &network[computer];
            self.party.push(computer);
            self.grow(&candidates & neighbours, &excluded & neighbours);
            self.party.pop();
            candidates.remove(computer);
            excluded.insert(computer);
        }
    }
}

/// Returns the LAN party's password: its computers' names, sorted and joined
/// with commas.
fn password(network: &Network) -> String {
    let mut party = largest_party(network);
    party.sort_unstable();
    party.join(",")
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
    fn test_parses_connections_both_ways() {
        let network = parse_input("kh-tc\nqp-kh").unwrap();
        assert_eq!(network.len(), 3);
        assert!(network["kh"].contains("tc"));
        assert!(network["tc"].contains("kh"));
        assert_eq!(network["kh"].len(), 2);
    }

    #[test]
    fn test_rejects_invalid_connection() {
        assert!(parse_input("kh-tc\nkhtc").is_err());
    }

    #[test]
    fn test_finds_all_triangles() {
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
    fn test_part1_example() {
        let network = parse_input(EXAMPLE).unwrap();
        assert_eq!(count_t_triangles(&network), 7);
    }

    #[test]
    fn test_finds_largest_party_where_greedy_could_fail() {
        // Growing greedily from `a` and trying `b` first gets stuck at
        // `{a, b}`, but `{a, c, d}` is larger.
        let network = parse_input("a-b\na-c\na-d\nc-d").unwrap();
        let mut party = largest_party(&network);
        party.sort_unstable();
        assert_eq!(party, ["a", "c", "d"]);
    }

    #[test]
    fn test_finds_largest_party() {
        let network = parse_input(EXAMPLE).unwrap();
        let mut party = largest_party(&network);
        party.sort_unstable();
        assert_eq!(party, ["co", "de", "ka", "ta"]);
    }

    #[test]
    fn test_part2_example() {
        let network = parse_input(EXAMPLE).unwrap();
        assert_eq!(password(&network), "co,de,ka,ta");
    }
}
