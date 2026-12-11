//! Day 11 — a one-register assembly language that locates warehouse items.
//!
//! The machine has a single register, `acc`, and every line is one of two
//! instructions: `acc = acc + X` (add X) or `acc = X - acc` (X minus acc either
//! way round, so the value can be negative). A trailing `if acc < Y` or
//! `if acc > Y` makes the instruction a no-op when the guard fails. Start `acc`
//! at the item number, run every line top to bottom once, and `acc` afterwards
//! is the location ID.
//!
//! There is no branching, so the program runs straight through in one pass: the
//! work is parsing the lines, not executing them.

use super::Answer;

/// What an instruction does to the accumulator.
#[derive(Clone, Copy)]
enum Kind {
    /// `acc = acc + value`
    Add,
    /// `acc = value - acc`
    Subtract,
}

/// When an instruction is allowed to run. `Less(Y)` is `if acc < Y`,
/// `Greater(Y)` is `if acc > Y`.
#[derive(Clone, Copy)]
enum Cond {
    Always,
    Less(i64),
    Greater(i64),
}

#[derive(Clone, Copy)]
struct Instruction {
    kind: Kind,
    value: i64,
    cond: Cond,
}

/// A cursor over one line.
///
/// The instructions are only 187 lines, so this is written for the reader
/// rather than for the clock: every step skips spaces, takes the next
/// space-separated word, or reads a signed number, and no step has to know how
/// long the previous one was.
struct Line<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Line<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Line { bytes, at: 0 }
    }

    fn skip_spaces(&mut self) {
        while self.bytes.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
    }

    /// The next word, and whether there was one.
    fn word(&mut self) -> Option<&'a [u8]> {
        self.skip_spaces();
        let start = self.at;
        while self.bytes.get(self.at).is_some_and(|b| !b.is_ascii_whitespace()) {
            self.at += 1;
        }
        (self.at > start).then(|| &self.bytes[start..self.at])
    }

    /// A number that may carry a leading `-`. Whitespace has already been
    /// skipped by `word`, so this is called either on a word just taken or on a
    /// fresh position.
    fn number(&mut self) -> Option<i64> {
        self.skip_spaces();
        let negative = self.bytes.get(self.at) == Some(&b'-');
        if negative {
            self.at += 1;
        }

        let start = self.at;
        let mut value: i64 = 0;
        while let Some(&byte) = self.bytes.get(self.at) {
            if !byte.is_ascii_digit() {
                break;
            }
            // `- '0'` turns the ASCII code into the digit it stands for.
            value = value * 10 + i64::from(byte - b'0');
            self.at += 1;
        }

        if self.at == start {
            return None;
        }
        Some(if negative { -value } else { value })
    }

    /// Was the word `expected`? Consumes it when it is.
    fn accept(&mut self, expected: &[u8]) -> bool {
        let start = self.at;
        if self.word() == Some(expected) {
            true
        } else {
            self.at = start;
            false
        }
    }
}

/// The number in a word, ignoring any sign handling the cursor would do.
fn parse_number(word: &[u8]) -> i64 {
    let (negative, digits) = match word.first() {
        Some(b'-') => (true, &word[1..]),
        _ => (false, word),
    };
    let mut value: i64 = 0;
    for &byte in digits {
        value = value * 10 + i64::from(byte - b'0');
    }
    if negative {
        -value
    } else {
        value
    }
}

/// Turn the program text into instructions.
///
/// Malformed lines are skipped rather than panicked on: a trailing blank line or
/// a stray space in a paste should not be the reason a star is missing, and a
/// line that does not parse cannot be turned into an instruction anyway.
fn parse(input: &[u8]) -> Vec<Instruction> {
    let mut program = Vec::new();

    for raw in input.split(|&byte| byte == b'\n') {
        let line = raw.strip_suffix(b"\r").unwrap_or(raw);
        let mut cursor = Line::new(line);

        if !cursor.accept(b"acc") || !cursor.accept(b"=") {
            continue;
        }

        // `acc + X` and `X - acc` are told apart by what follows the `=`.
        let Some(first) = cursor.word() else {
            continue;
        };

        let (kind, value) = if first == b"acc" {
            // `acc = acc + X`
            if !cursor.accept(b"+") {
                continue;
            }
            let Some(value) = cursor.number() else {
                continue;
            };
            (Kind::Add, value)
        } else {
            // `acc = X - acc`
            let value = parse_number(first);
            if !cursor.accept(b"-") || !cursor.accept(b"acc") {
                continue;
            }
            (Kind::Subtract, value)
        };

        // `if acc < Y` / `if acc > Y`, or nothing at all.
        let mut cond = Cond::Always;
        if cursor.accept(b"if") {
            if !cursor.accept(b"acc") {
                continue;
            }
            let (Some(operator), Some(limit)) = (cursor.word(), cursor.number()) else {
                continue;
            };
            cond = match operator {
                b"<" => Cond::Less(limit),
                b">" => Cond::Greater(limit),
                _ => continue,
            };
        }

        program.push(Instruction { kind, value, cond });
    }

    program
}

/// Run the program from `start` and return the accumulator.
fn run(program: &[Instruction], start: i64) -> i64 {
    let mut acc = start;

    for instruction in program {
        let runs = match instruction.cond {
            Cond::Always => true,
            Cond::Less(limit) => acc < limit,
            Cond::Greater(limit) => acc > limit,
        };
        if !runs {
            continue;
        }

        acc = match instruction.kind {
            Kind::Add => acc + instruction.value,
            Kind::Subtract => instruction.value - acc,
        };
    }

    acc
}

/// The accumulator after running the whole program from the item number.
fn solve(input: &[u8]) -> i64 {
    run(&parse(input), ITEM)
}

/// The item number the puzzle asks to locate: the official North Pole hard copy
/// of pi.
const ITEM: i64 = 2026;

pub fn part1(input: &[u8]) -> Answer {
    Answer::Number(solve(input) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The software the puzzle walks through, which locates item 2026 at 3545.
    const EXAMPLE: &[u8] = b"\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn example_parses_into_twelve_instructions() {
        assert_eq!(parse(EXAMPLE).len(), 12);
    }

    #[test]
    fn example_locates_item_2026_at_3545() {
        assert_eq!(part1(EXAMPLE), 3545);
    }

    #[test]
    fn a_failing_guard_does_nothing() {
        // From 100: the first step lands exactly on 100 and the second is
        // blocked by its `<` guard, so the answer is 100, not 90.
        let program = b"acc = acc + 10 if acc < 100\nacc = acc + -10 if acc < 100\n";
        assert_eq!(run(&parse(program), 90), 100);
    }

    #[test]
    fn subtract_puts_the_constant_on_the_left() {
        // 93 - 11 = 82, the direction the question warns about getting backwards.
        let program = b"acc = 93 - acc\n";
        assert_eq!(run(&parse(program), 11), 82);
    }

    #[test]
    fn every_parsed_line_is_an_instruction() {
        let program = parse(EXAMPLE);
        assert_eq!(
            program.len(),
            EXAMPLE.iter().filter(|&&byte| byte == b'\n').count()
        );
    }

    #[test]
    fn both_comparisons_are_read_the_way_they_are_written() {
        let below = parse(b"acc = acc + 1 if acc < 5\n");
        assert_eq!(run(&below, 4), 5, "4 < 5, so it runs");
        assert_eq!(run(&below, 5), 5, "5 < 5 is false, so it does not");

        let above = parse(b"acc = acc + 1 if acc > 5\n");
        assert_eq!(run(&above, 5), 5, "5 > 5 is false");
        assert_eq!(run(&above, 6), 7);
    }
}
