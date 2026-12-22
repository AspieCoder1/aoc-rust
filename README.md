# Advent of Code in Rust

Collection of my solutions to [Advent of Code](https://adventofcode.com/) written in Rust.

| Year | Stars |
|------|-------|
| 2024 | ⭐ 50 |
| 2025 | ⭐ 24 |
| 2026 | ⭐ 24 |

## Running

Puzzle inputs aren't committed (Advent of Code asks people not to share them).
Put each one at `input/yearYYYY/dayDD.txt`, for example
`input/year2024/day05.txt`. Then run everything, a year, or a single day:

```sh
cargo run --release                        # every year
cargo run --release -- --year 2024         # one year
cargo run --release -- --year 2024 --day 5 # one day
```

Use `--release`: debug builds are many times slower, so their timings are
meaningless (the runner warns about this).

The runner prints a table with one line per day: its time and both answers.
Runs covering several years add a total under each year. The summary at the
end shows the total stars and time, and the three slowest days. Timings are
coloured green under 100 ms, yellow under 1 s and red above.
Days without an input file are skipped with a warning. If any day returns an
error, the runner exits with status 1, so it can be used in scripts. Output can
be piped or redirected, for example `cargo run --release -- --year 2024 > results.txt`.

## Tests

Each day has tests against the puzzle's examples:

```sh
cargo test                   # all tests
cargo test year2024::day05   # one day
cargo test -- --ignored      # tests that need the real (uncommitted) inputs
```

CI runs `cargo fmt --check`, Clippy with warnings as errors, and the tests on
every push to `main`.

## Benchmarks

Benchmarks use [Criterion](https://github.com/bheisler/criterion.rs):

```sh
cargo bench --bench aoc_bench   # every day that has an input file
cargo bench --bench grid_bench  # also dsu_bench, point_bench,
                                # interval_tree_bench, simplex_bench
```

## Layout

```
src/
  main.rs         the runner
  lib.rs          the Solution type and the register_year! macro
  utils/          shared helpers: Grid, Point, DisjointSet, IntervalTree, simplex LP solver
  year2024/       one file per day, plus mod.rs registering them
  year2025/
  year2026/
benches/          Criterion benchmarks
input/            puzzle inputs (git-ignored)
```

### Adding a day

1. Create `src/yearYYYY/dayDD.rs` with
   `pub fn main(input: &str) -> anyhow::Result<(A, B)>`, where both answers
   implement `Display`.
2. Add `dayDD` to the `register_year!` list in `src/yearYYYY/mod.rs`.
3. Save the input as `input/yearYYYY/dayDD.txt`.
