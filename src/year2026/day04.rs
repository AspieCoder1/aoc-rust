//! Advent of Code 2026 Day 4
//!
//! Link: <https://adventofcode.com/2026/day/4>

use anyhow::Result;

pub fn main(input: &str) -> Result<(usize, usize)> {
    Ok((part1(input), part2(input)))
}

/// Could `barcode` have been produced by repeating a pattern of length `period`,
/// where `?` matches any colour?
fn matches_period(barcode: &str, period: usize) -> bool {
    let mut slots = vec!['?'; period];
    for (i, c) in barcode.chars().enumerate() {
        if c == '?' {
            continue;
        }

        let slot = &mut slots[i % period];
        if *slot == '?' {
            *slot = c;
        } else if *slot != c {
            return false;
        }
    }
    true
}

fn find_min_instructions(barcode: &str) -> usize {
    (1..=barcode.len())
        .find(|&period| matches_period(barcode, period))
        // period == barcode.len() always matches (each index maps to its
        // own slot), so the range always finds something.
        .expect("a full-length period always matches")
}

/// Sum of each barcode's fewest instructions: the shortest repeating
/// pattern that could have produced it.
fn part1(input: &str) -> usize {
    input.lines().map(find_min_instructions).sum()
}

/// Fewest instructions for the whole input read as one continuous barcode.
fn part2(input: &str) -> usize {
    // Part 2 treats every line as one continuous barcode rather than separate ones.
    let barcode = input.replace('\n', "");
    find_min_instructions(&barcode)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const EXAMPLE2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE2), 16);
    }
}
