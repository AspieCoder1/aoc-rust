//! Advent of Code 2024 Day 2
//!
//! Link: <https://adventofcode.com/2024/day/2>

use anyhow::{Context, Result};

pub fn main(input: &str) -> Result<(usize, usize)> {
    let input = parse_input(input)?;

    Ok((part1(&input), part2(&input)))
}

fn parse_input(input: &str) -> Result<Vec<Vec<i32>>> {
    input
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|level| {
                    level
                        .parse()
                        .with_context(|| format!("Invalid level {level:?}"))
                })
                .collect()
        })
        .collect()
}

/// Number of safe reports.
fn part1(input: &[Vec<i32>]) -> usize {
    let mut safe_reports = 0;
    for report in input {
        safe_reports += check_report_is_safe(report) as usize;
    }
    safe_reports
}

/// Number of reports that are safe, or become safe when one level is removed.
fn part2(input: &[Vec<i32>]) -> usize {
    let mut safe_reports = 0;
    for report in input {
        if check_report_is_safe(report) {
            safe_reports += 1;
            continue;
        }

        // Otherwise try removing each level to see if that is valid, without
        // allocating a new report per attempt.
        for i in 0..report.len() {
            if check_report_is_safe_without_index(report, i) {
                safe_reports += 1;
                break;
            }
        }
    }
    safe_reports
}

fn check_report_is_safe(report: &[i32]) -> bool {
    let diffs = report
        .windows(2)
        .map(|chunk| chunk[0] - chunk[1])
        .collect::<Vec<_>>();
    let invalid_changes = diffs.iter().by_ref().any(|&x| x.abs() == 0 || 3 < x.abs());
    let all_pos_changes = diffs.iter().by_ref().all(|&x| x > 0);
    let all_neg_changes = diffs.iter().by_ref().all(|&x| x < 0);

    !invalid_changes && (all_pos_changes || all_neg_changes)
}

/// Same safety check as [`check_report_is_safe`], but over `report` with the
/// level at `skip` removed - skipping it via an iterator instead of cloning
/// the report into a new, shorter `Vec` for every index tried.
fn check_report_is_safe_without_index(report: &[i32], skip: usize) -> bool {
    let mut levels = report
        .iter()
        .enumerate()
        .filter(|&(i, _)| i != skip)
        .map(|(_, &level)| level);

    let Some(mut prev) = levels.next() else {
        return true;
    };
    let mut increasing = None;
    for level in levels {
        let diff = prev - level;
        if diff == 0 || diff.abs() > 3 {
            return false;
        }

        let is_increasing = diff > 0;
        match increasing {
            None => increasing = Some(is_increasing),
            Some(dir) if dir != is_increasing => return false,
            _ => {}
        }
        prev = level;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
7 6 4 2 1
1 2 7 8 9
9 7 6 2 1
1 3 2 4 5
8 6 4 4 1
1 3 6 7 9";

    #[test]
    fn test_part1() {
        let input = parse_input(EXAMPLE).unwrap();
        let part1 = part1(&input);
        assert_eq!(part1, 2);
    }

    #[test]
    fn test_part2() {
        let input = parse_input(EXAMPLE).unwrap();
        assert_eq!(part2(&input), 4);
    }
}
