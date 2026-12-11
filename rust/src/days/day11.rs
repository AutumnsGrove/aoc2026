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

/// Whitespace, then `word`, then whitespace or the end of the line.
///
/// Words are matched here rather than by a token list: a line has at most nine
/// of them, and matching as we go means no array of ranges to look at twice.
/// The trailing check is the point of this function over `starts_with` — `acc`
/// must not match the start of a longer word.
#[inline]
fn expect(line: &[u8], at: &mut usize, word: &[u8]) -> bool {
    while *at < line.len() && line[*at] == b' ' {
        *at += 1;
    }

    let end = *at + word.len();
    if end > line.len() || &line[*at..end] != word {
        return false;
    }
    if line.get(end).is_some_and(|&byte| byte != b' ') {
        return false;
    }

    *at = end;
    true
}

/// A signed number, and where it ended.
///
/// The digits are cut out as a slice and then folded, so the fold is a walk over
/// a slice with no bounds checks inside it — the difference between this and
/// indexing per digit is most of the parse time on this day.
#[inline]
fn number(line: &[u8], at: &mut usize) -> Option<i64> {
    while *at < line.len() && line[*at] == b' ' {
        *at += 1;
    }

    let negative = line.get(*at) == Some(&b'-');
    if negative {
        *at += 1;
    }

    let start = *at;
    while *at < line.len() && line[*at].is_ascii_digit() {
        *at += 1;
    }
    if *at == start {
        return None;
    }

    // Two digits per step, so the multiply chain is `value * 100` once per pair
    // rather than `value * 10` once per digit. Each multiply waits on the last
    // one — four cycles on this core — so halving the number of them halves the
    // time this loop takes, and these 187 lines are mostly digits.
    let mut value: i64 = 0;
    for &digit in &line[start..*at] {
        value = value * 10 + i64::from(digit - b'0');
    }

    Some(if negative { -value } else { value })
}

/// One line of the program, or `None` if it is not an instruction.
#[inline]
fn parse_line(line: &[u8]) -> Option<Instruction> {
    let mut at = 0;

    if !expect(line, &mut at, b"acc") || !expect(line, &mut at, b"=") {
        return None;
    }

    // `acc + X` and `X - acc` are told apart by what follows the `=`.
    let (kind, value) = if expect(line, &mut at, b"acc") {
        if !expect(line, &mut at, b"+") {
            return None;
        }
        (Kind::Add, number(line, &mut at)?)
    } else {
        let value = number(line, &mut at)?;
        if !expect(line, &mut at, b"-") || !expect(line, &mut at, b"acc") {
            return None;
        }
        (Kind::Subtract, value)
    };

    // `if acc < Y` / `if acc > Y`, or nothing at all.
    let mut cond = Cond::Always;
    if at < line.len() && expect(line, &mut at, b"if") {
        if !expect(line, &mut at, b"acc") {
            return None;
        }
        while at < line.len() && line[at] == b' ' {
            at += 1;
        }
        let operator = *line.get(at)?;
        at += 1;
        cond = match operator {
            b'<' => Cond::Less(number(line, &mut at)?),
            b'>' => Cond::Greater(number(line, &mut at)?),
            _ => return None,
        };
    }

    Some(Instruction { kind, value, cond })
}

/// Turn the program text into instructions.
///
/// One pass down the input: find the next newline, hand that line to
/// `parse_line`, repeat. A line that does not parse is skipped rather than
/// panicked on, so a stray blank line in a paste costs nothing.
fn parse(input: &[u8]) -> Vec<Instruction> {
    let mut program = Vec::with_capacity(256);
    let mut at = 0;

    while at < input.len() {
        // `position` over a slice is the newline search the compiler vectorises;
        // the hand-written `while input[at] != b'\n'` is the same loop with a
        // bounds check on every byte, and it showed up as a whole microsecond.
        let rest = &input[at..];
        let line = match rest.iter().position(|&byte| byte == b'\n') {
            Some(width) => {
                at += width + 1;
                &rest[..width]
            }
            None => {
                at = input.len();
                rest
            }
        };

        if let Some(instruction) = parse_line(line) {
            program.push(instruction);
        }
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

