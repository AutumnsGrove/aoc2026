//! Day 2 — the waypoint robot.
//!
//! Waypoints repeat `roygbv` forever; the robot starts on a red one. Each letter
//! of the program sends it forward to the *next* waypoint of that colour.
//!
//! - Part 1: the total distance walked.
//!
//! Two observations turn the whole thing into one pass with no state but the
//! colour it is standing on:
//!
//! - The robot always stops on a waypoint of the colour it was told to find, so
//!   its position mod 6 *is* that colour. There is no absolute position to track.
//! - Which means the distance only ever depends on the pair (colour it left,
//!   colour it wants), a 6×6 table with 36 entries that can be precomputed at
//!   compile time.

/// Colour index of every byte, `6` meaning "not a colour, skip it".
///
/// A 256-entry table is 256 bytes of `static` read straight out of the binary,
/// which is cheaper than branching on the byte and also what makes the parse
/// loop below a single load. Newlines and a trailing `\r` land on `6`.
const COLOR: [u8; 256] = {
    let mut table = [6u8; 256];
    table[b'r' as usize] = 0;
    table[b'o' as usize] = 1;
    table[b'y' as usize] = 2;
    table[b'g' as usize] = 3;
    table[b'b' as usize] = 4;
    table[b'v' as usize] = 5;
    table
};

/// `DIST[from][to]` — the steps forward from a waypoint of colour `from` to the
/// next one of colour `to`. Zero steps means a full lap of six, never nothing:
/// a colour is always six ahead of itself.
const DIST: [[u8; 6]; 6] = {
    let mut table = [[0u8; 6]; 6];
    let mut from = 0;
    while from < 6 {
        let mut to = 0;
        while to < 6 {
            let steps = (to + 6 - from) % 6;
            table[from][to] = if steps == 0 { 6 } else { steps as u8 };
            to += 1;
        }
        from += 1;
    }
    table
};

/// Walk the program, adding up the distance of every hop.
fn total_distance(input: &[u8]) -> u64 {
    let mut total = 0u64;
    // The robot starts on a red waypoint, which is colour 0.
    let mut at = 0usize;

    for &byte in input {
        let to = usize::from(COLOR[byte as usize]);
        if to == 6 {
            continue;
        }
        total += u64::from(DIST[at][to]);
        at = to;
    }

    total
}

pub fn part1(input: &[u8]) -> u64 {
    total_distance(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_worked_example() {
        // roygbv: 6 then five single steps.
        assert_eq!(part1(b"roygbv"), 11);
    }

    #[test]
    fn stepping_backwards_means_almost_a_full_lap() {
        // Each hop is 5: five, then 6, 6, 6, 6, 6 once it is chasing itself.
        assert_eq!(part1(b"vvvvvv"), 35);
    }

    #[test]
    fn vbgyor_wraps_around_the_colours() {
        assert_eq!(part1(b"vbgyor"), 30);
    }

    #[test]
    fn the_walkthrough_from_the_puzzle() {
        // obbvb: 1, 3, 6, 1, 5.
        assert_eq!(part1(b"obbvb"), 16);
    }

    #[test]
    fn the_first_letter_is_measured_from_red() {
        assert_eq!(part1(b"r"), 6);
        assert_eq!(part1(b"o"), 1);
        assert_eq!(part1(b"v"), 5);
    }

    #[test]
    fn whitespace_is_not_a_waypoint() {
        assert_eq!(part1(b"roygbv\n"), 11);
        assert_eq!(part1(b"ro\r\n"), 7);
    }

    #[test]
    fn an_empty_program_walks_nowhere() {
        assert_eq!(part1(b""), 0);
    }
}
