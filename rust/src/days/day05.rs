//! Day 5 — every value a fancy microwave's screen can show, in three presses or in
//! any number of them.
//!
//! The screen holds one number, and every button is a function from a number to
//! another: append a digit, multiply, divide (rounding down), replace one digit
//! everywhere, rewrite as the digits of its octal form, or drop the rightmost
//! digit. So "reachable" is breadth-first search from 0 over the *values*, keeping
//! each value once, and both parts are the same search stopped in different
//! places.
//!
//! Part 1 stops after three presses: nine buttons name at most nine values after
//! one press, 81 after two, 729 after three, which is a few thousand calls.
//!
//! Part 2 runs to exhaustion. The screen can only show four digits and a button
//! that would overflow does nothing, which caps the search at 10 000 values — so
//! "any number of presses" is a finite graph walk with 10 000 nodes, and it is
//! still only 9 220 of them that the input actually reaches.
use super::Answer;

/// One button, with its number(s) already parsed out of the text.
///
/// `Copy`, because a button is a handful of bytes and the search hands the same
/// one to `press` many times: a reference would be a pointer chasing a cache line
/// for no gain.
#[derive(Clone, Copy)]
enum Button {
    /// `[A]`: append digit A — and `A` *replaces* a displayed 0, because the
    /// screen never shows a leading zero.
    Append(u64),
    /// `[*A]`
    Multiply(u64),
    /// `[/A]`, rounding down.
    Divide(u64),
    /// `[A->B]`: every A digit becomes a B digit, everywhere in the number.
    /// Both are digit *values* (0–9), not the ASCII bytes they were parsed from:
    /// the comparison inside `replace_digit` is against a digit value.
    Replace(u8, u8),
    /// `[oct]`: the digits of the octal form, read as decimal digits.
    Octal,
    /// `[bksp]`: drop the rightmost digit; one digit or none leaves 0.
    Backspace,
}

/// The number the screen shows after pressing `button` once.
fn press(button: Button, value: u64) -> u64 {
    match button {
        Button::Append(digit) => {
            if value == 0 {
                digit
            } else {
                value * 10 + digit
            }
        }
        Button::Multiply(factor) => value * factor,
        Button::Divide(divisor) => value / divisor,
        Button::Replace(from, to) => replace_digit(value, from, to),
        Button::Octal => octal_digits(value),
        // 0 / 10 is 0, so "one digit or none" needs no special case: the screen
        // showing 0 stays 0 however many times the key is pressed.
        Button::Backspace => value / 10,
    }
}

/// Every `from` digit in `value` becomes a `to` digit: 101 with `1->8` is 808.
///
/// Built from the right: 10 and a remainder peel one digit off the end, which is
/// the order the digits arrive, and `place` is the 1, 10, 100 that puts each one
/// back in its column. No string is ever made, and a leading zero simply drops
/// off the result — which is the screen's own rule, since it never shows one.
fn replace_digit(value: u64, from: u8, to: u8) -> u64 {
    let mut old = value;
    let mut new = 0;
    let mut place = 1;

    loop {
        let mut digit = (old % 10) as u8;
        if digit == from {
            digit = to;
        }
        new += digit as u64 * place;

        place *= 10;
        old /= 10;
        if old == 0 {
            return new;
        }
    }
}

/// The digits of `value`'s octal representation, read as decimal: 123 -> 173.
///
/// `& 7` and `>>= 3` instead of the `% 8` and `/ 8` the arithmetic literally
/// says: eight is a power of two, so the compiler writes the same thing, but the
/// intent — peel three bits at a time — is clearer in shifts. 123 is 0o173, so
/// the digits arrive 3, 7, 1 and are placed back as 3, 73, 173.
fn octal_digits(value: u64) -> u64 {
    let mut old = value;
    let mut new = 0;
    let mut place = 1;

    loop {
        new += (old & 7) * place;

        place *= 10;
        old >>= 3;
        if old == 0 {
            return new;
        }
    }
}

/// Read the button list. The input is `[5] [*7] [1->9] [oct] ...` — brackets
/// separated by spaces — so the parser is "find a `[`, find its `]`, read what is
/// between them". Anything outside a bracket (a space, a newline from a wrapped
/// paste, a stray CR) is skipped by the same loop, which is why there is no
/// trimming anywhere.
fn parse(input: &[u8]) -> Vec<Button> {
    let mut buttons = Vec::new();
    let mut i = 0;

    while i < input.len() {
        if input[i] != b'[' {
            i += 1;
            continue;
        }

        let start = i + 1;
        let mut end = start;
        while end < input.len() && input[end] != b']' {
            end += 1;
        }

        buttons.push(read_button(&input[start..end]));

        // `end + 1` is past the `]`; an unterminated `[` at the end of the file
        // also lands past it and the outer `while` stops.
        i = end + 1;
    }

    buttons
}

/// The four bytes or so between a pair of brackets, as a `Button`.
///
/// The digits are single characters, as the puzzle describes them (`[3]`,
/// `[*11]`'s multiplier is the only multi-digit number), so `*` and `/` read
/// their operand as a whole number and everything else reads one digit.
fn read_button(body: &[u8]) -> Button {
    // `starts_with` on a slice of bytes, so the match is on the bytes and never
    // on a `&str` the parser would have to validate first.
    if body == b"oct" {
        return Button::Octal;
    }
    if body == b"bksp" {
        return Button::Backspace;
    }

    match body.first() {
        Some(b'*') => Button::Multiply(number(&body[1..])),
        Some(b'/') => Button::Divide(number(&body[1..])),
        Some(&first) => {
            if let Some(arrow) = body.iter().position(|&byte| byte == b'-') {
                // `A->B`: the digit before the arrow, the digit after it.
                Button::Replace(first - b'0', body[arrow + 2] - b'0')
            } else {
                Button::Append((first - b'0') as u64)
            }
        }
        None => Button::Backspace,
    }
}

/// A run of ASCII digits as a number. `[*11]` really does mean eleven.
fn number(digits: &[u8]) -> u64 {
    digits
        .iter()
        .fold(0u64, |value, &byte| value * 10 + (byte - b'0') as u64)
}

/// Every value the screen can show after at most `presses` presses, sorted and
/// without duplicates.
///
/// One `Vec` per round holds what the last press produced; those are pushed
/// through every button to make the next round. The rounds are *not* filtered
/// against each other on the way: a value reached in round 1 is explored again in
/// round 2, which only ever produces values that are reachable within three
/// presses anyway, and one `sort_unstable` + `dedup` at the end is cheaper and
/// easier to read than keeping a sorted set in step by hand.
fn reachable(input: &[u8], presses: usize) -> Vec<u64> {
    let buttons = parse(input);

    let mut all: Vec<u64> = vec![0];
    let mut frontier: Vec<u64> = vec![0];

    for _ in 0..presses {
        let mut next = Vec::with_capacity(frontier.len().max(1) * buttons.len().max(1));

        for &value in &frontier {
            for &button in &buttons {
                next.push(press(button, value));
            }
        }

        next.sort_unstable();
        next.dedup();
        all.extend_from_slice(&next);
        frontier = next;
    }

    all.sort_unstable();
    all.dedup();
    all
}

/// Every number reachable in at most three presses, counted once each.
pub fn part1(input: &[u8]) -> Answer {
    Answer::Number(reachable(input, 3).iter().sum())
}

/// The most digits the screen can show, as a count of values: 0 to 9999.
const LIMIT: u64 = 10_000;

/// Every value the screen can reach in any number of presses, in the order the
/// search found them.
///
/// A `Vec` is the queue and the answer at once: this is breadth-first search
/// where nothing is ever removed from the front, just walked with `head`, and the
/// values in it *are* the reachable set, each once, because a value is appended
/// only when it is newly seen.
fn explore(buttons: &[Button]) -> Vec<u64> {
    // Ten thousand displays is a small enough space for one flag per value: no
    // hashing, and "have I seen this?" is an index. A `HashSet<u64>` would box
    // and hash 9 220 integers to answer a question an array answers for free.
    let mut seen = [false; LIMIT as usize];
    let mut values = vec![0u64];
    seen[0] = true;

    let mut head = 0;

    while head < values.len() {
        let value = values[head];
        head += 1;

        for &button in buttons {
            let next = press(button, value);

            // A button that would push the screen past four digits does nothing,
            // which is a step back to the value we are standing on — already
            // seen, so dropping it here loses nothing and keeps the graph inside
            // its 10 000 states.
            if next < LIMIT && !seen[next as usize] {
                seen[next as usize] = true;
                values.push(next);
            }
        }
    }

    values
}

/// Every number reachable in any number of presses, counted once each.
pub fn part2(input: &[u8]) -> Answer {
    Answer::Number(explore(&parse(input)).iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The worked example's buttons, and the twenty-two values it says they reach.
    const EXAMPLE: &[u8] = b"[9] [*9] [/2] [1->9] [oct] [bksp]";
    const EXAMPLE_VALUES: &[u64] = &[
        0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891, 999,
    ];

    #[test]
    fn the_worked_example_reaches_exactly_those_numbers() {
        // The whole set, not just the sum: a missing number and an extra one can
        // cancel out in a sum, and they cannot do that here.
        assert_eq!(reachable(EXAMPLE, 3), EXAMPLE_VALUES);
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn each_button_does_what_the_puzzle_says() {
        // The examples the puzzle gives, one press each.
        assert_eq!(press(Button::Multiply(11), 123), 1353);
        assert_eq!(press(Button::Divide(7), 118), 16);
        assert_eq!(press(Button::Divide(7), 16), 2);
        assert_eq!(press(Button::Replace(1, 8), 101), 808);
        assert_eq!(press(Button::Replace(0, 8), 0), 8);
        assert_eq!(press(Button::Octal, 123), 173);
        assert_eq!(press(Button::Octal, 173), 255);
        assert_eq!(press(Button::Backspace, 26), 2);
        assert_eq!(press(Button::Backspace, 2), 0);
        assert_eq!(press(Button::Backspace, 0), 0);
    }

    #[test]
    fn appending_replaces_a_lone_zero() {
        // 0 becomes 3, and then 3 becomes 33 — no leading zero is ever shown.
        assert_eq!(press(Button::Append(3), 0), 3);
        assert_eq!(press(Button::Append(3), 3), 33);
        assert_eq!(press(Button::Append(0), 0), 0);
    }

    #[test]
    fn a_replaced_leading_digit_can_leave_a_shorter_number() {
        // "012" is not a number the screen would show, so 12 with `1->0` is 2.
        assert_eq!(press(Button::Replace(1, 0), 12), 2);
        assert_eq!(press(Button::Replace(1, 0), 101), 0);
        // And zeros in the middle are real digits, not padding.
        assert_eq!(press(Button::Replace(0, 5), 100), 155);
    }

    #[test]
    fn octal_of_zero_is_zero_and_of_eight_is_ten() {
        assert_eq!(press(Button::Octal, 0), 0);
        assert_eq!(press(Button::Octal, 8), 10);
        assert_eq!(press(Button::Octal, 9), 11);
    }

    #[test]
    fn every_button_is_parsed_in_order() {
        let buttons = parse(b"[5] [*7] [*6] [1->9] [oct] [bksp] [9] [/2] [0->8]");
        assert!(matches!(buttons[0], Button::Append(5)));
        assert!(matches!(buttons[1], Button::Multiply(7)));
        assert!(matches!(buttons[2], Button::Multiply(6)));
        assert!(matches!(buttons[3], Button::Replace(1, 9)));
        assert!(matches!(buttons[4], Button::Octal));
        assert!(matches!(buttons[5], Button::Backspace));
        assert!(matches!(buttons[6], Button::Append(9)));
        assert!(matches!(buttons[7], Button::Divide(2)));
        assert!(matches!(buttons[8], Button::Replace(0, 8)));
        assert_eq!(buttons.len(), 9);
    }

    #[test]
    fn a_wrapped_paste_is_still_one_list() {
        // Newlines and runs of spaces between buttons mean nothing, and a
        // multiplier can be more than one digit.
        let buttons = parse(b"[3]\n  [*11]\r\n");
        assert!(matches!(buttons[0], Button::Append(3)));
        assert!(matches!(buttons[1], Button::Multiply(11)));
        assert_eq!(buttons.len(), 2);
    }

    #[test]
    fn the_worked_example_read_to_the_end() {
        // Part 2's example is the same six buttons, searched to exhaustion: the
        // puzzle says it reaches values summing to 35 332 647.
        assert_eq!(part2(EXAMPLE), 35_332_647);
    }

    #[test]
    fn part_two_reaches_everything_part_one_does() {
        let buttons = parse(EXAMPLE);
        let all = explore(&buttons);

        // Part 1's set is a subset of part 2's: three presses is some number of
        // presses, so part 2 must reach everything part 1 does and then some.
        for value in reachable(EXAMPLE, 3) {
            assert!(all.contains(&value), "part 2 lost {value}");
        }
        assert!(all.len() > reachable(EXAMPLE, 3).len());
    }

    #[test]
    fn the_four_digit_cap_bites_without_stopping_the_search() {
        // The puzzle's own example: 4096 doubles to 8192, and 8192 doubles past
        // four digits, so `[*2]` there does nothing at all.
        let values = explore(&parse(b"[4] [*2]"));

        assert!(values.contains(&4096));
        assert!(values.contains(&8192));
        assert!(values.iter().all(|&value| value < LIMIT));

        // And the dead end stops nothing: `[4]` also builds 4444, whose double
        // is 8888 — reachable *after* 8192's double had already been refused.
        assert!(values.contains(&4444));
        assert!(values.contains(&8888));
    }

    #[test]
    fn a_lone_digit_button_cannot_get_past_1111() {
        // `[1]` alone names 0, 1, 11, 111 and 1111, and the fifth press would
        // make 11111, which the screen cannot show.
        assert_eq!(part2(b"[1]"), 1234);
        // And a multiplier on 0 never leaves 0.
        assert_eq!(part2(b"[*2]"), 0);
    }

    #[test]
    fn zero_presses_reaches_only_zero() {
        assert_eq!(reachable(EXAMPLE, 0), vec![0]);
    }

    #[test]
    fn duplicates_are_counted_once() {
        // Two buttons that both do nothing to 0 still name one value, not two.
        assert_eq!(reachable(b"[*1] [*1]", 3), vec![0]);
        assert_eq!(part1(b"[*1]"), 0);
    }
}
