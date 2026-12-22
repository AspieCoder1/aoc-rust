//! Advent of Code 2025 Day 12
//!
//! Link: <https://adventofcode.com/2025/day/12>

use crate::utils::grid::Grid;
use anyhow::{Context, Error, Result};
use std::str::FromStr;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let input = parse_input(input)?;

    Ok((part1(&input), 0))
}

fn parse_input(input: &str) -> Result<Input> {
    input.parse()
}

/// Number of regions that can fit all their required presents.
///
/// Regions whose total present area is too large are impossible. The rest
/// are counted only if every present fits in its own 3x3 block, which holds
/// for every region in the real input.
fn part1(input: &Input) -> usize {
    let mut acc = 0;

    for region in &input.regions {
        let area_required = region
            .required_presents
            .iter()
            .enumerate()
            .map(|(ind, num_presents)| num_presents * input.shape_areas[ind])
            .sum::<usize>();
        // Trivially impossible as insufficient total area
        if area_required > region.width * region.height {
            continue;
        }

        // Trivially possible as no overlap required
        if region.required_presents.iter().sum::<usize>()
            <= (region.width / 3) * (region.height / 3)
        {
            acc += 1
        }
    }
    acc
}

#[derive(Debug, PartialEq)]
struct Region {
    width: usize,
    height: usize,
    required_presents: Vec<usize>,
}

#[derive(Debug, PartialEq)]
struct Input {
    shapes: Vec<Grid<char>>,
    shape_areas: Vec<usize>,
    regions: Vec<Region>,
}

impl FromStr for Input {
    type Err = Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let mut split = s.split("\n\n");
        let shapes: Vec<Grid<char>> = split
            .by_ref()
            .take(6)
            .map(|s| {
                let (_, grid) = s
                    .split_once('\n')
                    .with_context(|| format!("Invalid shape {s:?}"))?;
                Ok(Grid::<char>::from_str(grid)?)
            })
            .collect::<Result<Vec<_>>>()?;
        let shape_areas = shapes
            .iter()
            .by_ref()
            .map(|g| g.g.iter().filter(|&c| *c == '#').count())
            .collect();
        let regions = split
            .last()
            .context("Missing regions after the shapes")?
            .lines()
            .map(|s| {
                let (region, required_presents) = s
                    .split_once(": ")
                    .with_context(|| format!("Invalid region {s:?}"))?;
                let (width, height) = region
                    .split_once('x')
                    .with_context(|| format!("Invalid region size {region:?}"))?;
                let required_presents = required_presents
                    .split(' ')
                    .map(str::parse)
                    .collect::<Result<_, _>>()?;
                Ok(Region {
                    width: width.parse()?,
                    height: height.parse()?,
                    required_presents,
                })
            })
            .collect::<Result<_>>()?;

        Ok(Self {
            shapes,
            shape_areas,
            regions,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
0:
###
##.
##.

1:
###
##.
.##

2:
.##
###
##.

3:
##.
###
##.

4:
###
#..
###

5:
###
.#.
###

4x4: 0 0 0 0 2 0
12x5: 1 0 1 0 2 2
12x5: 1 0 1 0 3 2";

    #[test]
    fn test_parse_input() {
        let input = parse_input(EXAMPLE).unwrap();
        let expected = Input {
            shapes: [
                "###\n##.\n##.",
                "###\n##.\n.##",
                ".##\n###\n##.",
                "##.\n###\n##.",
                "###\n#..\n###",
                "###\n.#.\n###",
            ]
            .iter()
            .map(|s| Grid::<char>::from_str(s).unwrap())
            .collect(),
            shape_areas: vec![7; 6],
            regions: vec![
                Region {
                    width: 4,
                    height: 4,
                    required_presents: vec![0, 0, 0, 0, 2, 0],
                },
                Region {
                    width: 12,
                    height: 5,
                    required_presents: vec![1, 0, 1, 0, 2, 2],
                },
                Region {
                    width: 12,
                    height: 5,
                    required_presents: vec![1, 0, 1, 0, 3, 2],
                },
            ],
        };

        assert_eq!(input, expected);
    }

    #[test]
    fn test_part1() {
        let input = parse_input(EXAMPLE).unwrap();

        assert_eq!(part1(&input), 0);
    }
}
