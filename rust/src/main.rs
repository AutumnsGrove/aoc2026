//! aoc2026 — Advent of Code 2026. Every star, whole process under one second.
//!
//! The rule (AGENTS.md): `time ./target/release/aoc2026 all` has to stay under
//! one second for all fifty answers, including reading every input off disk.
//!
//! Three commands:
//!
//! ```text
//! aoc2026 all            every day, in buffered order, one write
//! aoc2026 1              a single day, for while you are solving it
//! aoc2026 bench          best-of-N timings per part, plus the whole pipeline
//! ```

mod bench;
mod days;
mod input;

use std::fmt::Write as _;
use std::io::Write as _;
use std::process::ExitCode;
use std::time::{Duration, Instant};

const USAGE: &str = "\
aoc2026 — Advent of Code 2026

usage:
  aoc2026 all             solve every day and print the answers
  aoc2026 <1..25>         solve one day
  aoc2026 bench [1..25]   time repeated runs, best of N
  aoc2026 wall [runs]     time the whole process from outside, best of runs

inputs live in inputs/dayNN.txt and are never committed.";

/// How many times `bench` repeats each measurement. Best-of-N, so this only
/// costs wall-clock time, never accuracy.
const BENCH_ITERS: u32 = 200;

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = raw.iter().map(String::as_str).collect();

    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("aoc2026: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[&str]) -> Result<(), String> {
    match args {
        [] | ["help"] | ["-h"] | ["--help"] => {
            println!("{USAGE}");
            Ok(())
        }
        ["all"] => {
            let started = Instant::now();
            let output = run_pipeline(days::DAYS)?;
            emit(&output)?;
            report(started.elapsed());
            Ok(())
        }
        ["bench"] => bench_days(days::DAYS),
        ["wall"] => wall(20),
        ["wall", runs] => wall(
            runs.parse()
                .map_err(|_| format!("`{runs}` is not a number of runs"))?,
        ),
        [day] => {
            let day = days::find(parse_day(day)?)?;
            let started = Instant::now();
            let output = run_pipeline(std::slice::from_ref(day))?;
            emit(&output)?;
            report(started.elapsed());
            Ok(())
        }
        ["bench", day] => {
            let day = days::find(parse_day(day)?)?;
            bench_days(std::slice::from_ref(day))
        }
        other => Err(format!("unknown command `{}`\n\n{USAGE}", other.join(" "))),
    }
}

fn parse_day(text: &str) -> Result<u8, String> {
    match text.parse::<u8>() {
        Ok(day) if (1..=25).contains(&day) => Ok(day),
        _ => Err(format!("`{text}` is not a day — expected 1 through 25")),
    }
}

/// Read every input, solve every requested day, and format the answers into one
/// string. Nothing is printed here: one buffered write at the end is cheaper
/// than fifty `println!` calls fighting over the stdout lock, and it keeps the
/// pipeline benchable without a terminal in the loop.
fn run_pipeline(days: &[days::Day]) -> Result<String, String> {
    let mut out = String::with_capacity(64 * days.len());

    for day in days {
        let bytes = input::read(day.number)?;
        let part1 = (day.part1)(&bytes);
        let part2 = day.part2.map(|part2| part2(&bytes));

        match part2 {
            Some(part2) => {
                let _ = writeln!(
                    out,
                    "day {:02}  part 1: {part1}  part 2: {part2}",
                    day.number
                );
            }
            None => {
                let _ = writeln!(out, "day {:02}  part 1: {part1}  part 2: —", day.number);
            }
        }
    }

    Ok(out)
}

/// One write for all the answers. `println!` takes the stdout lock and flushes
/// per line, which at fifty answers is fifty locks and fifty syscalls.
fn emit(output: &str) -> Result<(), String> {
    std::io::stdout()
        .write_all(output.as_bytes())
        .map_err(|err| format!("cannot write to stdout: {err}"))
}

/// Report the time spent so far on stderr, so stdout stays pipeable and diffable.
/// This is a hint for tuning; the number that counts is `time ./target/release/aoc2026 all`.
fn report(elapsed: Duration) {
    eprintln!(
        "spent {:>9} (target: under 1 s for `all`)",
        bench::format(elapsed)
    );
}

fn bench_days(days: &[days::Day]) -> Result<(), String> {
    let mut total = std::time::Duration::ZERO;
    let mut out = String::new();

    for day in days {
        let bytes = input::read(day.number)?;

        let (took1, answer1) = bench::best(BENCH_ITERS, || (day.part1)(&bytes));
        total += took1;
        let _ = writeln!(
            out,
            "day {:02}  part 1  {:>9}  {answer1}",
            day.number,
            bench::format(took1)
        );

        if let Some(part2) = day.part2 {
            let (took2, answer2) = bench::best(BENCH_ITERS, || part2(&bytes));
            total += took2;
            let _ = writeln!(
                out,
                "         part 2  {:>9}  {answer2}",
                bench::format(took2)
            );
        }
    }

    let (pipeline, _) = bench::best(BENCH_ITERS, || {
        run_pipeline(days).map(|s| s.len()).unwrap_or(0)
    });

    let _ = writeln!(out, "sum of bests   {:>9}", bench::format(total));
    let _ = writeln!(
        out,
        "pipeline       {:>9}  (read every input, solve, format)",
        bench::format(pipeline)
    );

    print!("{out}");
    Ok(())
}

/// The rule, with a clock sharp enough to see it: spawn the real binary `runs`
/// times and report the fastest and the middle of the pack.
fn wall(runs: u32) -> Result<(), String> {
    let (best, median) = bench::wall(runs, &["all"])?;
    println!("runs    {runs}");
    println!("best    {:>9}", bench::format(best));
    println!("median  {:>9}", bench::format(median));
    Ok(())
}
