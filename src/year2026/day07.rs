//! Advent of Code 2026 Day 7
//! Link: <https://adventofcode.com/2026/day/7>
//!

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::OnceLock;
use anyhow::{anyhow, Result};
use regex::Regex;
use crate::utils::point::Point;
use crate::year2026::day07::Instruction::{Between, Location};

pub fn main(input: &str) -> Result<(Point, usize)> {
    Ok((part1(input)?, 0))
}

fn get_location(
    graph: &HashMap<String, Instruction>,
    location: &str,
    cache: &mut HashMap<String, Point>,
) -> Point {
    if let Some(&point) = cache.get(location) {
        return point;
    }

    let point = match &graph[location] {
        Location(point) => *point,
        Between(a, b) => {
            let pos_a = get_location(graph, a, cache);
            let pos_b = get_location(graph, b, cache);
            let x = (pos_a.x + pos_b.x) / 2;
            let y = (pos_a.y + pos_b.y) / 2;
            Point::new(x, y)
        }
        Instruction::From(delta, a) => *delta + get_location(graph, a, cache),
    };

    cache.insert(location.to_string(), point);
    point
}

fn part1(input: &str) -> Result<Point> {
    let graph = parse_input(input)?;
    let mut cache = HashMap::new();
    Ok(get_location(&graph, "SHOVEL", &mut cache))
}

#[derive(Debug, PartialEq)]
enum Instruction {
    Location(Point),
    Between(String, String),
    From(Point, String),
}

static RE_LOCATION: OnceLock<Regex> = OnceLock::new();
static RE_BETWEEN: OnceLock<Regex> = OnceLock::new();
static RE_FROM: OnceLock<Regex> = OnceLock::new();

impl FromStr for Instruction {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Initialise regexes
        let re_l = RE_LOCATION.get_or_init(|| Regex::new(r"^is at (\d+),(\d+)$").unwrap());
        let re_b = RE_BETWEEN.get_or_init(|| Regex::new(r"^is between ([A-Z]+) and ([A-Z]+)$").unwrap());
        let re_f = RE_FROM.get_or_init(|| Regex::new(r"^is ([+-]\d+),([+-]\d+) from ([A-Z]+)$").unwrap());

        if let Some(cap) = re_l.captures(s) {
            let point = Point::new(cap[1].parse()?, cap[2].parse()?);
            Ok(Location(point))
        } else if let Some(cap) = re_b.captures(s) {
            Ok(Between(cap[1].parse()?, cap[2].parse()?))
        } else if let Some(cap) = re_f.captures(s) {
            let point = Point::new(cap[1].parse()?, cap[2].parse()?);
            Ok(Instruction::From(point, cap[3].parse()?))
        } else {
            Err(anyhow!("unrecognised instruction: {s}"))
        }
    }
}

fn parse_input(input: &str) -> Result<HashMap<String, Instruction>> {
    input
        .lines()
        .map(|line| {
            let (location, instruction) = line
                .split_once(' ')
                .ok_or_else(|| anyhow!("malformed line: {line}"))?;
            Ok((location.parse()?, instruction.parse()?))
        })
        .collect()
}


#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_instructions_from_str() {
        assert_eq!(Instruction::from_str("is at 10606,13707").unwrap(), Location(Point::new(10606, 13707)));
        assert_eq!(Instruction::from_str("is +17,-161 from A").unwrap(), Instruction::From(Point::new(17, -161), "A".into()));
        assert_eq!(Instruction::from_str("is between E and B").unwrap(), Between("E".into(), "B".into()));
    }

    #[test]
    fn test_parse_input() {
        let input = parse_input(EXAMPLE).unwrap();

        assert_eq!(input["A"], Location(Point::new(10606, 13707)));
        assert_eq!(input["B"], Instruction::From(Point::new(17, -161), "A".into()));
        assert_eq!(input["C"], Instruction::From(Point::new(-91, 60), "D".into()));
        assert_eq!(input["E"], Location(Point::new(10379, 13888)));
        assert_eq!(input["G"], Instruction::From(Point::new(0, 0), "H".into()));
        assert_eq!(input["SHOVEL"], Between("F".into(), "C".into()));
        assert_eq!(input["F"], Location(Point::new(9960, 13817)));
        assert_eq!(input["D"], Between("E".into(), "B".into()));
        assert_eq!(input.len(), 8);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE).unwrap(), Point::new(10185, 13797));
    }
}