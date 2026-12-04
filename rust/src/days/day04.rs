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

/// One bit per color, and zero for `?` (or anything else unreadable).
///
/// A match rather than a 256-entry table: six arms compile to a handful of
/// compares, and the table would be 256 bytes of cache for the same answer.
fn color(byte: u8) -> u8 {
    match byte {
        b'r' => 1 << 0,
        b'o' => 1 << 1,
        b'y' => 1 << 2,
        b'g' => 1 << 3,
        b'b' => 1 << 4,
        b'v' => 1 << 5,
        _ => 0,
    }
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
pub fn part1(input: &[u8]) -> u64 {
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

    total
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
    fn blank_lines_are_not_barcodes() {
        assert_eq!(part1(b"rvrv\n\n"), 2);
        assert_eq!(part1(b"rvrv"), 2);
        assert_eq!(part1(b""), 0);
    }
}
