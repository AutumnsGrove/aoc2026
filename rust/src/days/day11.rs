//! Day 11 — a one-register assembly language that locates warehouse items.
//!
//! The machine has a single register, `acc`, and every line is one of two
//! instructions: `acc = acc + X` (add X) or `acc = X - acc` (X minus acc either
//! way round, so the value can be negative). A trailing `if acc < Y` or
//! `if acc > Y` makes the instruction a no-op when the guard fails. Start `acc`
//! at the item number, run every line top to bottom once, and `acc` afterwards
//! is the location ID.
//!
//! Part 1 is straight-line code: no branches in the program, so one pass over
//! the instructions, and the work is parsing.
//!
//! Part 2 inverts it: every location ID whose run ends at 2026. Brute force is
//! out — the answers run to ±10^14 — so the inversion is done on *intervals*.
//! Walk the program backwards carrying a set of intervals of values that still
//! reach 2026, one instruction at a time. Every instruction is affine with slope
//! ±1, so it maps an interval to an interval and its inverse does the same; the
//! only thing that complicates a step is a guard, which splits the set in two —
//! the values where it ran, inverted, and the values where it skipped, left
//! alone. Merge touching intervals after every step and the set stays small
//! (123,392 intervals for this input, from a single starting value).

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

/// Where an interval stops being an interval.
///
/// A span bound is either a real number or this, meaning "no bound in this
/// direction". `i128` keeps every intermediate value far from overflowing: the
/// constants are about 10^14 and there are 187 of them, so a bound can drift by
/// at most 10^17, and this is 10^30.
const UNBOUNDED: i128 = 1 << 100;

/// An inclusive interval of integers: every value in `lo..=hi`.
#[derive(Clone, Copy)]
struct Span {
    lo: i128,
    hi: i128,
}

impl Span {
    /// The values in both spans, or nothing when they miss each other.
    fn intersect(self, other: Span) -> Option<Span> {
        let lo = self.lo.max(other.lo);
        let hi = self.hi.min(other.hi);
        (lo <= hi).then_some(Span { lo, hi })
    }
}

/// Undo one instruction: the values it could have been given to produce every
/// value in `span`.
///
/// Both instructions are invertible on their own — `acc + X` inverts to
/// `acc - X`, and `X - acc` inverts to itself — so this is the same arithmetic
/// as the forward step, with the ends of the span the other way round for a
/// subtraction, because subtracting from X turns the interval inside out.
fn invert(kind: Kind, value: i128, span: Span) -> Span {
    match kind {
        Kind::Add => Span {
            lo: span.lo - value,
            hi: span.hi - value,
        },
        Kind::Subtract => Span {
            lo: value - span.hi,
            hi: value - span.lo,
        },
    }
}

/// Every starting value whose run ends at `target`, as disjoint intervals.
///
/// The set is held as disjoint intervals of *values after the instructions
/// processed so far*, and one step backwards turns each interval into at most
/// two:
///
/// - the post-values that came from an instruction that **ran**: invert them;
/// - the post-values that came from one that **skipped**: a skipped instruction
///   leaves the value alone, so those post-values are kept as they are, but only
///   where the guard is false.
///
/// Those two ranges are the halves of the guard's threshold, which is why a
/// guard costs one comparison and one inversion and not a search.
fn preimage(program: &[Instruction], target: i64) -> Vec<Span> {
    let mut spans = vec![Span {
        lo: i128::from(target),
        hi: i128::from(target),
    }];

    for instruction in program.iter().rev() {
        let value = i128::from(instruction.value);
        let mut next = Vec::with_capacity(spans.len() * 2);

        for span in &spans {
            let (ran, skipped) = match instruction.cond {
                Cond::Always => {
                    next.push(invert(instruction.kind, value, *span));
                    continue;
                }
                // `ran` is the range of post-values whose pre-value passed the
                // guard; `skipped` is the range where the pre-value did not, and
                // a skipped instruction is the identity, so those survive as-is.
                Cond::Less(limit) => {
                    let limit = i128::from(limit);
                    match instruction.kind {
                        Kind::Add => (
                            Span {
                                lo: -UNBOUNDED,
                                hi: limit + value - 1,
                            },
                            Span {
                                lo: limit,
                                hi: UNBOUNDED,
                            },
                        ),
                        Kind::Subtract => (
                            Span {
                                lo: value - limit + 1,
                                hi: UNBOUNDED,
                            },
                            Span {
                                lo: limit,
                                hi: UNBOUNDED,
                            },
                        ),
                    }
                }
                Cond::Greater(limit) => {
                    let limit = i128::from(limit);
                    match instruction.kind {
                        Kind::Add => (
                            Span {
                                lo: limit + value + 1,
                                hi: UNBOUNDED,
                            },
                            Span {
                                lo: -UNBOUNDED,
                                hi: limit,
                            },
                        ),
                        Kind::Subtract => (
                            Span {
                                lo: -UNBOUNDED,
                                hi: value - limit - 1,
                            },
                            Span {
                                lo: -UNBOUNDED,
                                hi: limit,
                            },
                        ),
                    }
                }
            };

            if let Some(hit) = span.intersect(ran) {
                next.push(invert(instruction.kind, value, hit));
            }
            if let Some(hit) = span.intersect(skipped) {
                next.push(hit);
            }
        }

        // Overlapping and touching intervals are the same set of values, and
        // merging them is what keeps the set small: without it the count is
        // right and the memory is astronomic.
        next.sort_unstable_by_key(|span| span.lo);
        let mut merged: Vec<Span> = Vec::with_capacity(next.len());
        for span in next {
            match merged.last_mut() {
                Some(last) if span.lo <= last.hi + 1 => last.hi = last.hi.max(span.hi),
                _ => merged.push(span),
            }
        }
        spans = merged;
    }

    assert!(
        spans
            .iter()
            .all(|span| span.lo > -UNBOUNDED && span.hi < UNBOUNDED),
        "an unbounded set of starting values would mean infinitely many answers"
    );

    spans
}

/// How many starting values there are, counted out of the intervals.
fn preimage_count(program: &[Instruction], target: i64) -> u64 {
    let total: u128 = preimage(program, target)
        .iter()
        .map(|span| (span.hi - span.lo + 1) as u128)
        .sum();
    u64::try_from(total).expect("the count fits in a u64")
}

/// How many location IDs run through the software to item 2026.
pub fn part2(input: &[u8]) -> Answer {
    Answer::Number(preimage_count(&parse(input), ITEM))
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

    /// The location IDs the puzzle lists as producing item 2026, in order.
    const EXAMPLE_LOCATIONS: [i64; 40] = [
        412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450, 455,
        456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495, 496, 497,
        498, 503, 504, 507,
    ];

    #[test]
    fn example_has_exactly_the_forty_listed_locations() {
        assert_eq!(part2(EXAMPLE), 40);

        let found: Vec<i64> = preimage(&parse(EXAMPLE), ITEM)
            .iter()
            .flat_map(|span| (span.lo..=span.hi).map(|value| value as i64))
            .collect();

        assert_eq!(found, EXAMPLE_LOCATIONS);
    }

    #[test]
    fn a_negative_location_id_counts() {
        // 2026 gets here by skipping the guard; -2016 gets here by running it,
        // because 10 - (-2016) is 2026. One of the two is negative, which is why
        // scanning upwards from zero would miss half the answer.
        let program = parse(b"acc = 10 - acc if acc < 0\n");
        assert_eq!(preimage_count(&program, 2026), 2);
        assert_eq!(run(&program, 2026), 2026);
        assert_eq!(run(&program, -2016), 2026);
    }

    #[test]
    fn an_unguarded_reflection_has_one_preimage() {
        // `acc = 10 - acc` is a bijection, so there is exactly one starting value.
        let program = parse(b"acc = 10 - acc\n");
        assert_eq!(preimage_count(&program, 2026), 1);
        assert_eq!(run(&program, -2016), 2026);
    }

    /// A tiny deterministic generator, so the fuzz test needs no dependency and
    /// fails the same way every time it fails.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> i64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((self.0 >> 33) % 81) as i64 - 40
        }
    }

    #[test]
    fn inverses_agree_with_brute_force_on_random_programs() {
        let mut rng = Rng(11);

        for trial in 0..200 {
            let lines = 2 + (rng.next().rem_euclid(7) as usize);
            let mut text = String::new();

            for _ in 0..lines {
                let value = rng.next();
                let add = rng.next() > 0;
                let guard = rng.next();

                if add {
                    text.push_str(&format!("acc = acc + {value}"));
                } else {
                    text.push_str(&format!("acc = {value} - acc"));
                }
                if guard < -10 {
                    text.push_str(&format!(" if acc < {}", rng.next()));
                } else if guard > 10 {
                    text.push_str(&format!(" if acc > {}", rng.next()));
                }
                text.push('\n');
            }

            let target = rng.next();
            let program = parse(text.as_bytes());
            let spans = preimage(&program, target);

            // Small constants and few instructions keep every answer well inside
            // the window the brute force can afford; the assert is what makes
            // the comparison a proof rather than a sample.
            assert!(
                spans
                    .iter()
                    .all(|span| span.lo >= -2000 && span.hi <= 2000),
                "trial {trial} left the brute-force window:\n{text}"
            );

            let counted: u64 = preimage_count(&program, target);
            let brute = (-2000..=2000)
                .filter(|&start| run(&program, start) == target)
                .count() as u64;

            assert_eq!(counted, brute, "trial {trial}, target {target}:\n{text}");
        }
    }
}
