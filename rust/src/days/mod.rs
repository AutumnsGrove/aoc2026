//! Day registry.
//!
//! Each day is a module in this folder exposing `part1` and (once solved)
//! `part2`. Both take the raw input bytes and return an `Answer` — a number on
//! most days, a pair of coordinates on day 6 and 7, a word on day 8 — over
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
pub mod day07;
pub mod day08;
pub mod day09;
pub mod day10;
pub mod day11;
pub mod day12;

use std::fmt;

/// One part's answer.
///
/// Every part returned a plain `u64` until day 6 asked for a pair of
/// coordinates. `AGENTS.md` says to change the signature deliberately when a day
/// genuinely needs something other than a number, rather than let conversion
/// creep into every day — so an answer is now one of the three things a puzzle
/// has actually asked for, and the printing code stays a single `{}`.
///
/// Day 8's password is the reason `Text` exists, and the reason this is no
/// longer `Copy`: a `String` is a heap allocation, so passing an answer around
/// moves it rather than duplicating it. Nothing wanted the copy.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Answer {
    /// The usual case: one number.
    Number(u64),
    /// A position, printed the way the puzzle asks for it: `47,30`, no space.
    Coords(i64, i64),
    /// A word, printed as it stands: day 8's password.
    Text(String),
}

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Answer::Number(value) => write!(f, "{value}"),
            Answer::Coords(first, second) => write!(f, "{first},{second}"),
            Answer::Text(word) => write!(f, "{word}"),
        }
    }
}

/// So a test can keep saying `assert_eq!(part1(EXAMPLE), 4268)` and mean it.
///
/// A `Coords` answer is never equal to a number, which is the honest answer:
/// there is no number it is secretly encoding.
impl PartialEq<u64> for Answer {
    fn eq(&self, other: &u64) -> bool {
        matches!(self, Answer::Number(value) if value == other)
    }
}

/// And `assert_eq!(part1(EXAMPLE), "dceacbed")`, for a day whose answer is a
/// word. This is the same bargain as `PartialEq<u64>`: the test compares an
/// answer to the thing it claims to be, without anyone writing `Answer::Text`.
impl PartialEq<&str> for Answer {
    fn eq(&self, other: &&str) -> bool {
        matches!(self, Answer::Text(word) if word == other)
    }
}

/// And `assert!(part2(program) <= 6 * program.len() as u64)`.
impl PartialOrd<u64> for Answer {
    fn partial_cmp(&self, other: &u64) -> Option<std::cmp::Ordering> {
        match self {
            Answer::Number(value) => value.partial_cmp(other),
            // No order to give: a position or a word is not less than or greater
            // than a count, it is a different kind of thing.
            Answer::Coords(..) | Answer::Text(..) => None,
        }
    }
}

/// One solved day. `part2` is `None` until the code is written.
pub struct Day {
    pub number: u8,
    pub part1: fn(&[u8]) -> Answer,
    pub part2: Option<fn(&[u8]) -> Answer>,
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
        part2: Some(day06::part2),
    },
    Day {
        number: 7,
        part1: day07::part1,
        part2: Some(day07::part2),
    },
    Day {
        number: 8,
        part1: day08::part1,
        part2: Some(day08::part2),
    },
    Day {
        number: 9,
        part1: day09::part1,
        part2: Some(day09::part2),
    },
    Day {
        number: 10,
        part1: day10::part1,
        part2: Some(day10::part2),
    },
    Day {
        number: 11,
        part1: day11::part1,
        part2: Some(day11::part2),
    },
    Day {
        number: 12,
        part1: day12::part1,
        // Not "not yet": day 12 has no part 2. The puzzle's second page is the
        // epilogue, with no question in it, so this `None` is final and the day
        // prints an em dash there forever.
        part2: None,
    },
];
/// Look a day up by number, with an error worth reading.
pub fn find(number: u8) -> Result<&'static Day, String> {
    DAYS.iter()
        .find(|day| day.number == number)
        .ok_or_else(|| format!("day {number} is not implemented yet"))
}
