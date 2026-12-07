//! Day 7 — the shovel location instructions: a pile of relative, absolute and
//! halfway statements about named points, of which only a few are needed.
//!
//! Three kinds of line, and each is an equation between two named points:
//!
//! - `X is at 123,456` — an anchor: X is known outright.
//! - `Y is -2,+8 from X` — Y is X plus an offset.
//! - `Z is between X and Y` — Z is the exact midpoint of X and Y.
//!
//! Nothing says which lines matter, and the answer (`SHOVEL`) is at the top of a
//! chain that has to be walked backwards. So the solve is not an evaluation: it
//! is a fixed point. Sweep every line, fill in whatever the known points now
//! determine, repeat until a sweep fills in nothing. That terminates because
//! every step fills in a point that stays filled, and 781 lines settle in three
//! or four sweeps.
//!
//! Each rule is read in both directions, because the chain runs both ways: a
//! midpoint whose two ends are known gives the middle, and a midpoint plus one
//! end gives the other end (`2 * middle - end`). Without the reverse the sweep
//! could still get there by other routes, but it would take more sweeps.
//!
//! Only part 1 is written so far: part 2's text is not readable until the site
//! accepts a part 1 answer.

use super::Answer;
use std::collections::HashMap;

/// One line of the instructions, with names already turned into row numbers so
/// the sweep touches no strings.
enum Rule {
    /// `name is at x,y`.
    At { name: usize, x: i64, y: i64 },
    /// `name is dx,dy from base` — so `name = base + (dx, dy)`.
    From {
        name: usize,
        base: usize,
        dx: i64,
        dy: i64,
    },
    /// `name is between first and second`.
    Between {
        name: usize,
        first: usize,
        second: usize,
    },
}

/// The whole document: a name table and the rules that mention those names.
struct Instructions<'a> {
    names: Vec<&'a [u8]>,
    rules: Vec<Rule>,
}

/// Read one space-separated word, advancing `at` past it.
///
/// At the end of a line `at` is left one past the last byte, which is fine: the
/// only thing that reads `at` afterwards is another `word`/`number` call on the
/// same line, and there are none.
fn word<'a>(line: &'a [u8], at: &mut usize) -> &'a [u8] {
    let start = *at;
    while *at < line.len() && line[*at] != b' ' {
        *at += 1;
    }
    let word = &line[start..*at];
    *at += 1;
    word
}

/// Read a signed integer, keeping the sign — `+17` and `17` are the same number,
/// `-161` is not. The instructions use both spellings in the same line.
fn number(bytes: &[u8], at: &mut usize) -> i64 {
    let negative = match bytes.get(*at) {
        Some(b'-') => {
            *at += 1;
            true
        }
        Some(b'+') => {
            *at += 1;
            false
        }
        _ => false,
    };

    let mut value = 0i64;
    while let Some(digit) = bytes.get(*at) {
        if !digit.is_ascii_digit() {
            break;
        }
        value = value * 10 + (digit - b'0') as i64;
        *at += 1;
    }

    if negative { -value } else { value }
}

/// `123,456` or `-2,+8` — two signed integers with a comma between them.
fn pair(bytes: &[u8]) -> (i64, i64) {
    let mut at = 0;
    let first = number(bytes, &mut at);
    // `number` stops on the comma, so step over it for the second number.
    at += 1;
    let second = number(bytes, &mut at);
    (first, second)
}

/// The row of `name` in the table, adding it if the document has not named it
/// before. A plain function rather than a closure because the table and its
/// lookup have to outlive the call, and a closure would borrow both for its
/// whole body — which the loop below still needs to hand back.
fn intern<'a>(
    names: &mut Vec<&'a [u8]>,
    lookup: &mut HashMap<&'a [u8], usize>,
    name: &'a [u8],
) -> usize {
    if let Some(&row) = lookup.get(name) {
        return row;
    }
    names.push(name);
    lookup.insert(name, names.len() - 1);
    names.len() - 1
}

/// Turn the document into rules, adding each new name to the table as it appears.
fn read(input: &[u8]) -> Instructions<'_> {
    let mut names: Vec<&[u8]> = Vec::new();
    let mut lookup: HashMap<&[u8], usize> = HashMap::new();
    let mut rules = Vec::new();

    for line in input.split(|&byte| byte == b'\n') {
        if line.is_empty() {
            continue;
        }

        let mut at = 0;
        let name = word(line, &mut at);
        // "is", which says nothing that the third word does not say better.
        let _is = word(line, &mut at);
        let kind = word(line, &mut at);

        let name = intern(&mut names, &mut lookup, name);

        let rule = match kind {
            b"at" => {
                let x = number(line, &mut at);
                // Step over the comma between the two coordinates.
                at += 1;
                let y = number(line, &mut at);
                Rule::At { name, x, y }
            }
            b"between" => {
                let first = intern(&mut names, &mut lookup, word(line, &mut at));
                let _and = word(line, &mut at);
                let second = intern(&mut names, &mut lookup, word(line, &mut at));
                Rule::Between {
                    name,
                    first,
                    second,
                }
            }
            // Everything else is the offset itself, e.g. `-91,+60`. Nothing else
            // can start a third word in this document.
            offset => {
                let (dx, dy) = pair(offset);
                let _from = word(line, &mut at);
                let base = intern(&mut names, &mut lookup, word(line, &mut at));
                Rule::From { name, base, dx, dy }
            }
        };

        rules.push(rule);
    }

    Instructions { names, rules }
}

/// Walk the rules to a fixed point, then hand back every point that got pinned
/// down. `None` is a point the document never determines — the example has one
/// (`H`), because "a lot of extra unrelated instructions" means exactly that.
fn locate(instructions: &Instructions) -> Vec<Option<(i64, i64)>> {
    let mut at: Vec<Option<(i64, i64)>> = vec![None; instructions.names.len()];

    loop {
        let mut learned = false;

        for rule in &instructions.rules {
            match *rule {
                Rule::At { name, x, y } => {
                    if at[name].is_none() {
                        at[name] = Some((x, y));
                        learned = true;
                    }
                }

                Rule::From { name, base, dx, dy } => match (at[name], at[base]) {
                    // The usual direction: the base is known, so step off it.
                    (None, Some((bx, by))) => {
                        at[name] = Some((bx + dx, by + dy));
                        learned = true;
                    }
                    // And backwards, for a chain that has to be read up.
                    (Some((nx, ny)), None) => {
                        at[base] = Some((nx - dx, ny - dy));
                        learned = true;
                    }
                    _ => {}
                },

                Rule::Between {
                    name,
                    first,
                    second,
                } => match (at[name], at[first], at[second]) {
                    // Both ends known: the middle is their average. The puzzle's
                    // midpoints are always a whole number of units apart.
                    (None, Some((ax, ay)), Some((bx, by))) => {
                        at[name] = Some(((ax + bx) / 2, (ay + by) / 2));
                        learned = true;
                    }
                    // One end and the middle known: reflect to find the other end.
                    (Some((mx, my)), Some((ax, ay)), None) => {
                        at[second] = Some((2 * mx - ax, 2 * my - ay));
                        learned = true;
                    }
                    (Some((mx, my)), None, Some((bx, by))) => {
                        at[first] = Some((2 * mx - bx, 2 * my - by));
                        learned = true;
                    }
                    _ => {}
                },
            }
        }

        if !learned {
            return at;
        }
    }
}

/// Where the instructions put `wanted`.
fn position(input: &[u8], wanted: &[u8]) -> (i64, i64) {
    let instructions = read(input);
    let row = instructions
        .names
        .iter()
        .position(|&name| name == wanted)
        .unwrap_or_else(|| {
            panic!(
                "the instructions never mention {}",
                String::from_utf8_lossy(wanted)
            )
        });

    locate(&instructions)[row].expect("the instructions do not pin this location down")
}

/// Which location part 1 asks for. It is the whole point of the shovel-hunt.
const WANTED: &[u8] = b"SHOVEL";

/// `Answer::Coords`, not a number: the puzzle asks for two coordinates. Day 6
/// made this variant exist; this is the second day to use it.
pub fn part1(input: &[u8]) -> Answer {
    let (x, y) = position(input, WANTED);
    Answer::Coords(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The worked example, all eight lines of it. The answer is `10185,13797`,
    /// and it needs the chain read backwards: SHOVEL ← C ← D ← B ← A, with E
    /// anchoring D's other end.
    const EXAMPLE: &[u8] = b"A is at 10606,13707\n\
B is +17,-161 from A\n\
C is -91,+60 from D\n\
E is at 10379,13888\n\
G is +0,-0 from H\n\
SHOVEL is between F and C\n\
F is at 9960,13817\n\
D is between E and B\n";

    /// The same document, in the order that hides the chain the worst: every
    /// line that needs another line first comes before the line it needs. A
    /// single forward sweep would solve none of them.
    const BACKWARDS: &[u8] = b"SHOVEL is between F and C\n\
C is -91,+60 from D\n\
D is between E and B\n\
B is +17,-161 from A\n\
F is at 9960,13817\n\
E is at 10379,13888\n\
A is at 10606,13707\n";

    #[test]
    fn the_worked_example_finds_the_shovel() {
        assert_eq!(part1(EXAMPLE), Answer::Coords(10185, 13797));
    }

    #[test]
    fn line_order_does_not_matter() {
        assert_eq!(part1(BACKWARDS), Answer::Coords(10185, 13797));
    }

    #[test]
    fn the_whole_chain_gets_pinned_down() {
        // Every named point the shovel depends on, at once: if one of these were
        // wrong the answer above could still pass by luck of the last rule.
        let instructions = read(EXAMPLE);
        let at = locate(&instructions);
        let find = |name: &[u8]| {
            let row = instructions.names.iter().position(|&n| n == name).unwrap();
            at[row].unwrap()
        };

        assert_eq!(find(b"A"), (10606, 13707));
        assert_eq!(find(b"B"), (10623, 13546));
        assert_eq!(find(b"D"), (10501, 13717));
        assert_eq!(find(b"C"), (10410, 13777));
        assert_eq!(find(b"F"), (9960, 13817));
        assert_eq!(find(b"E"), (10379, 13888));
    }

    #[test]
    fn the_unrelated_instructions_stay_unknown() {
        // `G is +0,-0 from H` and H appears nowhere else: the point is not
        // determined, and the solve must say so rather than invent (0, 0).
        let instructions = read(EXAMPLE);
        let at = locate(&instructions);
        let row = instructions.names.iter().position(|&n| n == b"H").unwrap();

        assert_eq!(at[row], None);
    }

    #[test]
    fn a_midpoint_can_be_read_from_the_middle_out() {
        // `D is between E and B`: with D known and E known, B follows. This is
        // the reverse direction of `Between`, on its own.
        assert_eq!(
            position(b"M is at 0,0\nN is between M and P\nP is at 4,10\n", b"N"),
            (2, 5)
        );

        let (x, y) = position(b"M is at 0,0\nN is between M and P\nP is at 4,10\n", b"P");
        assert_eq!((x, y), (4, 10));
    }

    #[test]
    fn offsets_keep_their_sign() {
        // `-2,+8` and `+2,-8` are different offsets; a parser that drops the
        // sign still answers the worked example, because the example's own
        // offsets are mixed. This one would not be.
        const TWO_WAYS: &[u8] = b"A is at 10,10\n\
B is +2,-8 from A\n\
C is -2,+8 from A\n\
D is between B and C\n";

        assert_eq!(position(TWO_WAYS, b"B"), (12, 2));
        assert_eq!(position(TWO_WAYS, b"C"), (8, 18));
        assert_eq!(position(TWO_WAYS, b"D"), (10, 10));
    }

    #[test]
    fn a_pair_reads_both_numbers_with_their_signs() {
        assert_eq!(pair(b"123,456"), (123, 456));
        assert_eq!(pair(b"-2,+8"), (-2, 8));
        assert_eq!(pair(b"+0,-0"), (0, 0));
        assert_eq!(pair(b"-161,7"), (-161, 7));
    }
}
