use clap::Parser;
use colored::{ColoredString, Colorize};
use indicatif::{ProgressBar, ProgressDrawTarget, ProgressStyle};
use std::fs;
use std::io::IsTerminal;
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use aoc::{Solution, year2024, year2025, year2026};

#[derive(Parser, Debug)]
#[command(version, about = "🎄 Advent of Code Dashboard")]
struct Args {
    #[arg(short, long)]
    year: Option<u32>,
    #[arg(short, long)]
    day: Option<u32>,
}

/// Width of the results table's time column, enough for e.g. `1234.5ms`.
const TIME_WIDTH: usize = 9;
/// Width of the Part 1 column: enough for every answer so far, the longest
/// being 2024 day 17's 17-character output. A longer answer pushes the rest
/// of its own line over rather than being cut off.
const ANSWER_WIDTH: usize = 18;
/// Width of the final summary block. Its widest lines are the slowest days,
/// `    YYYY Day DD  ` (17 columns) followed by a time column.
const SUMMARY_WIDTH: usize = 17 + TIME_WIDTH;
/// Columns taken by a summary label: a 2-column emoji, a space and the label
/// padded to 7, leaving the rest of `SUMMARY_WIDTH` for the right-aligned
/// value.
const LABEL_WIDTH: usize = 10;

/// How a single day's run ended.
enum Outcome {
    Solved(Duration),
    MissingInput,
    Failed(Duration),
}

fn main() -> ExitCode {
    let args = Args::parse();

    // 1. Pretty Header
    println!(
        "\n{}",
        " ❄  ADVENT OF CODE RUNNER  ❄ ".bold().white().on_blue()
    );
    println!("{}", "=".repeat(32).blue());
    if cfg!(debug_assertions) {
        println!(
            "{}",
            "⚠ Debug build: timings aren't representative, use --release".yellow()
        );
    }

    let all_solutions: Vec<Solution> = [
        year2024::get_solutions(),
        year2025::get_solutions(),
        year2026::get_solutions(),
    ]
    .into_iter()
    .flatten()
    .filter(|s| args.year.is_none_or(|y| y == s.year))
    .filter(|s| args.day.is_none_or(|d| d == s.day))
    .collect();

    if all_solutions.is_empty() {
        println!("{}", "  No solutions matched your filters.".dimmed());
        return ExitCode::FAILURE;
    }

    // The progress bar only makes sense in a terminal. When the output is piped
    // or redirected, it is hidden and results are printed directly instead.
    let pb = if std::io::stdout().is_terminal() {
        ProgressBar::with_draw_target(
            Some(all_solutions.len() as u64),
            ProgressDrawTarget::stdout(),
        )
    } else {
        ProgressBar::hidden()
    };

    // 2. Prettier Bar Style
    pb.set_style(
        ProgressStyle::with_template(
            "{spinner:.magenta} {elapsed_precise} [{bar:30.white/blue}] {pos}/{len} {msg}",
        )
        .expect("hardcoded progress bar template is valid")
        .progress_chars("❄- "), // Using a snowflake as the progress char
    );

    let mut total_stars = 0;
    let mut total_duration = Duration::ZERO;
    let mut failures = 0;
    let mut solved_times = Vec::new();
    let mut current_year = None;
    // Per-year subtotals are only shown when the run covers several years.
    let multiple_years = all_solutions
        .first()
        .zip(all_solutions.last())
        .is_some_and(|(first, last)| first.year != last.year);
    let mut year_stars = 0;
    let mut year_duration = Duration::ZERO;

    for solution in all_solutions {
        // Grouping by Year
        if current_year != Some(solution.year) {
            if multiple_years && current_year.is_some() {
                print_year_total(&pb, year_stars, year_duration);
            }
            year_stars = 0;
            year_duration = Duration::ZERO;
            current_year = Some(solution.year);
            print_line(
                &pb,
                format!(
                    "\n📅 {}\n{}",
                    solution.year.to_string().bold().underline().blue(),
                    format!(
                        "  {:<6}  {:>TIME_WIDTH$}  {:<ANSWER_WIDTH$}  {}",
                        "Day", "Time", "Part 1", "Part 2"
                    )
                    .dimmed()
                ),
            );
        }

        pb.set_message(format!("Day {:02}", solution.day));

        match run_solution(&solution, &pb) {
            Outcome::Solved(duration) => {
                year_stars += 2;
                year_duration += duration;
                total_stars += 2;
                total_duration += duration;
                solved_times.push((solution.year, solution.day, duration));
            }
            Outcome::MissingInput => {}
            Outcome::Failed(duration) => {
                failures += 1;
                year_duration += duration;
                total_duration += duration;
            }
        }
        pb.inc(1);
    }
    if multiple_years {
        print_year_total(&pb, year_stars, year_duration);
    }

    pb.finish_and_clear();

    // 3. Final Summary Table-style
    let value_width = SUMMARY_WIDTH - LABEL_WIDTH;
    let rule = "─".repeat(SUMMARY_WIDTH).magenta();
    println!("\n{}", "📊 FINAL STATS".bold().magenta());
    println!("{rule}");
    println!(
        "⭐ {:<7}{}",
        "Stars:",
        format!("{total_stars:>value_width$}").yellow().bold()
    );
    println!(
        "🕓 {:<7}{}",
        "Time:",
        format_duration(total_duration, value_width).bold()
    );
    if failures > 0 {
        println!(
            "❌ {:<7}{}",
            "Failed:",
            format!("{failures:>value_width$}").red().bold()
        );
    }
    if solved_times.len() > 1 {
        solved_times.sort_unstable_by_key(|&(_, _, duration)| std::cmp::Reverse(duration));
        println!("🐢 Slowest:");
        for (year, day, duration) in solved_times.iter().take(3) {
            println!(
                "    {year} Day {day:02}  {}",
                format_duration(*duration, TIME_WIDTH)
            );
        }
    }
    println!("{rule}\n");

    if failures > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Prints a year's stars and time under its table.
fn print_year_total(pb: &ProgressBar, stars: u32, duration: Duration) {
    print_line(
        pb,
        format!(
            "  {:<6}  {}  {}",
            "Total".dimmed(),
            format_duration(duration, TIME_WIDTH),
            format!("⭐ {stars}").yellow()
        ),
    );
}

/// Prints above the progress bar, or directly when the bar is hidden (in which
/// case indicatif would silently drop the line).
fn print_line(pb: &ProgressBar, line: String) {
    if pb.is_hidden() {
        println!("{line}");
    } else {
        pb.println(line);
    }
}

fn run_solution(sol: &Solution, pb: &ProgressBar) -> Outcome {
    let path_str = format!("input/year{}/day{:02}.txt", sol.year, sol.day);
    let Ok(data) = fs::read_to_string(Path::new(&path_str)) else {
        print_line(
            pb,
            format!(
                "  Day {:02}  {:>TIME_WIDTH$}  {}",
                sol.day,
                "",
                "⚠ Input missing".dimmed()
            ),
        );
        return Outcome::MissingInput;
    };

    let start = Instant::now();
    let result = (sol.wrapper)(&data);
    let elapsed = start.elapsed();

    let (p1, p2) = match result {
        Ok(parts) => parts,
        Err(e) => {
            print_line(
                pb,
                format!(
                    "  Day {:02}  {}  {}",
                    sol.day,
                    format_duration(elapsed, TIME_WIDTH),
                    format!("⚠ Error: {e:#}").red()
                ),
            );
            return Outcome::Failed(elapsed);
        }
    };

    print_line(
        pb,
        format!(
            "  Day {:02}  {}  {}  {}",
            sol.day,
            format_duration(elapsed, TIME_WIDTH),
            format!("{p1:<ANSWER_WIDTH$}").bold(),
            p2.bold(),
        ),
    );

    Outcome::Solved(elapsed)
}

/// Formats a duration in a suitable unit, right-aligned to `width` and
/// colour-coded by how slow it is (heatmap style).
fn format_duration(d: Duration, width: usize) -> ColoredString {
    colour_by_duration(format!("{:>width$}", format!("{d:.1?}")), d)
}

/// Colours `text` green, yellow or red depending on how slow `d` is.
///
/// Padding is applied before colouring, since the colour codes would otherwise
/// count towards the width.
fn colour_by_duration(text: String, d: Duration) -> ColoredString {
    if d < Duration::from_millis(100) {
        text.green()
    } else if d < Duration::from_secs(1) {
        text.yellow()
    } else {
        text.red()
    }
}
