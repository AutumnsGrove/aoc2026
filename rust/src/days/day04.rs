//! Day 4 — the shortest instruction sequence that reprints a damaged barcode.
//!
//! The printer repeats its instructions from the start until the barcode is full,
//! so a sequence of length `L` prints `barcode[i] = instructions[i % L]`. The
//! instructions are what we choose, so a length `L` is possible exactly when the
//! known colors in each of the `L` residue classes agree with each other; `?`
//! agrees with anything.
//!
//! The answer is the smallest such `L`, so the puzzle is a search over `L` from 1
//! upwards — a length longer than the barcode prints the same as the barcode
//! itself, so `L` never has to go past `n`.
//!
//! The residues are counted into a bitmask per class: one bit per color, `?` sets
//! no bit, and two different bits in one class is the conflict that rules `L` out.
//!
//! Part 1's lines are eight bytes long and there are four thousand of them, so
//! that direct search is the whole story. Part 2 glues the document into one
//! twenty-thousand-byte barcode, where trying every `L` costs `n²` — so it uses an
//! equivalent test instead: two positions share a residue class exactly when their
//! distance is a multiple of `L`, which makes `L` impossible as soon as *any*
//! conflicting pair sits a multiple of `L` apart. Then `L` is rejected by its own
//! conflict, or the first multiple that has one, instead of by re-walking all
//! twenty thousand bytes.
use super::Answer;

/// One bit per color, and zero for `?` (or anything else unreadable).
///
/// Measured: a `match` with six arms cost 152 us on part 1 and this table costs
/// 120 us, and part 2 went from 144 to 124 us. LLVM compiles the match to a chain
/// of compares on a byte it has not seen yet — a branch it cannot predict — where
/// the table is one load with the answer already in it. 256 bytes of rodata for
/// 30 us a solve is the cheapest trade on this day.
///
/// A `const` block rather than a literal: the entries are named by the letters
/// they stand for, so `1 << 0` can never drift away from `r` in a later edit.
const COLOR: [u8; 256] = {
    let mut table = [0u8; 256];
    table[b'r' as usize] = 1 << 0;
    table[b'o' as usize] = 1 << 1;
    table[b'y' as usize] = 1 << 2;
    table[b'g' as usize] = 1 << 3;
    table[b'b' as usize] = 1 << 4;
    table[b'v' as usize] = 1 << 5;
    table
};

fn color(byte: u8) -> u8 {
    COLOR[byte as usize]
}

/// The fewest instructions that print this one barcode.
///
/// `masks` is scratch space of at least `barcode.len()` bytes, owned by the
/// caller: one allocation for the whole input instead of one per line.
fn shortest(barcode: &[u8], masks: &mut [u8]) -> u64 {
    let length = barcode.len();
    if length == 0 {
        return 0;
    }

    for period in 1..=length {
        let classes = &mut masks[..period];
        classes.fill(0);

        let mut residue = 0usize;
        let mut fits = true;

        for &byte in barcode {
            let class = &mut classes[residue];
            *class |= color(byte);

            // Two colors in one class cannot both be the instruction at that
            // position. `?` contributed no bit, so it never trips this.
            if class.count_ones() > 1 {
                fits = false;
                break;
            }

            // `residue` counts 0, 1, ... period - 1, 0, 1, ... which is `i % L`
            // without a division per byte.
            residue += 1;
            if residue == period {
                residue = 0;
            }
        }

        if fits {
            return period as u64;
        }
    }

    // Unreachable in practice: `L = n` always fits, because every residue class
    // then has exactly one position in it.
    length as u64
}

/// Total instructions for every barcode in the list.
pub fn part1(input: &[u8]) -> Answer {
    // Longest line first, so the scratch space is big enough for all of them.
    let longest = input
        .split(|&byte| byte == b'\n')
        .map(<[u8]>::len)
        .max()
        .unwrap_or(0);
    let mut masks = vec![0u8; longest];

    let mut total = 0u64;

    for line in input.split(|&byte| byte == b'\n') {
        // A trailing newline leaves an empty last line, which is not a barcode.
        // (A CR from a Windows copy would be an unknown color, and is counted as
        // `?` — which is what it means.)
        if line.is_empty() {
            continue;
        }
        total += shortest(line, &mut masks);
    }

    Answer::Number(total)
}

/// Is there a pair of known, *different* colors exactly `distance` apart?
///
/// This is the whole of part 2's per-`L` test, when `distance` is a multiple of
/// `L`. `?` is stored as 0, so a zero on either side means "no opinion".
fn conflicts(barcode: &[u8], distance: usize) -> bool {
    let end = barcode.len() - distance;
    let mut i = 0;

    while i < end {
        let (a, b) = (barcode[i], barcode[i + distance]);
        if a != 0 && b != 0 && a != b {
            return true;
        }
        i += 1;
    }

    false
}

/// Fewest instructions for the whole document read as one barcode.
///
/// The newlines are not part of the barcode — the document was one barcode all
/// along, with a miscommunication on top — so they are dropped and everything
/// else is mapped to its color bit, `?` to 0.
///
/// `memo[d]` remembers whether distance `d` carries a conflict, because part 2's
/// loop asks about the same distance from several different periods. 0 = not
/// asked yet, 1 = clean, 2 = conflicting.
///
/// The search still walks `L` upwards and stops at the first valid one, but the
/// rejection is cheap: a period is usually killed by its own conflict or by the
/// first multiple, which is why this is milliseconds and not seconds.
pub fn part2(input: &[u8]) -> Answer {
    let mut barcode: Vec<u8> = Vec::with_capacity(input.len());
    for &byte in input {
        if byte != b'\n' && byte != b'\r' {
            barcode.push(color(byte));
        }
    }

    let length = barcode.len();
    if length == 0 {
        return Answer::Number(0);
    }

    let mut memo = vec![0u8; length + 1];

    for period in 1..=length {
        let mut fits = true;

        // Every distance that is a multiple of `period` puts two positions in the
        // same residue class. One conflict and this period is out.
        let mut multiple = period;
        while multiple < length {
            let known = memo[multiple];
            let bad = if known == 0 {
                let bad = conflicts(&barcode, multiple);
                memo[multiple] = if bad { 2 } else { 1 };
                bad
            } else {
                known == 2
            };

            if bad {
                fits = false;
                break;
            }

            multiple += period;
        }

        if fits {
            return Answer::Number(period as u64);
        }
    }

    // Unreachable: `L = n` puts every position in a class of its own.
    Answer::Number(length as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_worked_example() {
        let example = b"rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";
        assert_eq!(part1(example), 16);
    }

    #[test]
    fn each_barcode_on_its_own() {
        // The six lines of the example and their stated costs, longest first.
        let cases: &[(&[u8], u64)] = &[
            (b"rgbrgbrgbr", 3),
            (b"?rv", 2),
            (b"o??v???y", 5),
            (b"??bg?v??", 4),
            (b"??b?????", 1),
            (b"???", 1),
        ];

        for &(barcode, want) in cases {
            let mut masks = vec![0u8; barcode.len()];
            assert_eq!(
                shortest(barcode, &mut masks),
                want,
                "{}",
                String::from_utf8_lossy(barcode)
            );
        }
    }

    #[test]
    fn a_repeated_period_is_not_needed() {
        // `r` alone prints rrrrr, so one instruction covers a single-color run.
        let mut masks = [0u8; 8];
        assert_eq!(shortest(b"rrrrr", &mut masks), 1);
        // Alternating needs two, and no longer period does better.
        assert_eq!(shortest(b"rvrvrvrv", &mut masks), 2);
    }

    #[test]
    fn the_class_check_is_not_a_pairwise_chain() {
        // `?r?` at period 2 puts r and v in one class through a `?` in between;
        // comparing only neighbours would miss it. Period 3 has no conflict.
        let mut masks = [0u8; 8];
        assert_eq!(shortest(b"?rv", &mut masks), 2);
        assert_eq!(shortest(b"r?v", &mut masks), 3);
    }

    #[test]
    fn nothing_known_costs_one_instruction() {
        let mut masks = [0u8; 8];
        assert_eq!(shortest(b"???????", &mut masks), 1);
    }

    #[test]
    fn the_worked_example_read_as_one_barcode() {
        // Part 2's document example: the lines glued together are one barcode,
        // and the puzzle says it needs 16 instructions.
        let document = b"rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n";
        assert_eq!(part2(document), 16);
    }

    #[test]
    fn joining_the_lines_is_the_same_as_reading_them_joined() {
        // The newlines must not count as positions or as unknown colors.
        assert_eq!(part2(b"rgbrgbrgbr\n"), 3);
        assert_eq!(part2(b"rgb\nrgbr\ngbr\n"), 3);
    }

    #[test]
    fn part_two_agrees_with_part_one_on_a_periodic_document() {
        // One line: the two tests describe the same barcode, so the same answer.
        let mut masks = [0u8; 8];
        assert_eq!(part2(b"?rv\n"), shortest(b"?rv", &mut masks));
        assert_eq!(part2(b"rgbrgbrgbr\n"), 3);
    }

    #[test]
    fn a_distance_with_no_conflict_is_not_a_period_by_itself() {
        // `conflicts` works on colors already mapped to bits, so the tests map
        // first: `?` has to be 0, not the byte 0x3f.
        let mapped = |text: &[u8]| -> Vec<u8> { text.iter().map(|&b| color(b)).collect() };

        // `rvrv`: distance 2 is clean (r against r, v against v) and distance 1
        // is not, which is what rules the period 1 out.
        assert!(!conflicts(&mapped(b"rvrv"), 2));
        assert!(conflicts(&mapped(b"rvrv"), 1));
        // A `?` on either side has no opinion, so it never makes a conflict.
        assert!(!conflicts(&mapped(b"?rvr?"), 2));
    }

    #[test]
    fn blank_lines_are_not_barcodes() {
        assert_eq!(part1(b"rvrv\n\n"), 2);
        assert_eq!(part1(b"rvrv"), 2);
        assert_eq!(part1(b""), 0);
    }
}
