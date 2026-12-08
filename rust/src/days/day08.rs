//! Day 8 — the pass password word: a seed grown by repeatedly copying a window
//! of itself backwards onto its end, then a slice of the result.
//!
//! Step N copies the N letters that start at the Nth letter (counting from 1),
//! reverses them, and appends them. Each step is one letter longer than the one
//! before, so the string grows 1, 3, 6, 10 ... letters past the seed and reaches
//! any length in a few dozen steps. The parameters then say which letters of that
//! string are the password.
//!
//! Nothing clever is needed to find the password: extend until the string covers
//! `start + length - 1` letters, then take the slice. The one thing worth being
//! careful about is that step N reads a window that has to *already* be there —
//! see `extend`.
//!
//! Part 2 moves the start a hundred trillion letters out, which is a hundred
//! trillion bytes to build and a nanosecond of arithmetic to jump over. After k
//! steps the length is a triangle number, so the step that holds a given letter
//! is a closed form; inside that step's block the letter is a window letter of the
//! previous string, so the index maps back one step at a time. `letter_at` does
//! that jump, and its step count shrinks from 14 million to single digits in nine
//! rounds — the reason this is microseconds and not a second.

use super::Answer;

/// The three parameters the input gives: which letters to start from, and which
/// letters of the grown string are the password.
struct Parameters<'a> {
    seed: &'a [u8],
    /// Where the password starts, counting from 1 the way the puzzle does.
    start: usize,
    /// How many letters the password is.
    length: usize,
}

/// Strip spaces from both ends. The input writes `Seed: qwdbpkgr`, and a paste
/// that came through Windows would carry a `\r` that must not end up inside the
/// seed — a seed with a stray byte in it still generates *something*, which is
/// the worst kind of wrong answer.
fn trim(bytes: &[u8]) -> &[u8] {
    let mut start = 0;
    let mut end = bytes.len();

    while start < end && bytes[start].is_ascii_whitespace() {
        start += 1;
    }
    while end > start && bytes[end - 1].is_ascii_whitespace() {
        end -= 1;
    }

    &bytes[start..end]
}

/// `Seed: qwdbpkgr` — split once on the colon, so a value that contains a colon
/// would still survive. `None` for a line with no colon at all, such as the blank
/// one at the end of the file.
fn key_value(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let colon = line.iter().position(|&byte| byte == b':')?;
    Some((trim(&line[..colon]), trim(&line[colon + 1..])))
}

/// An unsigned integer, read by hand. `usize` and not `u64` because both of these
/// are used as positions in the string, and turning one type into the other only
/// to index with it is the kind of noise that hides a real conversion.
fn number(bytes: &[u8]) -> usize {
    let mut value = 0usize;

    for &byte in bytes {
        if !byte.is_ascii_digit() {
            break;
        }
        value = value * 10 + (byte - b'0') as usize;
    }

    value
}

/// Read the three lines, whatever order they arrive in.
///
/// Unknown keys are ignored rather than refused: this is a key/value file, and
/// part 2 is allowed to add a parameter without making every parser in five
/// languages a lie about what it accepts.
fn parameters(input: &[u8]) -> Parameters<'_> {
    let mut seed: Option<&[u8]> = None;
    let mut start: Option<usize> = None;
    let mut length: Option<usize> = None;

    for line in input.split(|&byte| byte == b'\n') {
        let Some((key, value)) = key_value(line) else {
            continue;
        };

        match key {
            b"Seed" => seed = Some(value),
            b"Password start" => start = Some(number(value)),
            b"Password length" => length = Some(number(value)),
            _ => {}
        }
    }

    Parameters {
        seed: seed.expect("the input has no `Seed:` line"),
        start: start.expect("the input has no `Password start:` line"),
        length: length.expect("the input has no `Password length:` line"),
    }
}

/// The seed grown until it holds at least `needed` letters.
///
/// The window for step N is the letters at positions N through 2N-1 (1-based),
/// so the string must already be `2N` letters long. It always is: after k steps
/// the length is `seed + k(k+1)/2`, which from step 2 onwards is comfortably past
/// `2N`. The debug assertion says so at the line rather than leaving it to the
/// reader; the release build skips it because the loop's bound already stops at
/// the first length that is long enough.
fn extend(seed: &[u8], needed: usize) -> Vec<u8> {
    let mut text = Vec::with_capacity(needed.max(seed.len()));
    text.extend_from_slice(seed);

    let mut step = 1usize;
    while text.len() < needed {
        // `text.extend(text[from..to].iter().rev())` is the way to write this and
        // it does not compile: `extend` needs `&mut text` while the iterator is
        // still holding `&text`. Growing the vector, then reading the old letters
        // and writing the new ones by index, says the same thing in a way the
        // borrow checker can see is safe — the window is entirely behind `made`,
        // so nothing being written can be read.
        let made = text.len();
        let last = 2 * step - 2;
        debug_assert!(last < made, "step {step} would read past the string");

        text.resize(made + step, 0);
        for offset in 0..step {
            // `last - offset` walks the window backwards: that reversal *is* the
            // algorithm, not a detail of how it is implemented.
            text[made + offset] = text[last - offset];
        }

        step += 1;
    }

    text
}

/// The password: `length` letters starting at position `start`.
fn password(parameters: &Parameters) -> String {
    let last = parameters.start + parameters.length - 1;
    let text = extend(parameters.seed, last);

    // The puzzle counts letters from 1; subtracting one is what turns its `start`
    // into an index. An off-by-one here reads the password one letter to the
    // right, which is exactly the mistake the worked example is here to catch.
    let picked = &text[parameters.start - 1..last];

    std::str::from_utf8(picked)
        .expect("the seed is letters and copying letters gives letters")
        .to_owned()
}

/// The password.
///
/// `Answer::Text`, the third kind of answer: days 1–7 all answered with numbers
/// or a position, and this one asks for a word. The enum grows, `main.rs` still
/// formats with one `{}`, and no day has to know how another day's answer prints.
pub fn part1(input: &[u8]) -> Answer {
    Answer::Text(password(&parameters(input)))
}

/// Part 2's shift: the warden's new protocol adds a hundred trillion to the
/// `Password start` the input gives.
const LATER: u64 = 100_000_000_000_000;

/// The password with the start moved a hundred trillion letters out.
///
/// `u64` from here on, not `usize`: the positions are two hundred trillionths of
/// the address space's business, and a 32-bit `usize` would silently wrap.
pub fn part2(input: &[u8]) -> Answer {
    Answer::Text(password_later(&parameters(input)))
}

/// `length` letters from `start + LATER`, one jump at a time.
fn password_later(parameters: &Parameters) -> String {
    // The puzzle counts letters from 1; the jump counts indices from 0.
    let first = parameters.start as u64 - 1 + LATER;
    let letters: Vec<u8> = (0..parameters.length as u64)
        .map(|offset| letter_at(parameters.seed, first + offset))
        .collect();

    String::from_utf8(letters).expect("the seed is letters and copying letters gives letters")
}

/// The length of the string after `steps` steps: the seed, plus 1 + 2 + … +
/// `steps` letters. That triangle number is the whole reason part 2 is cheap.
///
/// The product stays inside `u64` because a hundred trillion letters is 14
/// million steps; a start a hundred thousand times larger would not, and would be
/// the moment to reach for `u128`.
fn length_after(seed: usize, steps: u64) -> u64 {
    seed as u64 + steps * (steps + 1) / 2
}

/// The fewest steps after which the string holds `needed` letters, counting the
/// letters from 1. Zero when the seed already holds that many.
///
/// This inverts a triangle number, so it is a square root and not a search:
/// `k(k+1) >= 2 * (needed - seed)`. The root is estimated in floating point and
/// then walked to the exact answer, because `f64` holds every integer a password
/// can point at (2^53) and the two loops make the answer exact even where it would
/// not. `u64::isqrt` is the same idea in software and measured twice as slow here
/// — 1.25 µs against 0.63 µs for part 2, best of 200, five runs each — because
/// part 2 asks for this root about sixty times and the hardware root is one
/// instruction.
fn steps_for(seed: usize, needed: u64) -> u64 {
    if needed <= seed as u64 {
        return 0;
    }

    let twice = 2 * (needed - seed as u64);
    let mut steps = (twice as f64).sqrt() as u64;

    while length_after(seed, steps) < needed {
        steps += 1;
    }
    while steps > 0 && length_after(seed, steps - 1) >= needed {
        steps -= 1;
    }

    steps
}

/// The letter at index `at` (from 0), without ever building the string.
///
/// The string is the seed followed by one block per step, and block k is the
/// reverse of a window of the string that came before it. So:
///
/// - find the step whose block holds `at` — a triangle number, hence `steps_for`;
/// - the block starts at index `length_after(.., steps - 1)`, so the letter is `offset`
///   letters into it;
/// - block k's letter at `offset` is letter `2k-2-offset` of the string before it,
///   because the block *is* that window backwards;
/// - and from there the same question is asked of a shorter string.
///
/// The loop is short even a hundred trillion letters out. A letter inside the
/// newest block lands below index `2k`, and `2k` letters need only about
/// `2*sqrt(k)` steps, so the count divides down 14 000 000 → 7 500 → 175 → 26 →
/// 10 → 6 → 4 → 2 → 1. Nine rounds, where the answer's own string would be a
/// hundred trillion bytes and would not fit in memory at all.
fn letter_at(seed: &[u8], mut at: u64) -> u8 {
    let mut steps = steps_for(seed.len(), at + 1);

    loop {
        if steps == 0 {
            return seed[at as usize];
        }

        let before = length_after(seed.len(), steps - 1);
        if at < before {
            // Older than this step's block. Jump straight to the first string
            // that already holds it instead of walking down one step at a time:
            // this is what turns 14 million rounds into nine.
            steps = steps_for(seed.len(), at + 1);
            continue;
        }

        at = 2 * steps - 2 - (at - before);
        steps -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The worked example: seed `abcde`, password from letter 60, eight long.
    const EXAMPLE: &[u8] = b"Seed: abcde\nPassword start: 60\nPassword length: 8\n";

    /// The string the puzzle prints after step 11 — 71 letters. Typed out from the
    /// diagram on purpose: it checks every step at once, including the ones where
    /// the window runs off the seed and into letters this algorithm just made.
    const AFTER_ELEVEN: &str =
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";

    #[test]
    fn the_worked_example_gives_the_worked_password() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn the_steps_match_the_diagram() {
        // Each of these is one line of the diagram, and each is a prefix of the
        // next: a step that copies the wrong window still ends up the right
        // length, so length alone would never catch it.
        assert_eq!(extend(b"abcde", 6), b"abcdea");
        assert_eq!(extend(b"abcde", 8), b"abcdeacb");
        assert_eq!(extend(b"abcde", 11), b"abcdeacbedc");
        assert_eq!(extend(b"abcde", 20), b"abcdeacbedccaedebcae");
        assert_eq!(extend(b"abcde", 71), AFTER_ELEVEN.as_bytes());
    }

    #[test]
    fn the_password_is_read_from_position_one() {
        // The 1-based `start` is the whole off-by-one: position 1 is the first
        // letter, and a parser that indexes by `start` would answer `bcde` here.
        assert_eq!(password(&parameters(EXAMPLE)), "dceacbed");

        let from_the_start = parameters(b"Seed: abcde\nPassword start: 1\nPassword length: 5\n");
        assert_eq!(password(&from_the_start), "abcde");
    }

    #[test]
    fn parameters_are_read_by_name_and_in_any_order() {
        let shuffled = parameters(b"Password length: 8\nSeed: abcde\nPassword start: 60\n");

        assert_eq!(shuffled.seed, b"abcde");
        assert_eq!(shuffled.start, 60);
        assert_eq!(shuffled.length, 8);
    }

    #[test]
    fn a_seed_keeps_no_stray_whitespace() {
        // A `\r\n` paste must not put `\r` in the seed, and the value's leading
        // space is part of the format, not part of the seed.
        let windows = parameters(b"Seed: abcde\r\nPassword start: 60\r\nPassword length: 8\r\n");

        assert_eq!(windows.seed, b"abcde");
        assert_eq!(windows.start, 60);
        assert_eq!(windows.length, 8);
    }

    #[test]
    fn part_two_is_the_puzzles_own_password() {
        // The puzzle spells out what the worked example becomes once the start
        // is a hundred trillion later, which is the only ground truth for the
        // jump that is not this code checking itself.
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }

    #[test]
    fn the_jump_agrees_with_the_string_it_jumps_over() {
        // Every index of a string grown for 60 steps, against the string itself:
        // the jump has to be right at block boundaries and inside blocks, and a
        // step that copied the wrong window shows up here and nowhere else.
        let seed = b"abcde";
        let text = extend(seed, length_after(seed.len(), 60) as usize);

        for (at, &letter) in text.iter().enumerate() {
            assert_eq!(letter_at(seed, at as u64), letter, "index {at}");
        }
    }

    #[test]
    fn the_jump_agrees_at_the_block_boundaries_of_a_longer_string() {
        // A thousand steps, sampled where a triangle number meets its block: the
        // first letter of a block, the last one (which is the *first* letter of
        // the window it reversed), and the edges around them.
        let seed = b"qwdbpkgr";
        let text = extend(seed, length_after(seed.len(), 1000) as usize);

        for steps in [1u64, 2, 3, 17, 500, 999, 1000] {
            let first = length_after(seed.len(), steps - 1);
            let last = length_after(seed.len(), steps) - 1;

            for at in [first, first + 1, (first + last) / 2, last - 1, last] {
                assert_eq!(
                    letter_at(seed, at),
                    text[at as usize],
                    "index {at} (block {steps})"
                );
            }
        }
    }

    #[test]
    fn the_step_count_inverts_the_triangle_number() {
        // `steps_for` is the closed form the jump leans on, so it is checked at
        // every boundary of the first two hundred steps, from both sides: the
        // last letter a step adds still belongs to that step, and one past it is
        // the first letter of the next.
        for steps in 0..200u64 {
            let end = length_after(5, steps);

            assert_eq!(steps_for(5, end), steps, "the last letter of step {steps}");
            assert_eq!(steps_for(5, end + 1), steps + 1, "one past step {steps}");
        }
    }
}
