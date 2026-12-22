//! Advent of Code 2026 Day 7
//!
//! Link: <https://adventofcode.com/2026/day/7>

use crate::utils::point::Point;
use crate::year2026::day07::Instruction::{Between, Location};
use anyhow::{Result, anyhow};
use regex::Regex;
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::OnceLock;
use itertools::Itertools;

pub fn main(input: &str) -> Result<(Point, Point)> {
    let graph = parse_input(input)?;
    let resolved = resolve_locations(&graph);
    Ok((get_resolved(&resolved, "SHOVEL")?, get_resolved(&resolved, "X")?))
}

fn get_resolved(resolved: &HashMap<String, Point>, name: &str) -> Result<Point> {
    resolved
        .get(name)
        .copied()
        .ok_or_else(|| anyhow!("{name} could not be resolved"))
}

/// Below this threshold, a potential pivot is treated as zero: this column's
/// variable has no usable equation yet and is left undetermined.
const PIVOT_EPSILON: f64 = 1e-9;

/// Below this threshold, a coefficient left over after elimination is
/// treated as fully eliminated, rather than a real dependency on some other,
/// still-undetermined variable.
const RESIDUAL_EPSILON: f64 = 1e-6;

/// Assigns a stable column index to a location name the first time it's seen.
fn intern(name: &str, index: &mut HashMap<String, usize>) -> usize {
    let next = index.len();
    *index.entry(name.to_string()).or_insert(next)
}

/// Solves every location's coordinates as one system of linear equations.
///
/// Each instruction becomes one equation (`at` pins a value, `from` is an
/// additive offset, `between` is `2*loc - a - b = 0`), covering every
/// instruction for a location name, not just its first. The x and y
/// coordinates never interact, but share the same coefficient matrix, so
/// both are carried as two extra augmented columns and solved in a single
/// Gauss-Jordan elimination.
fn resolve_locations(graph: &HashMap<String, Vec<Instruction>>) -> HashMap<String, Point> {
    let mut index = HashMap::new();
    for (location, instructions) in graph {
        intern(location, &mut index);
        for instruction in instructions {
            match instruction {
                Instruction::Location(_) => {}
                Instruction::Between(a, b) => {
                    intern(a, &mut index);
                    intern(b, &mut index);
                }
                Instruction::From(_, a) => {
                    intern(a, &mut index);
                }
            }
        }
    }

    let n_vars = index.len();
    let n_cols = n_vars + 2; // + rhs_x, rhs_y

    let mut rows: Vec<Vec<f64>> = Vec::new();
    for (location, instructions) in graph {
        let loc_idx = index[location];
        for instruction in instructions {
            let mut row = vec![0.0; n_cols];
            match instruction {
                Instruction::Location(p) => {
                    row[loc_idx] = 1.0;
                    row[n_vars] = p.x as f64;
                    row[n_vars + 1] = p.y as f64;
                }
                Instruction::From(delta, a) => {
                    row[loc_idx] = 1.0;
                    row[index[a]] -= 1.0;
                    row[n_vars] = delta.x as f64;
                    row[n_vars + 1] = delta.y as f64;
                }
                Instruction::Between(a, b) => {
                    row[loc_idx] = 2.0;
                    row[index[a]] -= 1.0;
                    row[index[b]] -= 1.0;
                }
            }
            rows.push(row);
        }
    }

    let n_rows = rows.len();
    let mut pivot_row_of_col = vec![None; n_vars];
    let mut current = 0;

    for col in 0..n_vars {
        let pivot = (current..n_rows)
            .max_by(|&r1, &r2| rows[r1][col].abs().total_cmp(&rows[r2][col].abs()));
        let Some(pivot) = pivot else { continue };
        if rows[pivot][col].abs() < PIVOT_EPSILON {
            continue; // no usable pivot in this column; leave the variable undetermined
        }

        rows.swap(current, pivot);

        let pivot_val = rows[current][col];
        for value in &mut rows[current] {
            *value /= pivot_val;
        }

        let (before, rest) = rows.split_at_mut(current);
        let (pivot_row, after) = rest.split_at_mut(1);
        let pivot_row = &pivot_row[0];
        for row in before.iter_mut().chain(after.iter_mut()) {
            let factor = row[col];
            if factor == 0.0 {
                continue;
            }
            for (cell, &p) in row.iter_mut().zip(pivot_row.iter()) {
                *cell -= factor * p;
            }
        }

        pivot_row_of_col[col] = Some(current);
        current += 1;
    }

    index
        .into_iter()
        .filter_map(|(name, idx)| {
            let row = &rows[pivot_row_of_col[idx]?];
            // Only trust this row if every other variable's coefficient was
            // fully eliminated; a leftover nonzero means this name still
            // depends on an undetermined (free) variable elsewhere.
            let fully_determined = row[..n_vars]
                .iter()
                .enumerate()
                .all(|(c, &coeff)| c == idx || coeff.abs() < RESIDUAL_EPSILON);
            fully_determined.then(|| {
                let point = Point::new(row[n_vars].round() as i32, row[n_vars + 1].round() as i32);
                (name, point)
            })
        })
        .collect()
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
        let re_l = RE_LOCATION.get_or_init(|| Regex::new(r"^is at (\d+),(\d+)$").expect("regex should be valid"));
        let re_b =
            RE_BETWEEN.get_or_init(|| Regex::new(r"^is between ([A-Z]+) and ([A-Z]+)$").expect("regex should be valid"));
        let re_f =
            RE_FROM.get_or_init(|| Regex::new(r"^is ([+-]\d+),([+-]\d+) from ([A-Z]+)$").expect("regex should be valid"));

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

fn parse_input(input: &str) -> Result<HashMap<String, Vec<Instruction>>> {
    let grouped = input
        .lines()
        .map(|line| {
            let (location, instruction) = line
                .split_once(' ')
                .ok_or_else(|| anyhow!("malformed line: {line}"))?;
            Ok((location.parse()?, instruction.parse()?))
        })
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .into_group_map();
    Ok(grouped)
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
        assert_eq!(
            Instruction::from_str("is at 10606,13707").unwrap(),
            Location(Point::new(10606, 13707))
        );
        assert_eq!(
            Instruction::from_str("is +17,-161 from A").unwrap(),
            Instruction::From(Point::new(17, -161), "A".into())
        );
        assert_eq!(
            Instruction::from_str("is between E and B").unwrap(),
            Between("E".into(), "B".into())
        );
    }

    #[test]
    fn test_parse_input() {
        let input = parse_input(EXAMPLE).unwrap();

        assert_eq!(input["A"], vec![Location(Point::new(10606, 13707))]);
        assert_eq!(
            input["B"],
            vec![Instruction::From(Point::new(17, -161), "A".into())]
        );
        assert_eq!(
            input["C"],
            vec![Instruction::From(Point::new(-91, 60), "D".into())]
        );
        assert_eq!(input["E"], vec![Location(Point::new(10379, 13888))]);
        assert_eq!(
            input["G"],
            vec![Instruction::From(Point::new(0, 0), "H".into())]
        );
        assert_eq!(input["SHOVEL"], vec![Between("F".into(), "C".into())]);
        assert_eq!(input["F"], vec![Location(Point::new(9960, 13817))]);
        assert_eq!(input["D"], vec![Between("E".into(), "B".into())]);
        assert_eq!(input.len(), 8);
    }

    #[test]
    fn test_part1() {
        let graph = parse_input(EXAMPLE).unwrap();
        let resolved = resolve_locations(&graph);
        assert_eq!(
            get_resolved(&resolved, "SHOVEL").unwrap(),
            Point::new(10185, 13797)
        );
    }

    #[test]
    fn test_resolve_locations_uses_reverse_relations() {
        // HIDDEN has no definition of its own; it's only resolvable because
        // TARGET's *second* definition ("is at") combines with its "between"
        // definition to solve for it: HIDDEN = 2*TARGET - A = (20, 20).
        let input = "A is at 0,0\nTARGET is between A and HIDDEN\nTARGET is at 10,10";
        let graph = parse_input(input).unwrap();
        let resolved = resolve_locations(&graph);
        assert_eq!(resolved["HIDDEN"], Point::new(20, 20));
    }
}
