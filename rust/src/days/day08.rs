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
}
