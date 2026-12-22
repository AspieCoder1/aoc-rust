//! Advent of Code 2024 Day 25
//!
//! Link: <https://adventofcode.com/2024/day/25>

use anyhow::{Result, bail, ensure};
use itertools::Itertools;

/// Number of pin columns in every schematic.
const COLUMNS: usize = 5;
/// Number of rows in every schematic, including the full top or bottom row.
const ROWS: usize = 7;

/// A schematic as a bitmask: one bit per cell, row by row, set where the cell
/// is `#`. A key fits a lock exactly when no cell is filled in both.
type Mask = u64;

pub fn main(input: &str) -> Result<(usize, usize)> {
    let (locks, keys) = parse_input(input)?;

    // Day 25 has no second puzzle: its second star comes from finishing the
    // other 49.
    Ok((count_fits(&locks, &keys), 0))
}

/// A schematic, read as either a lock or a key.
#[derive(Debug, PartialEq, Eq)]
enum Schematic {
    /// Top row filled: pins hang down from the top.
    Lock(Mask),
    /// Bottom row filled: the key's shape rises from the bottom.
    Key(Mask),
}

/// Parses the schematics, separated by blank lines, into locks and keys.
fn parse_input(input: &str) -> Result<(Vec<Mask>, Vec<Mask>)> {
    let mut locks = Vec::new();
    let mut keys = Vec::new();
    for block in input.split("\n\n") {
        match parse_schematic(block)? {
            Schematic::Lock(mask) => locks.push(mask),
            Schematic::Key(mask) => keys.push(mask),
        }
    }
    Ok((locks, keys))
}

/// Parses one schematic, checking its size and whether it's a lock or a key.
fn parse_schematic(block: &str) -> Result<Schematic> {
    let rows: Vec<&[u8]> = block.lines().map(str::as_bytes).collect();
    ensure!(
        rows.len() == ROWS && rows.iter().all(|row| row.len() == COLUMNS),
        "Schematic should be {COLUMNS} wide and {ROWS} tall:\n{block}"
    );
    ensure!(
        rows.concat()
            .iter()
            .all(|&cell| cell == b'#' || cell == b'.'),
        "Schematic should only contain '#' and '.':\n{block}"
    );

    let is_full = |row: &[u8]| row.iter().all(|&cell| cell == b'#');
    if is_full(rows[0]) {
        Ok(Schematic::Lock(mask(&rows)))
    } else if is_full(rows[ROWS - 1]) {
        Ok(Schematic::Key(mask(&rows)))
    } else {
        bail!("Schematic should have a full top or bottom row:\n{block}")
    }
}

/// Packs the schematic's cells into a [`Mask`], shifting in one bit per cell.
fn mask(rows: &[&[u8]]) -> Mask {
    rows.iter()
        .flat_map(|row| row.iter())
        .fold(0, |mask, &cell| mask << 1 | Mask::from(cell == b'#'))
}

/// Returns whether `key` fits `lock`: no cell is filled in both.
///
/// This is the same as the heights in every column adding up to at most 5.
/// The full top row only overlaps the key's empty top row, and the full
/// bottom row only the lock's empty bottom row.
fn fits(lock: Mask, key: Mask) -> bool {
    lock & key == 0
}

/// Counts the lock and key pairs that fit together.
fn count_fits(locks: &[Mask], keys: &[Mask]) -> usize {
    locks
        .iter()
        .cartesian_product(keys)
        .filter(|&(&lock, &key)| fits(lock, key))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
#####
.####
.####
.####
.#.#.
.#...
.....

#####
##.##
.#.##
...##
...#.
...#.
.....

.....
#....
#....
#...#
#.#.#
#.###
#####

.....
.....
#.#..
###..
###.#
###.#
#####

.....
.....
.....
#....
#.#..
#.#.#
#####";

    #[test]
    fn test_rejects_invalid_schematics() {
        // Too short.
        assert!(parse_schematic("#####\n.....").is_err());
        // Neither the top nor the bottom row is full.
        assert!(parse_schematic(".....\n#####\n.....\n.....\n.....\n.....\n.....").is_err());
        // An unknown character.
        assert!(parse_schematic("#####\n.###x\n.....\n.....\n.....\n.....\n.....").is_err());
    }

    /// A lock whose first pin reaches all the way down: height 5.
    const LONG_PIN_LOCK: &str = "#####\n#....\n#....\n#....\n#....\n#....\n.....";
    /// A key that's flat: height 0 in every column.
    const FLAT_KEY: &str = ".....\n.....\n.....\n.....\n.....\n.....\n#####";
    /// A key with height 1 in the first column.
    const RAISED_KEY: &str = ".....\n.....\n.....\n.....\n.....\n#....\n#####";

    #[test]
    fn test_parses_locks_and_keys() {
        let (locks, keys) = parse_input(EXAMPLE).unwrap();
        assert_eq!(locks.len(), 2);
        assert_eq!(keys.len(), 3);
    }

    #[test]
    fn test_masks_mark_filled_cells() {
        // The first lock's pins are 0,5,3,4,3: 15 cells, plus 5 in its top row.
        let Schematic::Lock(mask) = parse_schematic(EXAMPLE.split("\n\n").next().unwrap()).unwrap()
        else {
            panic!("should be a lock");
        };
        assert_eq!(mask.count_ones(), 20);
        // The top-left cell is the highest of the 35 bits.
        assert_eq!(mask >> 34, 1);
    }

    #[test]
    fn test_checks_each_pair() {
        let (locks, keys) = parse_input(EXAMPLE).unwrap();
        assert!(!fits(locks[0], keys[0]), "overlap in the last column");
        assert!(!fits(locks[0], keys[1]), "overlap in the second column");
        assert!(fits(locks[0], keys[2]));

        assert!(!fits(locks[1], keys[0]), "overlap in the first column");
        assert!(fits(locks[1], keys[1]));
        assert!(fits(locks[1], keys[2]));
    }

    #[test]
    fn test_exactly_full_column_fits() {
        let mask = |text| match parse_schematic(text).unwrap() {
            Schematic::Lock(mask) | Schematic::Key(mask) => mask,
        };
        // 5 + 0 fills the column exactly without overlapping.
        assert!(fits(mask(LONG_PIN_LOCK), mask(FLAT_KEY)));
        assert!(!fits(mask(LONG_PIN_LOCK), mask(RAISED_KEY)));
    }

    #[test]
    fn test_part1_example() {
        let (locks, keys) = parse_input(EXAMPLE).unwrap();
        assert_eq!(count_fits(&locks, &keys), 3);
    }
}
