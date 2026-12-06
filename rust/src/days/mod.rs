//! Day registry.
//!
//! Each day is a module in this folder exposing `part1` and (once solved)
//! `part2`. Both take the raw input bytes and return the answer as a `u64`;
//! `&[u8]` rather than `&str` because puzzle input is ASCII and the fastest
//! parser is one that never re-validates what it already trusts.
//!
//! Parts stay separate functions. If a later tuning pass can share work between
//! the two, the module grows its own `solve` and the registry changes then —
//! not preemptively, because most days never need it.

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;

/// One solved day. `part2` is `None` until the code is written.
pub struct Day {
    pub number: u8,
    pub part1: fn(&[u8]) -> u64,
    pub part2: Option<fn(&[u8]) -> u64>,
}

/// Every implemented day, in order. Adding a day means adding one line here.
pub const DAYS: &[Day] = &[
    Day {
        number: 1,
        part1: day01::part1,
        part2: Some(day01::part2),
    },
    Day {
        number: 2,
        part1: day02::part1,
        part2: Some(day02::part2),
    },
    Day {
        number: 3,
        part1: day03::part1,
        part2: Some(day03::part2),
    },
    Day {
        number: 4,
        part1: day04::part1,
        part2: Some(day04::part2),
    },
    Day {
        number: 5,
        part1: day05::part1,
        part2: Some(day05::part2),
    },
    Day {
        number: 6,
        part1: day06::part1,
        part2: None,
    },
];

/// Look a day up by number, with an error worth reading.
pub fn find(number: u8) -> Result<&'static Day, String> {
    DAYS.iter()
        .find(|day| day.number == number)
        .ok_or_else(|| format!("day {number} is not implemented yet"))
}
