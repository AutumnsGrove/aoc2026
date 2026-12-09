//! Day 9 — the mainboard: a grid of trace tiles, most of them burnt back to a
//! bare `.`, where every trace tile connects in exactly two directions.
//!
//! Six shapes exist and six ways to pick two of four directions exist, so a shape
//! and a pair of directions are the same thing: `|` is up+down, `-` is left+right,
//! `F` is down+right, `7` is down+left, `L` is up+right, `J` is up+left. That is
//! what makes a burnt cell deducible at all — instead of guessing a glyph, count
//! the directions the shape still has to touch.
//!
//! Each neighbour then says one of three things about the direction pointing at
//! it. A `#`, or the edge of the board, says *never*. A neighbour that already
//! connects back says *must* — the connection is mutual, so if the tile next door
//! reaches for us, our shape has to reach back. A neighbour that is still `?` says
//! nothing. A shape survives if it contains every *must* and none of the *never*;
//! when exactly one shape survives, the tile is repaired and its own answer flows
//! to its neighbours.
//!
//! Part 1 sums `base[b] * (1 + row + 1000 * column)` over every tile whose shape
//! is known — the given ones and the deduced ones — where the base time is 2, 3,
//! 5, 7, 11, 13 for `|`, `-`, `F`, `7`, `L`, `J`. Tiles still burnt when the
//! deduction runs out of steam contribute nothing, which is why the answer is a
//! lower bound on the whole board.

use super::Answer;

// Directions as bits, so a shape is a `u8` with two bits set.
const UP: u8 = 1 << 0;
const RIGHT: u8 = 1 << 1;
const DOWN: u8 = 1 << 2;
const LEFT: u8 = 1 << 3;

/// The six shapes, by index. `SHAPES[i]` is the mask of shape `i`, and the base
/// print time is `BASE_US[i]`; keeping the two in the same order is what lets a
/// cell be a single `u8` and the printer read one array.
const SHAPES: [u8; 6] = [
    UP | DOWN,
    LEFT | RIGHT,
    DOWN | RIGHT,
    DOWN | LEFT,
    UP | RIGHT,
    UP | LEFT,
];

const BASE_US: [u32; 6] = [2, 3, 5, 7, 11, 13];

/// The shape whose two directions are exactly this mask.
///
/// Every four-bit mask with two bits set is one of the six shapes — that is the
/// whole observation this day rests on. Built at compile time so that turning a
/// pair of directions back into a glyph is one array index instead of a scan of
/// `SHAPES`: a board is twenty thousand of these lookups.
const SHAPE_OF: [u8; 16] = {
    let mut table = [255u8; 16];
    let mut shape = 0;
    while shape < SHAPES.len() {
        table[SHAPES[shape] as usize] = shape as u8;
        shape += 1;
    }
    table
};

/// Cell values `0..=5` are shape indices, so anything at or above this is not a
/// trace. Two spare values are cheaper than an `Option` per cell.
const DAMAGED: u8 = 6;
const OBSTRUCTION: u8 = 7;

/// What each cell value says about connections, lined up with the values above.
///
/// `CERTAIN` is the directions a finished tile connects along; an unrepaired tile
/// has committed to nothing, so it is zero. `POSSIBLE` is the directions it might
/// still use, which for an unrepaired tile is all four — that is the whole trick,
/// because it turns "does this neighbour rule the direction out?" into one bitwise
/// AND with no branch on whether the neighbour is a trace, a `#` or a `.`. The
/// deduction visits twenty-six thousand cells and each one asks four neighbours.
const CERTAIN: [u8; 8] = {
    let mut table = [0u8; 8];
    let mut shape = 0;
    while shape < SHAPES.len() {
        table[shape] = SHAPES[shape];
        shape += 1;
    }
    table
};
const POSSIBLE: [u8; 8] = {
    let mut table = CERTAIN;
    table[DAMAGED as usize] = UP | RIGHT | DOWN | LEFT;
    table
};

/// A parsed board, with a one-cell border of obstructions all the way round.
///
/// The border is the whole reason the deduction has no bounds checks in it: the
/// edge of the board says exactly what a `#` says — nothing connects that way —
/// so a damaged cell's four neighbours are always real indices, and the `isize`
/// arithmetic that would otherwise guard the edges disappears.
struct Board {
    cells: Vec<u8>,
    /// Cells per row including the two border columns. Storing this rather than
    /// the width means neighbours are `cell ± stride` and `cell ± 1`, and the
    /// width is `stride - 2` whenever it is wanted.
    stride: usize,
}

/// One input byte as a cell value, tabulated.
///
/// A `match` per byte would be a compare chain, and this loop runs once per byte
/// of the picture. A 256-entry table is one load, and it also states the fallback
/// plainly: nothing else should appear, and treating a surprise as an obstruction
/// is the safe reading, because it can only ever block a connection, never invent
/// one.
const TILE: [u8; 256] = {
    let mut table = [OBSTRUCTION; 256];
    table[b'|' as usize] = 0;
    table[b'-' as usize] = 1;
    table[b'F' as usize] = 2;
    table[b'7' as usize] = 3;
    table[b'L' as usize] = 4;
    table[b'J' as usize] = 5;
    table[b'.' as usize] = DAMAGED;
    table[b'#' as usize] = OBSTRUCTION;
    table
};

/// Read the picture into a bordered grid, one byte per cell.
///
/// The width comes from the first line and every row is padded out to it, so a
/// paste that lost a trailing `.` or picked up a `\r` still parses into a
/// rectangle instead of shearing every row after it.
fn parse(input: &[u8]) -> Board {
    // Blank lines are dropped: the input ends with a newline, and some editors
    // add a second one, and neither is a row of the board.
    let rows = || {
        input
            .split(|&byte| byte == b'\n')
            .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
            .filter(|line| !line.is_empty())
    };

    let width = rows().next().map_or(0, <[u8]>::len);
    let stride = width + 2;
    // Sized once: a `push` per cell would be a capacity check per cell, and the
    // grid is the whole input.
    let mut cells = vec![OBSTRUCTION; stride * (rows().count() + 2)];

    for (row, line) in rows().enumerate() {
        let start = (row + 1) * stride + 1;
        let line = &line[..line.len().min(width)];

        // Zipped, not indexed: one slice iterator walks both, so there is no
        // bounds check in a loop that runs once per cell.
        for (cell, &byte) in cells[start..start + line.len()].iter_mut().zip(line) {
            *cell = TILE[byte as usize];
        }
    }

    Board { cells, stride }
}

/// The only shape that fits the evidence, if there is exactly one.
///
/// `need` is the directions a neighbour is already reaching along, so the shape
/// has to contain them; `ban` is the ones nothing can connect along. Written as
/// a candidate scan it would be six masks per cell, but it collapses twice over:
///
/// - two *required* directions are already the shape, because a shape is two
///   directions and no other shape can contain both;
/// - failing that, two *open* directions are the shape, for the same reason —
///   there is only one pair inside a two-element set, and it contains everything
///   required.
///
/// So a tile is deducible exactly when one of those two counts reaches two, and
/// then the answer is that pair of bits. `need` and `ban` never overlap, so the
/// pair is always a legal shape and `SHAPE_OF` always finds it.
fn only_shape(need: u8, ban: u8) -> Option<u8> {
    let open = !ban & 0b1111;

    let pair = if need.count_ones() == 2 {
        need
    } else if open.count_ones() == 2 {
        open
    } else {
        return None;
    };

    Some(SHAPE_OF[pair as usize])
}

/// Fill in every damaged cell that can be worked out, until nothing changes.
///
/// A worklist, not repeated sweeps of the whole board: a cell's evidence only
/// changes when one of its four neighbours is repaired, so each repaired tile
/// re-examines four cells and each cell is examined a handful of times. The
/// answer is the same in any order — repairing a tile only ever adds evidence —
/// which is why the queue can be a plain stack.
fn deduce(board: &mut Board) {
    let stride = board.stride;
    let cells = &mut board.cells;
    let mut queue: Vec<usize> = (0..cells.len())
        .filter(|&cell| cells[cell] == DAMAGED)
        .collect();

    while let Some(cell) = queue.pop() {
        if cells[cell] != DAMAGED {
            continue;
        }

        // Border cells are never damaged, so none of these four can leave the
        // grid: `cell - stride` is at worst the top border row.
        let near = [
            (cell - stride, UP, DOWN),
            (cell + 1, RIGHT, LEFT),
            (cell + stride, DOWN, UP),
            (cell - 1, LEFT, RIGHT),
        ];

        let (mut need, mut ban) = (0u8, 0u8);
        for &(neighbour, bit, back) in &near {
            // `certain` is 1 when the neighbour already reaches back at us, so
            // this tile must take that direction; `possible` is 1 unless the
            // neighbour rules the direction out for good. Negating a 0/1 byte
            // gives 0x00 or 0xFF, which is how the bit becomes a mask.
            let value = cells[neighbour] as usize;
            let certain = (CERTAIN[value] & back != 0) as u8;
            let forbidden = (POSSIBLE[value] & back == 0) as u8;

            need |= bit & certain.wrapping_neg();
            ban |= bit & forbidden.wrapping_neg();
        }

        let Some(shape) = only_shape(need, ban) else {
            continue;
        };
        cells[cell] = shape;

        for &(neighbour, ..) in &near {
            if cells[neighbour] == DAMAGED {
                queue.push(neighbour);
            }
        }
    }
}

/// The print time of every trace whose shape is known.
///
/// Walked a row at a time so `row` and `column` are the loop counters: a `index %
/// stride` per cell would be a division per cell, and this board is big enough
/// for that to show.
fn print_time(board: &Board) -> u64 {
    let stride = board.stride;
    let cells = &board.cells;
    let height = cells.len() / stride - 2;
    let mut total = 0u64;

    for row in 0..height {
        // The position factor is 1, plus one per tile above, plus a thousand per
        // tile to the left — the row is worth 1 and the column is worth 1000.
        let factor_at_left = 1 + row as u64;
        let line = &cells[(row + 1) * stride + 1..(row + 2) * stride - 1];

        for (column, &cell) in line.iter().enumerate() {
            if cell as usize >= SHAPES.len() {
                continue;
            }
            total += BASE_US[cell as usize] as u64 * (factor_at_left + 1000 * column as u64);
        }
    }

    total
}

/// The board with as much of it repaired as the evidence allows.
fn repaired(input: &[u8]) -> Board {
    let mut board = parse(input);
    deduce(&mut board);
    board
}

/// Microseconds to print every trace we know the shape of.
pub fn part1(input: &[u8]) -> Answer {
    Answer::Number(print_time(&repaired(input)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first worked example, which the puzzle also prints repaired.
    const EXAMPLE: &[u8] = b"...#..\n......\nF...F.\nL..7..\n......\n...#..\n";

    /// The puzzle's repaired version of `EXAMPLE`.
    const EXAMPLE_REPAIRED: &[u8] = b"F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ\n";

    /// The tiny board the puzzle gives a total for, with nothing to deduce.
    const TINY: &[u8] = b"F-7\n|#|\nL-J\n";

    /// The larger example, also printed repaired.
    const LARGE: &[u8] =
        b"..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........\n";

    /// What the puzzle says `LARGE` becomes.
    const LARGE_REPAIRED: &[u8] =
        b"F7F-.....7\n|||F..|L..\n..||FJL-..\n...LJF-..J\nL..7#L..-7\nF..JF-.F7|\n|F7#L..|||\n|||F...JLJ\n||||..---7\nLJLJL----J\n";

    /// The board as text, borders stripped, for comparing against the puzzle's
    /// diagrams. A wrong answer and a wrong board are different mistakes, and
    /// the total alone cannot tell them apart.
    fn picture(board: &Board) -> Vec<u8> {
        let mut out = Vec::new();
        let height = board.cells.len() / board.stride - 2;

        for row in 0..height {
            let line = &board.cells[(row + 1) * board.stride + 1..(row + 2) * board.stride - 1];
            for &cell in line {
                out.push(match cell {
                    0 => b'|',
                    1 => b'-',
                    2 => b'F',
                    3 => b'7',
                    4 => b'L',
                    5 => b'J',
                    DAMAGED => b'.',
                    _ => b'#',
                });
            }
            out.push(b'\n');
        }

        out
    }

    #[test]
    fn the_worked_example_repairs_to_the_puzzles_board() {
        assert_eq!(picture(&repaired(EXAMPLE)), EXAMPLE_REPAIRED);
    }

    #[test]
    fn the_worked_example_takes_290521_microseconds() {
        assert_eq!(part1(EXAMPLE), 290521);
    }

    #[test]
    fn the_tiny_board_takes_50104_microseconds() {
        // Nothing on this one is damaged, so it checks the position factor and
        // the six base times with no deduction involved at all.
        assert_eq!(part1(TINY), 50104);
    }

    #[test]
    fn the_large_example_repairs_to_the_puzzles_board() {
        assert_eq!(picture(&repaired(LARGE)), LARGE_REPAIRED);
    }

    #[test]
    fn the_large_example_takes_1853455_microseconds() {
        assert_eq!(part1(LARGE), 1853455);
    }

    #[test]
    fn one_must_and_two_free_directions_is_not_enough() {
        // A neighbour is reaching in from the left; the other three directions
        // are blocked except down, so `-` and `7` both still fit and the tile
        // has to stay damaged.
        assert_eq!(only_shape(LEFT, UP), None);

        // The second must pins it: `-` is the only shape holding left and right,
        // whatever down is doing.
        assert_eq!(only_shape(LEFT | RIGHT, UP), Some(TILE[b'-' as usize]));
    }

    #[test]
    fn a_neighbour_reaching_inwards_is_a_must_not_a_may() {
        // The mistake this day's first attempt made: reading "the neighbour
        // reaches at me" as *permitted* rather than *required*. Here the tile
        // between `F` and `7` has two neighbours already connected to it and a
        // burnt tile beneath, and only the required reading repairs it.
        //
        // The bottom row then follows: the two ends are held by `F` and `7` and
        // the middle is squeezed by both, which is the deduction cascading — and
        // exactly the worklist being exercised.
        assert_eq!(picture(&repaired(b"F.7\n...\n")), b"F-7\nL-J\n");
    }

    #[test]
    fn every_repaired_tile_connects_back_to_every_repaired_neighbour() {
        // The one invariant that must hold whatever the deduction decides: a
        // repaired tile's connections are all answered by repaired neighbours.
        // A `.` next door is allowed — that tile just was not deducible, and its
        // shape is exactly what makes it answer later.
        let board = repaired(LARGE);
        let stride = board.stride;

        for row in 0..board.cells.len() / stride - 2 {
            for column in 0..stride - 2 {
                let cell = (row + 1) * stride + column + 1;
                let shape = board.cells[cell];
                if shape as usize >= SHAPES.len() {
                    continue;
                }
                let mask = SHAPES[shape as usize];
                let facing = [
                    (UP, DOWN, cell - stride),
                    (RIGHT, LEFT, cell + 1),
                    (DOWN, UP, cell + stride),
                    (LEFT, RIGHT, cell - 1),
                ];

                for (bit, back, neighbour) in facing {
                    if mask & bit == 0 {
                        continue;
                    }
                    let there = board.cells[neighbour];
                    if there as usize >= SHAPES.len() {
                        continue;
                    }
                    assert!(
                        SHAPES[there as usize] & back != 0,
                        "({row}, {column}) connects where the neighbour does not"
                    );
                }
            }
        }
    }
}
