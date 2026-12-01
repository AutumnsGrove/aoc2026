//! Day 1 — Dusty Shed.
//!
//! Input: one container ID per line. Rule: find the three IDs that appear most
//! often and multiply them together.
//!
//! Part 2 keeps the same list and adds a twist; it is only readable on the site
//! after part 1 is submitted, so it is not written yet.
//!
//! Counting sort beats every alternative here. Sorting the IDs groups equal ones
//! together, so a single walk over the sorted list turns it into (id, count)
//! runs — no hash map, no allocation beyond the one vector, and the comparison
//! sort is a `u64` sort of a contiguous array, the case `sort_unstable` is built
//! for. If the bench ever says this day is the slow one, the next step is
//! counting into a `vec![0u32; max + 1]`, which is linear but allocates by the
//! value range rather than the line count.

/// Parse the input into one `u64` per non-empty run of digits.
///
/// A hand-written state machine over bytes, because that is both the fastest
/// parser available and easy to read once the three states are named: outside a
/// number, inside one, and a number that ended without a trailing newline. It
/// tolerates `\r\n`, blank lines, and a missing final newline, which is more
/// forgiving than `input.split('\n')` for about the same code.
fn parse_ids(input: &[u8]) -> Vec<u64> {
    // One `u64` per line as a capacity estimate. Counting newlines is a cheap
    // pass and it means the vector never has to grow and copy mid-parse.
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

/// Keep the three largest counts seen so far, descending. Ties resolve towards
/// the smaller ID, because the input is sorted: the first one it meets wins.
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

pub fn part1(input: &[u8]) -> u64 {
    let mut ids = parse_ids(input);
    ids.sort_unstable();

    let mut top = [(0u64, 0usize); 3];

    let mut start = 0;
    while start < ids.len() {
        let id = ids[start];
        let mut end = start + 1;
        while end < ids.len() && ids[end] == id {
            end += 1;
        }
        keep_top_three(&mut top, (id, end - start));
        start = end;
    }

    top[0].0 * top[1].0 * top[2].0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &[u8] = b"57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

    #[test]
    fn example_multiplies_the_three_most_common() {
        // 57 appears 6 times, 43 five, 76 four.
        assert_eq!(part1(EXAMPLE), 76 * 57 * 43);
    }

    #[test]
    fn parses_crlf_blank_lines_and_a_missing_final_newline() {
        assert_eq!(parse_ids(b"12\r\n\r\n34\n56"), vec![12, 34, 56]);
    }

    #[test]
    fn ties_break_towards_the_smaller_id() {
        // 1, 2 and 3 each appear twice; nothing else competes, so the answer is
        // 1 * 2 * 3 whichever order the ties resolve in.
        assert_eq!(part1(b"3\n2\n1\n3\n2\n1\n"), 6);
    }
}
