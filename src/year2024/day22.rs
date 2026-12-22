//! Advent of Code 2024 Day 22
//!
//! Link: <https://adventofcode.com/2024/day/22>

use anyhow::{Context, Result};

/// Pruning takes a secret modulo 2^24, which is the same as keeping its low 24 bits.
const PRUNE_MASK: u64 = (1 << 24) - 1;
/// Number of new secret numbers each buyer generates in a day.
const STEPS: usize = 2000;

pub fn main(input: &str) -> Result<(u64, u64)> {
    let secrets = parse_input(input)?;

    // TODO: part 2 once it's unlocked.
    Ok((sum_of_secrets(&secrets, STEPS), 0))
}

/// Parses each buyer's initial secret number, one per line.
fn parse_input(input: &str) -> Result<Vec<u64>> {
    input
        .lines()
        .map(|line| {
            line.parse()
                .with_context(|| format!("Invalid secret number {line:?}"))
        })
        .collect()
}

/// Mixes `value` into `secret` (a bitwise XOR).
fn mix(secret: u64, value: u64) -> u64 {
    secret ^ value
}

/// Prunes `secret` by taking it modulo 2^24.
fn prune(secret: u64) -> u64 {
    secret & PRUNE_MASK
}

/// Returns the next secret number in the sequence:
///
/// 1. Multiply by 64, mix the result in, then prune.
/// 2. Divide by 32 (rounding down), mix the result in, then prune.
/// 3. Multiply by 2048, mix the result in, then prune.
fn next_secret(secret: u64) -> u64 {
    let secret = prune(mix(secret, secret << 6));
    // No prune needed: the secret is already below 2^24, and shifting right
    // then mixing can't set a higher bit.
    let secret = mix(secret, secret >> 5);
    prune(mix(secret, secret << 11))
}

/// Returns the secret number after `steps` new ones have been generated.
fn nth_secret(secret: u64, steps: usize) -> u64 {
    (0..steps).fold(secret, |secret, _| next_secret(secret))
}

/// Adds up each buyer's secret number after `steps` new ones.
fn sum_of_secrets(secrets: &[u64], steps: usize) -> u64 {
    secrets
        .iter()
        .map(|&secret| nth_secret(secret, steps))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "1\n10\n100\n2024";

    #[test]
    fn parses_example() {
        assert_eq!(parse_input(EXAMPLE).unwrap(), vec![1, 10, 100, 2024]);
    }

    #[test]
    fn rejects_invalid_secret() {
        assert!(parse_input("12\nabc").is_err());
    }

    #[test]
    fn mixes_with_xor() {
        assert_eq!(mix(42, 15), 37);
    }

    #[test]
    fn prunes_to_modulus() {
        assert_eq!(prune(100_000_000), 16_113_920);
    }

    #[test]
    fn generates_next_ten_secrets() {
        let expected = [
            15_887_950, 16_495_136, 527_345, 704_524, 1_553_684, 12_683_156, 11_100_544,
            12_249_484, 7_753_432, 5_908_254,
        ];
        let mut secret = 123;
        for want in expected {
            secret = next_secret(secret);
            assert_eq!(secret, want);
        }
    }

    #[test]
    fn finds_2000th_secret_for_each_buyer() {
        assert_eq!(nth_secret(1, STEPS), 8_685_429);
        assert_eq!(nth_secret(10, STEPS), 4_700_978);
        assert_eq!(nth_secret(100, STEPS), 15_273_692);
        assert_eq!(nth_secret(2024, STEPS), 8_667_524);
    }

    #[test]
    fn part1_example() {
        let secrets = parse_input(EXAMPLE).unwrap();
        assert_eq!(sum_of_secrets(&secrets, STEPS), 37_327_623);
    }
}
