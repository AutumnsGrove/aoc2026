//! Day 6 — the tangled lighting system: a square grid of lights, handed to us as
//! adjacency lists instead of a picture.
//!
//! Each line is `light-neighbour,neighbour,...` and connections have no
//! direction, so the input is an undirected graph. The Elves call it a grid
//! because that is what the wires physically make; the job is to find where each
//! light sits in that grid without ever drawing it.
//!
//! The graph *is* a square grid, and a square grid can be recognised from one
//! fact: only the four corners touch exactly two lights. Everything on an edge
//! (not at a corner) touches three, and everything inside touches four. Two
//! breadth-first searches from a corner are then enough to give every light a
//! `(row, column)`, with no drawing anywhere:
//!
//! - From one corner, the corner diagonally across it is `2m` steps away, where
//!   the grid is `m + 1` lights on a side.
//! - The corner *beside* the first one is the corner at distance `m`.
//! - A light's distance from the first corner is `row + column`, and from the
//!   corner beside it `row + (m - column)`. Two equations, two unknowns.
//!
//! That frame is one of eight equally good ones — nothing in the wires says which
//! way up the grid is, or which corner is which. Part 1 does not care: the middle
//! light is at `(m/2, m/2)` in every frame. Part 2 does, and the answer is the
//! eight `SYMMETRIES` below: the three lights the puzzle pins down are enough to
//! pick exactly one of them, plus where the grid sits.

use super::Answer;

/// The wiring diagram, as adjacency lists in one flat array.
///
/// `edges[starts[id] as usize .. starts[id + 1] as usize]` are the neighbours of
/// light `id`. Light IDs are dense enough (they run up to a few thousand) that an
/// index by ID beats a hash map, and a light that the input never mentions — an
/// ID in a gap — simply gets an empty slice, because its two offsets are equal.
struct Wires {
    starts: Vec<u32>,
    edges: Vec<u32>,
}

/// Every wire in the input as a flattened pair of IDs: `wires[2k]` and
/// `wires[2k + 1]` are the two ends of one wire.
///
/// One pass over the bytes, one branch each. A digit extends the number being
/// read; a dash means "that number was the light at the start of the line"; any
/// other byte ends the number being read, and a number that ends is a neighbour
/// of the current light, so the pair goes out. The comma between neighbours and
/// the newline at the end of a line are both "any other byte", which is why
/// neither one is mentioned — and why nothing needs trimming.
fn parse(input: &[u8]) -> Vec<u32> {
    let mut wires = Vec::with_capacity(input.len() / 3);

    // The number being read, and the light whose line we are on. IDs are
    // positive, so `0` means "no number in hand yet".
    let mut number = 0u32;
    let mut light = 0u32;

    for &byte in input {
        if byte.is_ascii_digit() {
            number = number * 10 + (byte - b'0') as u32;
        } else if byte == b'-' {
            light = number;
            number = 0;
        } else if number != 0 {
            wires.push(light);
            wires.push(number);
            number = 0;
        }
    }

    wires
}

/// Count how many lights each light touches.
fn degree(wires: &Wires, light: u32) -> u32 {
    let start = wires.starts[light as usize];
    let end = wires.starts[light as usize + 1];
    end - start
}

/// The neighbours of `light`.
fn neighbours(wires: &Wires, light: u32) -> &[u32] {
    let start = wires.starts[light as usize] as usize;
    let end = wires.starts[light as usize + 1] as usize;
    &wires.edges[start..end]
}

/// Turn the flat wire pairs into adjacency lists.
///
/// Counting-sort style, because it is one pass to count and one to place instead
/// of a `Vec` per light: the offsets are a prefix sum over the degrees, and the
/// `cursor` is how many neighbours of each light have been placed so far.
fn layout(wires: &[u32]) -> Wires {
    let size = wires.iter().copied().max().unwrap_or(0) as usize + 1;

    let mut starts = vec![0u32; size + 1];
    for &light in wires {
        starts[light as usize + 1] += 1;
    }
    for at in 1..=size {
        starts[at] += starts[at - 1];
    }

    let mut cursor = starts[..size].to_vec();
    let mut edges = vec![0u32; wires.len()];

    for pair in wires.chunks_exact(2) {
        let (a, b) = (pair[0] as usize, pair[1] as usize);

        // Each wire goes in twice: once for each end, since it has no direction.
        edges[cursor[a] as usize] = pair[1];
        cursor[a] += 1;
        edges[cursor[b] as usize] = pair[0];
        cursor[b] += 1;
    }

    Wires { starts, edges }
}

/// Breadth-first distances from `from`, written into `dist`, and the light that
/// came out furthest away.
///
/// The queue is a `Vec` walked with a `head` index: nothing is ever removed from
/// the front, so the whole search is one allocation. `dist` starts at `u32::MAX`
/// — "not reached" — and a light whose distance is still that is the only test for
/// "new", because distances are never revisited.
fn distances(wires: &Wires, from: u32, dist: &mut [u32]) -> u32 {
    dist.fill(u32::MAX);
    dist[from as usize] = 0;

    let mut queue = Vec::with_capacity(dist.len());
    queue.push(from);

    let mut head = 0;
    let mut furthest = from;

    while head < queue.len() {
        let light = queue[head];
        head += 1;
        let next_distance = dist[light as usize] + 1;

        for &next in neighbours(wires, light) {
            if dist[next as usize] == u32::MAX {
                dist[next as usize] = next_distance;
                // Breadth-first order means the last light discovered is one of
                // the furthest, so this needs no comparison at all.
                furthest = next;
                queue.push(next);
            }
        }
    }

    furthest
}

/// The grid in its own coordinates, before it has been flipped or turned.
struct Board {
    /// `(row, column)` for each light, indexed by ID. `(-1, -1)` means the input
    /// never mentions that ID — no real coordinate is negative.
    coords: Vec<(i64, i64)>,
    /// Corner to opposite corner, in steps: `2m` for `m + 1` lights on a side.
    across: i64,
}

/// Give every light a `(row, column)` in a frame the corners define.
///
/// Both parts want this, so it is one function they share: the puzzle's two
/// questions are "which light is in the middle" and "where does this one land",
/// and both are questions about the same board.
fn board(input: &[u8]) -> Board {
    let wires = layout(&parse(input));
    let lights = wires.starts.len() - 1;

    let mut from_first = vec![u32::MAX; lights];
    let mut from_beside = vec![u32::MAX; lights];

    // A light touching exactly two others is a corner of the square.
    let corners: Vec<u32> = (0..lights as u32)
        .filter(|&id| degree(&wires, id) == 2)
        .collect();
    assert_eq!(corners.len(), 4, "the wires do not form a square grid");

    let first = corners[0];
    let far = distances(&wires, first, &mut from_first);
    let across = i64::from(from_first[far as usize]);
    let m = across / 2;

    let beside = *corners
        .iter()
        .find(|&&id| id != first && i64::from(from_first[id as usize]) == m)
        .expect("no corner beside the first one");
    distances(&wires, beside, &mut from_beside);

    let mut coords = vec![(-1, -1); lights];
    for (id, at) in coords.iter_mut().enumerate() {
        if from_first[id] == u32::MAX {
            continue;
        }

        // `row + column` plus `row + (m - column)` is `2 * row + m`.
        let sum = i64::from(from_first[id]) + i64::from(from_beside[id]);
        let row = (sum - m) / 2;
        *at = (row, i64::from(from_first[id]) - row);
    }

    Board { coords, across }
}

/// The eight ways to turn a square over and around, as
/// `(swap the axes?, sign of the first, sign of the second)`.
///
/// Four rotations and four reflections is the whole list: nothing else maps a
/// square grid onto itself, so these are the only orientations the grid can be
/// in before the puzzle tells us which way is up.
const SYMMETRIES: [(bool, i64, i64); 8] = [
    (false, 1, 1),
    (false, 1, -1),
    (false, -1, 1),
    (false, -1, -1),
    (true, 1, 1),
    (true, 1, -1),
    (true, -1, 1),
    (true, -1, -1),
];

/// One of those eight, applied to a position.
fn turn(swap: bool, first_sign: i64, second_sign: i64, at: (i64, i64)) -> (i64, i64) {
    let (row, column) = at;
    if swap {
        (first_sign * column, second_sign * row)
    } else {
        (first_sign * row, second_sign * column)
    }
}

/// Where light `wanted` lands once the grid is oriented so that lights 1, 2 and 3
/// sit on `anchors`.
///
/// One anchor is enough to place the grid once the turn is chosen — it fixes the
/// shift — and the other two are what choose the turn: only one of the eight puts
/// all three lights where the puzzle says they go.
fn orient(board: &Board, wanted: usize, anchors: [(i64, i64); 3]) -> (i64, i64) {
    for &(swap, first_sign, second_sign) in &SYMMETRIES {
        let lands = |light: usize| turn(swap, first_sign, second_sign, board.coords[light]);

        let first = lands(1);
        let shift = (anchors[0].0 - first.0, anchors[0].1 - first.1);

        let placed = |light: usize| {
            let (row, column) = lands(light);
            (row + shift.0, column + shift.1)
        };

        if placed(2) == anchors[1] && placed(3) == anchors[2] {
            return placed(wanted);
        }
    }

    panic!("no orientation puts lights 1, 2 and 3 where the puzzle says");
}

/// The ID of the light in the exact middle of the grid.
pub fn part1(input: &[u8]) -> Answer {
    let board = board(input);

    // `across` is `2m`, so the middle light is at `(m/2, m/2)`. It exists because
    // the puzzle asks for *the* middle light, which is only true for an odd
    // number of lights on a side, which is the same as `m` being even.
    let middle = board.across / 4;
    let light = (0..board.coords.len())
        .find(|&id| board.coords[id] == (middle, middle))
        .expect("the grid has no middle light");

    Answer::Number(light as u64)
}

/// The three coordinates part 2 pins down: light 1 at 47,30, light 2 at 29,59 and
/// light 3 at 56,35.
const ANCHORS: [(i64, i64); 3] = [(47, 30), (29, 59), (56, 35)];

/// Which light part 2 asks for. It is the one ID past the dense block of 1 to
/// 1680, which is how this input makes you read the whole grid to answer.
const WANTED: usize = 2026;

/// The coordinates of light 2026 once the grid is the right way up.
pub fn part2(input: &[u8]) -> Answer {
    let (first, second) = orient(&board(input), WANTED, ANCHORS);
    Answer::Coords(first, second)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The worked example: a three-by-three grid whose middle light is 6.
    ///
    /// ```text
    /// 4--9--2
    /// |  |  |
    /// 1--6--5
    /// |  |  |
    /// 3--8--7
    /// ```
    const EXAMPLE: &[u8] = b"7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    /// Part 2's worked example: the same grid, with light 1 at 11,20, light 2 at
    /// 10,22 and light 3 at 12,20 — which puts light 7 at 12,22.
    const EXAMPLE_ANCHORS: [(i64, i64); 3] = [(11, 20), (10, 22), (12, 20)];

    #[test]
    fn the_worked_example_puts_6_in_the_middle() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn the_worked_example_orients_light_7_to_12_22() {
        let board = board(EXAMPLE);
        assert_eq!(orient(&board, 7, EXAMPLE_ANCHORS), (12, 22));
    }

    #[test]
    fn the_frame_puts_a_corner_at_the_origin() {
        // The frame is whichever corner the input lists first, so this pins the
        // arithmetic rather than one particular choice: 2 is that corner, 3 is
        // the far one, and 6 is still the middle.
        let board = board(EXAMPLE);

        assert_eq!(board.across, 4);
        assert_eq!(board.coords[2], (0, 0));
        assert_eq!(board.coords[3], (2, 2));
        assert_eq!(board.coords[6], (1, 1));

        // Every light gets a distinct cell inside the three-by-three square.
        // Index 0 is not a light: the smallest ID in the input is 1.
        let mut cells: Vec<(i64, i64)> = board.coords[1..].to_vec();
        cells.sort_unstable();
        assert_eq!(
            cells,
            (0..3)
                .flat_map(|row| (0..3).map(move |column| (row, column)))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn one_of_the_eight_orientations_puts_the_three_anchors_there() {
        // Not just "an orientation was found": exactly one is possible, which is
        // what makes the answer well defined at all.
        let board = board(EXAMPLE);
        let mut fits = 0;

        for &(swap, first_sign, second_sign) in &SYMMETRIES {
            let place = |light: usize| turn(swap, first_sign, second_sign, board.coords[light]);

            let first = place(1);
            let shift = (
                EXAMPLE_ANCHORS[0].0 - first.0,
                EXAMPLE_ANCHORS[0].1 - first.1,
            );
            let at = |light: usize| {
                let (row, column) = place(light);
                (row + shift.0, column + shift.1)
            };

            if at(2) == EXAMPLE_ANCHORS[1] && at(3) == EXAMPLE_ANCHORS[2] {
                fits += 1;
            }
        }

        assert_eq!(fits, 1);
    }

    #[test]
    fn every_wire_is_read_once_in_each_direction() {
        let wires = parse(EXAMPLE);

        // Twelve wires in a three-by-three grid, each stored as written: one pair
        // of ends per wire. `layout` is what makes them two-way.
        assert_eq!(wires.len(), 12 * 2);

        assert!(wires.chunks_exact(2).any(|pair| pair == [6, 9]));
    }

    #[test]
    fn a_wire_goes_into_both_neighbour_lists() {
        let wires = layout(&parse(EXAMPLE));

        assert!(neighbours(&wires, 6).contains(&9));
        assert!(neighbours(&wires, 9).contains(&6));

        // Every end is listed once and no wire is stored twice as itself.
        assert_eq!(wires.edges.len(), 12 * 2);
    }

    #[test]
    fn a_corner_touches_two_a_middle_touches_four() {
        let pairs = parse(EXAMPLE);
        let wires = layout(&pairs);

        // The example draws 4, 2, 3 and 7 in the corners.
        for corner in [4, 2, 3, 7] {
            assert_eq!(degree(&wires, corner), 2, "light {corner}");
        }
        assert_eq!(degree(&wires, 6), 4);
        // An edge light, like 5, touches three.
        assert_eq!(degree(&wires, 5), 3);
    }

    #[test]
    fn distances_are_the_grid_steps_between_two_lights() {
        let wires = layout(&parse(EXAMPLE));
        let mut dist = vec![u32::MAX; wires.starts.len() - 1];

        // From the top-left corner as drawn: the far corner is four steps away,
        // and the middle is two steps whichever way you go.
        let far = distances(&wires, 4, &mut dist);
        assert_eq!(far, 7);
        assert_eq!(dist[7], 4);
        assert_eq!(dist[6], 2);
        assert_eq!(dist[2], 2);
    }

    #[test]
    fn the_neighbour_lists_agree_with_the_drawing() {
        let wires = layout(&parse(EXAMPLE));
        let mut middle = neighbours(&wires, 6).to_vec();
        middle.sort_unstable();

        // 6 sits in the middle: up, down, left, right.
        assert_eq!(middle, vec![1, 5, 8, 9]);
    }
}
