//! Advent of Code 2024 Day 22
//!
//! Link: <https://adventofcode.com/2024/day/22>

use anyhow::{Context, Result};
use rayon::prelude::*;

/// Pruning takes a secret modulo 2^24, which is the same as keeping its low 24 bits.
const PRUNE_MASK: u64 = (1 << 24) - 1;
/// Number of new secret numbers each buyer generates in a day.
const STEPS: usize = 2000;

/// Number of possible price changes: -9 to +9.
const CHANGES: usize = 19;
/// Number of possible windows of four price changes.
const WINDOW_KEYS: usize = CHANGES.pow(4);

pub fn main(input: &str) -> Result<(u64, u64)> {
    let secrets = parse_input(input)?;

    Ok(solve(&secrets, STEPS))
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

/// Returns a buyer's price: the ones digit of their secret number.
fn price(secret: u64) -> i64 {
    (secret % 10) as i64
}

/// Banana totals for a group of buyers, built up one buyer at a time.
struct Market {
    /// Bananas each window of four price changes would earn, by window key.
    totals: Vec<u64>,
    /// The last buyer to see each window. It's shared between buyers so it
    /// never needs clearing.
    seen: Vec<u32>,
    /// Number of buyers added so far, which also numbers them from 1.
    buyers: u32,
    /// Sum of each buyer's secret number after their last step, for part 1.
    secret_sum: u64,
}

impl Market {
    fn new() -> Self {
        Self {
            totals: vec![0; WINDOW_KEYS],
            seen: vec![0; WINDOW_KEYS],
            buyers: 0,
            secret_sum: 0,
        }
    }

    /// Walks a buyer's `steps` new secrets and, the first time each window of
    /// four price changes appears, adds the price at that point to its total.
    /// Later repeats of a window for the same buyer are ignored, as the monkey
    /// has already sold.
    fn add_buyer(&mut self, mut secret: u64, steps: usize) {
        self.buyers += 1;
        let buyer = self.buyers;
        let mut prev_price = price(secret);
        let mut key = 0;

        for i in 0..steps {
            secret = next_secret(secret);
            let new_price = price(secret);
            let change = (new_price + 9 - prev_price) as usize;
            key = (key * CHANGES + change) % WINDOW_KEYS;
            prev_price = new_price;

            let window_is_full = i >= 3;
            if window_is_full && self.seen[key] != buyer {
                self.seen[key] = buyer;
                self.totals[key] += new_price as u64;
            }
        }

        self.secret_sum += secret;
    }

    /// Combines two markets' results. The merged market's `seen` is no longer
    /// meaningful, so it should only be used to read the answers.
    fn merge(mut self, other: Self) -> Self {
        for (total, other_total) in self.totals.iter_mut().zip(other.totals) {
            *total += other_total;
        }
        self.buyers += other.buyers;
        self.secret_sum += other.secret_sum;
        self
    }

    /// Returns the most bananas a single window can earn across every buyer.
    fn most_bananas(&self) -> u64 {
        self.totals.iter().copied().max().unwrap_or_default()
    }
}

/// Solves both parts in one pass over the buyers: the sum of each buyer's
/// secret number after `steps` new ones, and the most bananas a single window
/// of four price changes can earn across every buyer.
///
/// Rayon splits the buyers between threads, each building its own [`Market`],
/// and the markets are merged at the end. Each market's arrays are large, so
/// the buyers are split into at most one group per thread.
fn solve(secrets: &[u64], steps: usize) -> (u64, u64) {
    let buyers_per_thread = secrets.len().div_ceil(rayon::current_num_threads());

    let market = secrets
        .par_iter()
        .with_min_len(buyers_per_thread)
        .fold(Market::new, |mut market, &secret| {
            market.add_buyer(secret, steps);
            market
        })
        .reduce(Market::new, Market::merge);

    (market.secret_sum, market.most_bananas())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "1\n10\n100\n2024";
    const PART2_EXAMPLE: &str = "1\n2\n3\n2024";

    /// Returns the secret number after `steps` new ones have been generated.
    fn nth_secret(secret: u64, steps: usize) -> u64 {
        (0..steps).fold(secret, |secret, _| next_secret(secret))
    }

    /// Turns four price changes, oldest first, into the key `Market` uses.
    fn key(changes: [i64; 4]) -> usize {
        changes
            .iter()
            .fold(0, |key, &change| key * CHANGES + (change + 9) as usize)
    }

    #[test]
    fn test_parses_example() {
        assert_eq!(parse_input(EXAMPLE).unwrap(), vec![1, 10, 100, 2024]);
    }

    #[test]
    fn test_rejects_invalid_secret() {
        assert!(parse_input("12\nabc").is_err());
    }

    #[test]
    fn test_mixes_with_xor() {
        assert_eq!(mix(42, 15), 37);
    }

    #[test]
    fn test_prunes_to_modulus() {
        assert_eq!(prune(100_000_000), 16_113_920);
    }

    #[test]
    fn test_generates_next_ten_secrets() {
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
    fn test_finds_2000th_secret_for_each_buyer() {
        assert_eq!(nth_secret(1, STEPS), 8_685_429);
        assert_eq!(nth_secret(10, STEPS), 4_700_978);
        assert_eq!(nth_secret(100, STEPS), 15_273_692);
        assert_eq!(nth_secret(2024, STEPS), 8_667_524);
    }

    #[test]
    fn test_part1_example() {
        let secrets = parse_input(EXAMPLE).unwrap();
        assert_eq!(solve(&secrets, STEPS).0, 37_327_623);
    }

    #[test]
    fn test_prices_are_ones_digits() {
        let prices: Vec<_> = std::iter::successors(Some(123), |&s| Some(next_secret(s)))
            .take(10)
            .map(price)
            .collect();
        assert_eq!(prices, vec![3, 0, 6, 5, 4, 4, 6, 4, 4, 2]);
    }

    #[test]
    fn test_adds_each_window_of_first_ten_prices() {
        // 9 new secrets give the first ten prices from the puzzle.
        let mut market = Market::new();
        market.add_buyer(123, 9);
        // Every price in these windows is above 0, so each one leaves a total.
        assert_eq!(market.totals.iter().filter(|&&total| total > 0).count(), 6);
        assert_eq!(market.totals[key([-1, -1, 0, 2])], 6);
    }

    #[test]
    fn test_only_counts_first_sale_per_buyer() {
        // For buyer 1 this window first appears at price 7, then again at 6.
        let mut market = Market::new();
        market.add_buyer(1, STEPS);
        assert_eq!(market.totals[key([-3, 1, 0, 0])], 7);
    }

    #[test]
    fn test_merging_matches_one_market() {
        let mut both = Market::new();
        both.add_buyer(1, STEPS);
        both.add_buyer(2, STEPS);

        let mut first = Market::new();
        first.add_buyer(1, STEPS);
        let mut second = Market::new();
        second.add_buyer(2, STEPS);
        let merged = first.merge(second);

        assert_eq!(merged.totals, both.totals);
        assert_eq!(merged.secret_sum, both.secret_sum);
        assert_eq!(merged.buyers, 2);
    }

    #[test]
    fn test_part2_example() {
        let secrets = parse_input(PART2_EXAMPLE).unwrap();
        assert_eq!(solve(&secrets, STEPS).1, 23);
    }
}
