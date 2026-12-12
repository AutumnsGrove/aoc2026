//! Day 12 — the unfathomable workshop: a schematic of rooms that unfolds into a
//! fractal maze 19^10 pixels on a side.
//!
//! Each room type has a one-character name and two 19×19 diagrams: the first is a
//! grid of *room names*, which is what a recursive deployment fills the room with,
//! and the second is walls and floor. Every side of every wall diagram has exactly
//! one doorway, at the middle of that side, so every doorway in the whole map sits
//! on a row or column that is ≡ 9 (mod 19) — the map has no doorways anywhere else.
//!
//! Deploying room T recursively eight times and then deploying every room
//! mundanely gives a map 19^10 = 6 131 066 257 801 pixels on a side. It cannot be
//! built and it does not need to be: the map is self-similar. A block one level up
//! is always one of the same 36 name grids laid out as 19×19 blocks one level down,
//! so a room type is fully described by the distances between its four doorways,
//! and those are computed one level at a time:
//!
//! - Level 1 is one mundane room: four breadth-first searches over its 19×19 floor
//!   give a 4×4 matrix of distances between its four doorways.
//! - Level k+1 is a shortest-path search over the 19×19 grid of level-k blocks,
//!   with one step for each doorway crossed. That is 4·19² = 1 444 nodes, so a
//!   whole level of 36 room types costs microseconds.
//!
//! Only the four *middle* doorways are kept, which is the whole trick. A block's
//! left side has 19^k doorways, but the middle one stays the middle one at every
//! scale — it is the middle doorway of the middle block of the middle row — so a
//! summary written in terms of it composes with itself. That is not a shortcut
//! for this input, it is the answer: the relaxed version, where a path may use any
//! doorway and the rows on either side of a boundary need not line up (a true
//! lower bound), gives the same number at every level, and the puzzle's own worked
//! example reproduces at both of its stated answers — 40 steps at level 2 and
//! 19 472 200 at level 10.

use super::Answer;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// A distance no path has: room for adding a level's worth of steps to it without
/// wrapping.
const FAR: u64 = u64::MAX / 4;

/// The four doorways, in an order that makes the opposite one `side ^ 1`: up and
/// down differ in the low bit, and so do left and right. Crossing a doorway into
/// the next block is a step out of one side and in through its opposite.
const UP: usize = 0;
const DOWN: usize = 1;
const LEFT: usize = 2;
const RIGHT: usize = 3;

/// Where each doorway is on a grid, as a step. Indexed by side.
const STEP: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// Distances between the four doorways of one block, in steps.
type Doors = [[u64; 4]; 4];

/// The schematic: the room types, and which one the workshop starts from.
struct Schematic {
    /// Rooms are `side` × `side` both as a name grid and as a floor plan.
    side: usize,
    /// Name byte to room index. A room name is one character, so this is a
    /// 128-entry table and not a hash map.
    index: [u8; 128],
    /// Each room's name grid, row-major, `side * side` bytes.
    layouts: Vec<Vec<u8>>,
    /// Each room's wall diagram, same layout, `.` for floor and `#` for wall.
    floors: Vec<Vec<u8>>,
    /// The room the workshop starts from: `T`.
    start: usize,
}

impl Schematic {
    /// Read every room. The file is a sequence of blocks:
    ///
    /// ```text
    /// Room "X":
    ///
    /// <the name grid, side rows>
    ///
    /// <the wall diagram, side rows>
    /// ```
    ///
    /// The size is not announced anywhere, so it is measured from the first name
    /// row and then trusted: every block in a schematic has the same side, which
    /// the `--check` example and the real input both confirm.
    fn parse(input: &[u8]) -> Schematic {
        let mut index = [u8::MAX; 128];
        let mut layouts: Vec<Vec<u8>> = Vec::new();
        let mut floors: Vec<Vec<u8>> = Vec::new();
        let mut side = 0;
        let mut at = 0;

        while let Some(head) = next_line(input, &mut at) {
            if !head.starts_with(b"Room \"") {
                continue;
            }
            let name = head[6];

            // A run of non-blank lines is exactly one diagram, so its length is
            // what tells us how many rows to take. The first block is also what
            // measures `side`, so its first row is read before the count is known.
            let mut layout = next_non_empty(input, &mut at).to_vec();
            if side == 0 {
                side = layout.len();
            }
            while layout.len() < side * side {
                layout.extend_from_slice(next_non_empty(input, &mut at));
            }

            let mut floor = Vec::new();
            while floor.len() < side * side {
                floor.extend_from_slice(next_non_empty(input, &mut at));
            }

            if index[usize::from(name)] == u8::MAX {
                index[usize::from(name)] = layouts.len() as u8;
                layouts.push(layout);
                floors.push(floor);
            }
        }

        Schematic {
            side,
            start: usize::from(index[usize::from(b'T')]),
            index,
            layouts,
            floors,
        }
    }
}

/// The next line, without its newline or a trailing `\r`, and past it afterwards.
fn next_line<'a>(input: &'a [u8], at: &mut usize) -> Option<&'a [u8]> {
    if *at >= input.len() {
        return None;
    }

    let start = *at;
    let mut end = start;
    while end < input.len() && input[end] != b'\n' {
        end += 1;
    }
    *at = (end + 1).min(input.len());

    let mut line = &input[start..end];
    if let [body @ .., b'\r'] = line {
        line = body;
    }
    Some(line)
}

/// The next line that is not empty, skipping blank lines. Panics at the end of a
/// schematic that is missing rows, which is the right way to read a truncated
/// paste rather than solve half of it.
fn next_non_empty<'a>(input: &'a [u8], at: &mut usize) -> &'a [u8] {
    loop {
        match next_line(input, at) {
            Some(line) if !line.is_empty() => return line,
            Some(_) => continue,
            None => panic!("the schematic ends in the middle of a room"),
        }
    }
}

/// Distances between the four doorways of one mundane room.
///
/// One breadth-first search per doorway over the `side` × `side` floor. A doorway
/// that cannot reach another is left at `FAR`: most rooms in this schematic
/// connect only two or three of their sides, which is what makes the maze a maze.
fn doorway_distances(floor: &[u8], side: usize) -> Doors {
    let middle = side / 2;
    let doorway = [
        (0, middle),
        (side - 1, middle),
        (middle, 0),
        (middle, side - 1),
    ];

    let mut doors = [[FAR; 4]; 4];
    let mut distance = vec![u32::MAX; side * side];
    let mut queue: Vec<u32> = Vec::with_capacity(side * side);

    for from in 0..4 {
        let (row, column) = doorway[from];
        distance.fill(u32::MAX);
        queue.clear();

        let start = (row * side + column) as u32;
        distance[start as usize] = 0;
        queue.push(start);

        // A `Vec` and a head index rather than a `VecDeque`: this is a plain
        // queue, and a `Vec` never wraps or grows a second buffer.
        let mut head = 0;
        while head < queue.len() {
            let here = queue[head] as usize;
            head += 1;
            let (here_row, here_column) = (here / side, here % side);
            let steps = distance[here] + 1;

            for (down, across) in STEP {
                let next_row = here_row as isize + down;
                let next_column = here_column as isize + across;
                if next_row < 0 || next_column < 0 {
                    continue;
                }
                let (next_row, next_column) = (next_row as usize, next_column as usize);
                if next_row >= side || next_column >= side {
                    continue;
                }

                let next = next_row * side + next_column;
                if floor[next] != b'.' || distance[next] != u32::MAX {
                    continue;
                }
                distance[next] = steps;
                queue.push(next as u32);
            }
        }

        for to in 0..4 {
            let (row, column) = doorway[to];
            let reached = distance[row * side + column];
            if reached != u32::MAX {
                doors[from][to] = u64::from(reached);
            }
        }
    }

    doors
}

/// One level up: the doorways of a block built from every room type's name grid.
///
/// For a room type, the block is its `side` × `side` name grid of blocks of the
/// level below. Walking inside one of those costs what the level below says;
/// stepping through a doorway into the next one costs one step. A shortest-path
/// search between the four middle doorways of the whole block gives the type's
/// new matrix, and the middle doorway of the whole block is the middle doorway of
/// the middle child on that side — which is why the summary closes over itself.
fn one_level_up(below: &[Doors], layouts: &[Vec<u8>], index: &[u8; 128], side: usize) -> Vec<Doors> {
    let nodes = side * side * 4;
    let middle = side / 2;

    // The block's own four doorways, as nodes of the search below.
    let doorway = [
        (middle * 4) + UP,                     // up: first row, middle column
        ((side - 1) * side + middle) * 4 + DOWN, // down: last row, middle column
        (middle * side) * 4 + LEFT,            // left: middle row, first column
        (middle * side + side - 1) * 4 + RIGHT, // right: middle row, last column
    ];

    let mut above = vec![[[FAR; 4]; 4]; below.len()];
    let mut distance = vec![FAR; nodes];
    let mut heap = BinaryHeap::new();

    for kind in 0..below.len() {
        let layout = &layouts[kind];

        for from in 0..4 {
            distance.fill(FAR);
            heap.clear();

            let source = doorway[from];
            distance[source] = 0;
            heap.push(Reverse((0u64, source as u32)));

            while let Some(Reverse((steps, node))) = heap.pop() {
                let node = node as usize;
                if steps > distance[node] {
                    continue;
                }
                let (door, cell) = (node % 4, node / 4);
                let (row, column) = (cell / side, cell % side);

                // Walking inside this child, from the doorway we are at to any
                // other of its four.
                let inside = below[usize::from(index[usize::from(layout[cell])])];
                for to in 0..4 {
                    let cost = inside[door][to];
                    if cost == FAR {
                        continue;
                    }
                    let next = cell * 4 + to;
                    let reached = steps + cost;
                    if reached < distance[next] {
                        distance[next] = reached;
                        heap.push(Reverse((reached, next as u32)));
                    }
                }

                // Stepping out of this child's doorway into the child beside it.
                let (down, across) = STEP[door];
                let next_row = row as isize + down;
                let next_column = column as isize + across;
                if next_row < 0 || next_column < 0 {
                    continue;
                }
                let (next_row, next_column) = (next_row as usize, next_column as usize);
                if next_row >= side || next_column >= side {
                    continue;
                }
                let next = (next_row * side + next_column) * 4 + (door ^ 1);
                let reached = steps + 1;
                if reached < distance[next] {
                    distance[next] = reached;
                    heap.push(Reverse((reached, next as u32)));
                }
            }

            for to in 0..4 {
                above[kind][from][to] = distance[doorway[to]];
            }
        }
    }

    above
}

/// The fewest steps from the leftmost column to the rightmost, after `expansions`
/// recursive expansions of room T.
fn across(input: &[u8], expansions: usize) -> u64 {
    let schematic = Schematic::parse(input);
    let mut level: Vec<Doors> = schematic
        .floors
        .iter()
        .map(|floor| doorway_distances(floor, schematic.side))
        .collect();

    // No expansion at all is already level 2 — T's name grid, deployed — so the
    // number of composition steps is one more than the expansions.
    for _ in 0..=expansions {
        level = one_level_up(&level, &schematic.layouts, &schematic.index, schematic.side);
    }

    level[schematic.start][LEFT][RIGHT]
}

/// The answer is the distance across the fully expanded map, eight expansions in.
pub fn part1(input: &[u8]) -> Answer {
    Answer::Number(across(input, 8))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The worked example: four 5×5 rooms — T, t, 9 and 2 — wound round each other.
    const EXAMPLE: &[u8] = b"Room \"T\":\n\n92tt9\n2929t\nTTt2T\nttt29\n99t9t\n\n##.##\n##..#\n..#..\n#...#\n##.##\n\nRoom \"t\":\n\nt9tt9\n9t2tt\nt9t9t\ntt22t\n9tt29\n\n##.##\n##..#\n..#..\n#..##\n##.##\n\nRoom \"9\":\n\n92229\nttt9t\nt2ttt\nt9t29\n9tt9t\n\n##.##\n###.#\n..#..\n#.###\n##.##\n\nRoom \"2\":\n\n92299\n222t2\n222t2\n9t222\n29229\n\n##.##\n#..##\n..#..\n##..#\n##.##\n";

    #[test]
    fn the_worked_example_needs_40_steps_before_any_expansion() {
        assert_eq!(across(EXAMPLE, 0), 40);
    }

    #[test]
    fn the_worked_example_needs_19472200_steps_after_eight_expansions() {
        assert_eq!(across(EXAMPLE, 8), 19_472_200);
    }

    #[test]
    fn part1_is_the_eight_expansion_distance() {
        assert_eq!(part1(EXAMPLE), 19_472_200);
    }

    #[test]
    fn the_example_rooms_are_five_by_five() {
        let schematic = Schematic::parse(EXAMPLE);
        assert_eq!(schematic.side, 5);
        assert_eq!(schematic.layouts.len(), 4);
        // `start` is the room *index* of T, not the byte 'T' that names it.
        assert_eq!(schematic.layouts[schematic.start][0], b'9');
    }
}
