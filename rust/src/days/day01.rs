//! Day 1 — Dusty Shed.
//!
//! Input: one container ID per line. The IDs come in a shape that makes both
//! answers well-defined: exactly three IDs at the top of the frequency table,
//! and exactly three at the bottom.
//!
//! - Part 1: multiply the three **most** common IDs.
//! - Part 2: multiply the three **least** common IDs.
//!
//! Both are the same walk over the same frequency table read from opposite ends,
//! so the work is shared: parse and sort once, then hand the runs to whichever
//! direction is wanted.
//!
//! Sorting is what makes counting cheap: equal IDs become adjacent, so one pass
//! over the sorted slice turns it into (id, count) runs and both answers fall out
//! of a three-element array. The alternative — a `vec![0u32; max + 1]` counting
//! array, the way `c/day01.c` does it — is linear instead of `n log n` and
//! measurably faster on this input; see `results/README.md` for the numbers and
//! for why the Rust side still sorts. If the bench ever says day 1 is the day
//! that breaks the second, that is the change to make.
use super::Answer;

/// Parse the input into one `u64` per non-empty run of digits.
///
/// A hand-written state machine over bytes, because it is both the fastest
/// parser available and easy to read once the two states are named: outside a
/// number, and inside one. It tolerates `\r\n`, blank lines, and a missing final
/// newline, which is more forgiving than a `split('\n')` for about the same code.
fn parse_ids(input: &[u8]) -> Vec<u64> {
    // One `u64` per line as a capacity estimate. Counting newlines is a cheap
    // pass, and it means the vector never grows and copies mid-parse.
    let newlines = input.iter().filter(|&&byte| byte == b'\n').count();
    let mut ids = Vec::with_capacity(newlines + 1);

    let mut value: u64 = 0;
    let mut in_digits = false;

    for &byte in input {
        if byte.is_ascii_digit() {
            value = value * 10 + u64::from(byte - b'0');
            in_digits = true;
        } else if in_digits {
            ids.push(value);
            value = 0;
            in_digits = false;
        }
    }

    if in_digits {
        ids.push(value);
    }

    ids
}

/// The sorted IDs, which is the only form either part needs.
fn sorted_ids(input: &[u8]) -> Vec<u64> {
    let mut ids = parse_ids(input);
    ids.sort_unstable();
    ids
}

/// Walk equal runs of a sorted slice, yielding `(id, how many times)`.
///
/// An iterator rather than a vector of runs: nothing is allocated, and the
/// caller's `for` loop compiles to the same straight-line code it would have
/// written by hand. `from_fn` holds the cursor in its closure, which is why it
/// needs `move` and why the borrow of `ids` has to outlive it.
fn runs(ids: &[u64]) -> impl Iterator<Item = (u64, usize)> + '_ {
    let mut cursor = 0;

    std::iter::from_fn(move || {
        if cursor >= ids.len() {
            return None;
        }

        let id = ids[cursor];
        let start = cursor;
        while cursor < ids.len() && ids[cursor] == id {
            cursor += 1;
        }

        Some((id, cursor - start))
    })
}

/// Keep the three largest counts seen so far, descending. A candidate has to
/// beat the worst of the three, so on a tie the first one seen wins — and since
/// the walk is in ascending ID order, that is the smaller ID.
fn keep_top_three(top: &mut [(u64, usize); 3], candidate: (u64, usize)) {
    if candidate.1 <= top[2].1 {
        return;
    }

    let slot = if candidate.1 > top[0].1 {
        0
    } else if candidate.1 > top[1].1 {
        1
    } else {
        2
    };

    // Shift the tail down one, then drop the candidate in. Three elements, so
    // this is cheaper than any clever thing and obviously correct.
    for i in (slot + 1..3).rev() {
        top[i] = top[i - 1];
    }
    top[slot] = candidate;
}

/// The mirror image: three smallest counts, ascending. The empty slots start at
/// `usize::MAX` so the first three candidates always land, and nothing can beat
/// a full slot by accident.
fn keep_bottom_three(bottom: &mut [(u64, usize); 3], candidate: (u64, usize)) {
    if candidate.1 >= bottom[2].1 {
        return;
    }

    let slot = if candidate.1 < bottom[0].1 {
        0
    } else if candidate.1 < bottom[1].1 {
        1
    } else {
        2
    };

    for i in (slot + 1..3).rev() {
        bottom[i] = bottom[i - 1];
    }
    bottom[slot] = candidate;
}

pub fn part1(input: &[u8]) -> Answer {
    let ids = sorted_ids(input);

    let mut top = [(0u64, 0usize); 3];
    for run in runs(&ids) {
        keep_top_three(&mut top, run);
    }

    Answer::Number(top[0].0 * top[1].0 * top[2].0)
}

pub fn part2(input: &[u8]) -> Answer {
    let ids = sorted_ids(input);

    let mut bottom = [(0u64, usize::MAX); 3];
    for run in runs(&ids) {
        keep_bottom_three(&mut bottom, run);
    }

    Answer::Number(bottom[0].0 * bottom[1].0 * bottom[2].0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &[u8] =
        b"57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

    #[test]
    fn example_multiplies_the_three_most_common() {
        // 57 appears 6 times, 43 five, 76 four.
        assert_eq!(part1(EXAMPLE), 76 * 57 * 43);
    }

    #[test]
    fn example_multiplies_the_three_least_common() {
        // 55 appears once, 45 twice, 78 three times.
        assert_eq!(part2(EXAMPLE), 45 * 78 * 55);
    }

    #[test]
    fn parses_crlf_blank_lines_and_a_missing_final_newline() {
        assert_eq!(parse_ids(b"12\r\n\r\n34\n56"), vec![12, 34, 56]);
    }

    #[test]
    fn ties_break_towards_the_smaller_id() {
        // 1, 2 and 3 each appear twice; nothing else competes, so the answer is
        // 1 * 2 * 3 whichever way the ties resolve.
        assert_eq!(part1(b"3\n2\n1\n3\n2\n1\n"), 6);
        assert_eq!(part2(b"3\n2\n1\n3\n2\n1\n"), 6);
    }

    #[test]
    fn both_parts_read_one_frequency_table_from_opposite_ends() {
        // Counts: 7 -> 5, 8 -> 3, 9 -> 1.
        assert_eq!(part1(b"7\n7\n7\n7\n7\n8\n8\n8\n9\n"), 7 * 8 * 9);
        assert_eq!(part2(b"7\n7\n7\n7\n7\n8\n8\n8\n9\n"), 9 * 8 * 7);
    }
}
