/// A registered day: its year, day number and a wrapper around its `main`
/// that turns both answers into strings.
pub struct Solution {
    pub year: u32,
    pub day: u32,
    pub wrapper: fn(&str) -> anyhow::Result<(String, String)>,
}

pub mod utils;
pub mod year2024;
pub mod year2025;
pub mod year2026;

/// Declares each `dayNN` module of a year and a `get_solutions` function
/// listing them for the runner and benchmarks.
///
/// ```ignore
/// register_year!(2024, day01, day02);
/// ```
#[macro_export]
macro_rules! register_year {
    ($year:expr, $($day_mod:ident),*) => {
        $(pub mod $day_mod;)*

        pub fn get_solutions() -> Vec<$crate::Solution> {
            vec![
                $(
                    $crate::Solution {
                        year: $year,
                        day: stringify!($day_mod)
                            .strip_prefix("day")
                            .and_then(|day| day.parse().ok())
                            .expect("day modules should be named dayNN"),
                        wrapper: |input| {
                            self::$day_mod::main(input)
                                .map(|(part1, part2)| (part1.to_string(), part2.to_string()))
                        },
                    }
                ),*
            ]
        }
    };
}
