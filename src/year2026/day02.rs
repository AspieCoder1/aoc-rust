//! Advent of Code 2026 Day 2
//!
//! Link: <https://adventofcode.com/2026/day/2>

use anyhow::{Result, bail};

pub fn main(input: &str) -> Result<(usize, usize)> {
    let input = parse_input(input)?;

    Ok((part1(&input), part2(&input)))
}

const RED: usize = 0;

fn parse_input(input: &str) -> Result<Vec<usize>> {
    input
        .chars()
        .map(|c| {
            Ok(match c {
                'r' => RED,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => bail!("Invalid colour {c:?}"),
            })
        })
        .collect()
}

/// Total distance travelled visiting each colour in order, moving forwards
/// around the colour cycle from red.
fn part1(input: &[usize]) -> usize {
    input
        .iter()
        .scan(RED, |pos, &waypoint| {
            let jump = circular_distance(*pos, waypoint);
            *pos = waypoint;
            Some(jump)
        })
        .sum()
}

/// Distance travelling forward around the 6-colour cycle from `from` to `to`,
/// where landing back on `from` costs a full lap (6) rather than 0.
fn circular_distance(from: usize, to: usize) -> usize {
    let diff = (to as isize - from as isize).rem_euclid(6);
    if diff == 0 { 6 } else { diff as usize }
}

/// Sum of the maximum possible circular distance travelled, given freedom to
/// reorder the input colours however we like.
///
/// Greedily moving to whichever remaining colour is currently farthest away
/// is safe here because, from any fixed position, the 6 colours map
/// bijectively onto distances `1..=6` - there are never ties to break, so
/// "farthest available" is always a well-defined, unambiguous choice.
fn part2(input: &[usize]) -> usize {
    let mut counts = [0usize; 6];
    for &colour in input {
        counts[colour] += 1;
    }

    let mut pos = RED;
    let mut total = 0;
    for _ in 0..input.len() {
        let next = (0..6)
            .filter(|colour| counts[*colour] > 0)
            .max_by_key(|&colour| circular_distance(pos, colour))
            .expect("Count shouldn't be exhausted before loop ends");
        total += circular_distance(pos, next);
        counts[next] -= 1;
        pos = next;
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_part1() {
        let cases: &[(&str, usize)] = &[
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for (input, expected) in cases {
            let parsed = parse_input(input).unwrap();
            assert_eq!(
                part1(&parsed),
                *expected,
                "part1 failed for input: {input:?}"
            );
        }
    }

    #[test]
    fn test_part2() {
        let cases: &[(&str, usize)] = &[
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (input, expected) in cases {
            let parsed = parse_input(input).unwrap();
            assert_eq!(
                part2(&parsed),
                *expected,
                "part2 failed for input: {input:?}"
            );
        }
    }
}
