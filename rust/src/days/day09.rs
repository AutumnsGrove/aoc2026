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
//!
//! Part 2 adds the fact that has to be true of the whole mainboard: the traces are
//! one closed circuit. That leaves no tile undecided, and it makes the local rule
//! insufficient on its own — 1705 tiles survive it. The rest is a search, pruned by
//! the one thing a circuit cannot do: close early. See the comment above `MAYBE`.
//! The second half costs about a millisecond where the first costs three hundred
//! microseconds, and both are nothing against the one-second budget for the year.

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

// ---------------------------------------------------------------------------
// Part 2: finish the board so that every trace is one closed loop.
//
// Part 1's local rule is necessary but nowhere near sufficient — on the real
// board it leaves 1705 tiles, and every one of them still has to be given a
// shape. What is missing is a *global* fact: the traces are one circuit.
//
// Two things follow, and they are all this half of the day needs:
//
// - every trace tile has exactly two connections, so the finished board is a
//   2-regular graph — a set of disjoint loops, which has to be exactly one loop;
// - so a connection that would close a loop while any tile is still undecided is
//   wrong, because the finished loop would then be a smaller loop plus a detached
//   one somewhere else.
//
// The search is a depth-first walk over the tiles the two rules cannot settle, in
// the order "fewest candidates first". On the real board that is 909 nodes, not
// the 2^1705 it looks like, because closing a loop early is what usually decides
// a branch failed.
// ---------------------------------------------------------------------------

/// Every shape still possible for a tile, as a six-bit mask.
const ALL_SHAPES: u8 = 0b0011_1111;

/// The directions a domain might still use: every candidate's connections OR-ed.
const MAYBE: [u8; 64] = {
    let mut table = [0u8; 64];
    let mut domain = 0;
    while domain < 64 {
        let mut shape = 0;
        while shape < SHAPES.len() {
            if domain & (1 << shape) != 0 {
                table[domain] |= SHAPES[shape];
            }
            shape += 1;
        }
        domain += 1;
    }
    table
};

/// The directions every candidate uses: the intersection, so "this tile must
/// connect that way whatever else is true of it". An empty domain — an
/// obstruction — says "nothing is required", which is why it is zero here and
/// not the all-ones an intersection over no shapes would give.
const MUST: [u8; 64] = {
    let mut table = [0u8; 64];
    let mut domain = 1;
    while domain < 64 {
        let mut value = 0b1111u8;
        let mut shape = 0;
        while shape < SHAPES.len() {
            if domain & (1 << shape) != 0 {
                value &= SHAPES[shape];
            }
            shape += 1;
        }
        table[domain] = value;
        domain += 1;
    }
    table
};

/// The shapes that connect every direction in the high nibble and none in the
/// low one — part 1's two constraints, tabulated for every pair at once.
const FITS: [u8; 256] = {
    let mut table = [0u8; 256];
    let mut need = 0;
    while need < 16 {
        let mut ban = 0;
        while ban < 16 {
            let mut domain = 0;
            let mut shape = 0;
            while shape < SHAPES.len() {
                let mask = SHAPES[shape];
                if mask & need == need && mask & ban == 0 {
                    domain |= 1 << shape;
                }
                shape += 1;
            }
            table[(need << 4 | ban) as usize] = domain;
            ban += 1;
        }
        need += 1;
    }
    table
};

/// The bit a neighbour uses to point back, and the step to it in the padded grid.
fn facing(bit: u8, stride: usize) -> (u8, isize) {
    match bit {
        UP => (DOWN, -(stride as isize)),
        RIGHT => (LEFT, 1),
        DOWN => (UP, stride as isize),
        _ => (RIGHT, -1),
    }
}

/// Connected groups of tiles, with undo.
///
/// This is the "is this edge closing a loop?" oracle, and it has to be reversible
/// because the search backtracks. Path compression is therefore left out — it
/// rewrites nodes it did not create — and the trees are kept shallow by weight
/// instead, which costs at most a dozen steps on a board of twenty thousand
/// tiles and never needs undoing anything it cannot record.
struct Paths {
    parent: Vec<u32>,
    weight: Vec<u32>,
    trail: Vec<(u32, u32, u32, u32)>,
}

impl Paths {
    fn new(cells: usize) -> Self {
        Paths {
            parent: (0..cells as u32).collect(),
            weight: vec![1; cells],
            trail: Vec::new(),
        }
    }

    fn find(&self, mut cell: u32) -> u32 {
        while self.parent[cell as usize] != cell {
            cell = self.parent[cell as usize];
        }
        cell
    }

    /// Join two tiles. `false` means they were already joined, so the edge that
    /// asked closes a loop.
    fn join(&mut self, a: u32, b: u32) -> bool {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb {
            return false;
        }
        if self.weight[ra as usize] < self.weight[rb as usize] {
            std::mem::swap(&mut ra, &mut rb);
        }

        self.trail
            .push((rb, self.parent[rb as usize], ra, self.weight[ra as usize]));
        self.parent[rb as usize] = ra;
        self.weight[ra as usize] += self.weight[rb as usize];
        true
    }

    fn undo(&mut self, mark: usize) {
        while self.trail.len() > mark {
            let (child, parent, root, weight) = self.trail.pop().expect("trail is not empty");
            self.parent[child as usize] = parent;
            self.weight[root as usize] = weight;
        }
    }
}

/// Where the search has got to, so a failed branch can be wound back exactly.
#[derive(Clone, Copy)]
struct Mark {
    domains: usize,
    paths: usize,
}

/// The board as a constraint problem: one six-bit domain per tile.
struct Loop {
    dom: Vec<u8>,
    stride: usize,
    paths: Paths,
    /// Tiles with more than one candidate left. Zero means every shape is known.
    undecided: usize,
    trail: Vec<(u32, u8)>,
}

impl Loop {
    /// Start from part 1's board: the tiles it settled are already certain, and
    /// the ones it could not are wide open.
    fn new(board: &Board) -> Self {
        let dom: Vec<u8> = board
            .cells
            .iter()
            .map(|&cell| match cell {
                DAMAGED => ALL_SHAPES,
                OBSTRUCTION => 0,
                shape => 1 << shape,
            })
            .collect();

        let undecided = dom.iter().filter(|&&d| d.count_ones() > 1).count();

        Loop {
            dom,
            stride: board.stride,
            paths: Paths::new(board.cells.len()),
            undecided,
            trail: Vec::new(),
        }
    }

    fn mark(&self) -> Mark {
        Mark {
            domains: self.trail.len(),
            paths: self.paths.trail.len(),
        }
    }

    fn undo(&mut self, mark: Mark) {
        while self.trail.len() > mark.domains {
            let (cell, old) = self.trail.pop().expect("trail is not empty");
            let now = self.dom[cell as usize];
            if now.count_ones() == 1 && old.count_ones() > 1 {
                self.undecided += 1;
            }
            self.dom[cell as usize] = old;
        }
        self.paths.undo(mark.paths);
    }

    /// What this tile's four neighbours leave possible: the directions it must
    /// connect along, and the ones it cannot.
    fn evidence(&self, cell: usize) -> (u8, u8) {
        let facing = [
            (cell - self.stride, UP, DOWN),
            (cell + 1, RIGHT, LEFT),
            (cell + self.stride, DOWN, UP),
            (cell - 1, LEFT, RIGHT),
        ];

        let (mut need, mut ban) = (0u8, 0u8);
        for &(neighbour, bit, back) in &facing {
            let domain = self.dom[neighbour] as usize;
            if MAYBE[domain] & back == 0 {
                ban |= bit;
            } else if MUST[domain] & back != 0 {
                need |= bit;
            }
        }

        (need, ban)
    }

    /// Cut a tile's domain down, recording what it takes to undo this.
    ///
    /// `false` means the branch is dead: either the domain emptied, or an edge
    /// that just became certain closed a loop while other tiles were still open.
    fn narrow(&mut self, cell: usize, domain: u8) -> bool {
        let old = self.dom[cell as usize];
        self.trail.push((cell as u32, old));
        self.dom[cell as usize] = domain;

        if old.count_ones() > 1 && domain.count_ones() == 1 {
            self.undecided -= 1;
        }

        // A direction this tile now *must* take, where the neighbour already must
        // take the opposite one, is an edge that is decided for good.
        let mut became = MUST[domain as usize] & !MUST[old as usize];
        while became != 0 {
            let bit = became & became.wrapping_neg();
            became ^= bit;
            if !self.link(cell, bit) {
                return false;
            }
        }

        true
    }

    /// Record the edge leaving `cell` in direction `bit`, if both ends are
    /// certain to take it. `false` means that edge closed a loop too early.
    ///
    /// Every edge is found this way — an edge only becomes certain when one of
    /// its two ends narrows, and the narrowing tile is the one being looked at.
    /// The exception is the tiles part 1 had already settled, which narrow no
    /// further; `link_all` below is their pass.
    fn link(&mut self, cell: usize, bit: u8) -> bool {
        let (back, step) = facing(bit, self.stride);
        let neighbour = (cell as isize + step) as usize;

        if self.dom[neighbour] == 0 || MUST[self.dom[neighbour] as usize] & back == 0 {
            return true;
        }

        // `join` says the two ends were already connected, so this edge would
        // close a loop. That is only allowed when nothing is left to decide.
        self.paths.join(cell as u32, neighbour as u32) || self.undecided == 0
    }

    /// Link everything that is already certain before the search moves.
    ///
    /// Only the down and right edges are walked: every edge is then seen from
    /// exactly one end, which keeps this pass from finding each one twice and
    /// mistaking its own work for a loop.
    fn link_all(&mut self) -> bool {
        for cell in 0..self.dom.len() {
            let must = MUST[self.dom[cell] as usize];
            for bit in [DOWN, RIGHT] {
                if must & bit != 0 && !self.link(cell, bit) {
                    return false;
                }
            }
        }

        true
    }

    /// Apply the local rule until nothing changes.
    fn propagate(&mut self, queue: &mut Vec<u32>) -> bool {
        while let Some(cell) = queue.pop() {
            let cell = cell as usize;
            let old = self.dom[cell];
            if old == 0 {
                continue;
            }

            let (need, ban) = self.evidence(cell);
            let domain = old & FITS[(need as usize) << 4 | ban as usize];
            if domain == 0 {
                return false;
            }
            if domain == old {
                continue;
            }
            if !self.narrow(cell, domain) {
                return false;
            }

            for neighbour in [
                cell as u32 - 1,
                cell as u32 + 1,
                (cell - self.stride) as u32,
                (cell + self.stride) as u32,
            ] {
                queue.push(neighbour);
            }
        }

        true
    }

    /// Fill in every remaining shape, depth first.
    fn solve(mut self) -> Option<Vec<u8>> {
        if !self.link_all() {
            return None;
        }

        let open: Vec<u32> = (0..self.dom.len() as u32)
            .filter(|&cell| self.dom[cell as usize].count_ones() > 1)
            .collect();

        if !self.branch(open.clone(), &open) {
            return None;
        }

        Some(
            self.dom
                .iter()
                .map(|&domain| {
                    if domain == 0 {
                        OBSTRUCTION
                    } else if domain.count_ones() == 1 {
                        domain.trailing_zeros() as u8
                    } else {
                        DAMAGED
                    }
                })
                .collect(),
        )
    }

    /// One node: settle what the rules can, then try a tile.
    ///
    /// `open` is the parent's list of undecided tiles. Propagation narrows
    /// domains but never widens them, so a tile that has left the list has been
    /// decided for good and is dropped; the rest are re-examined.
    fn branch(&mut self, mut queue: Vec<u32>, open: &[u32]) -> bool {
        let mark = self.mark();

        if self.propagate(&mut queue) {
            let mut live: Vec<u32> = Vec::with_capacity(open.len());
            let mut choice = None;
            let mut fewest = SHAPES.len() as u32 + 1;

            for &cell in open {
                let domain = self.dom[cell as usize];
                let count = domain.count_ones();
                if count > 1 {
                    live.push(cell);
                    if count < fewest {
                        fewest = count;
                        choice = Some(cell);
                    }
                }
            }

            let Some(cell) = choice else {
                // Every tile has a shape. The cycle rule has already refused every
                // loop that closed too early, so all that is left to check is that
                // the loop is one loop.
                return self.one_loop();
            };

            let mut options = self.dom[cell as usize];
            while options != 0 {
                let option = options & options.wrapping_neg();
                options ^= option;

                let tried = self.mark();
                let seed = vec![
                    cell,
                    cell - 1,
                    cell + 1,
                    (cell as isize - self.stride as isize) as u32,
                    (cell as isize + self.stride as isize) as u32,
                ];

                if self.narrow(cell as usize, option) && self.branch(seed, &live) {
                    return true;
                }
                self.undo(tried);
            }
        }

        self.undo(mark);
        false
    }

    /// Does every trace tile belong to the same group?
    fn one_loop(&self) -> bool {
        let mut only = None;
        for cell in 0..self.dom.len() {
            if self.dom[cell] == 0 {
                continue;
            }
            let root = self.paths.find(cell as u32);
            match only {
                None => only = Some(root),
                Some(first) if first != root => return false,
                _ => {}
            }
        }
        true
    }
}

/// The board, fully repaired into one closed loop.
fn closed(input: &[u8]) -> Board {
    let mut board = repaired(input);
    let solver = Loop::new(&board);
    board.cells = solver
        .solve()
        .expect("the mainboard cannot be repaired into a single loop");
    board
}

/// Microseconds to print the board once every damaged trace has a shape.
pub fn part2(input: &[u8]) -> Answer {
    Answer::Number(print_time(&closed(input)))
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

    /// The loop the puzzle closes `EXAMPLE` into, and what it costs to print.
    const EXAMPLE_LOOP: &[u8] = b"F-7#F7\nL7|FJ|\nFJLJFJ\nL7F7L7\nFJ|L7|\nL-J#LJ\n";

    /// The same for `LARGE`.
    const LARGE_LOOP: &[u8] =
        b"F7F-7F7F-7\n|||FJ||L7|\n||||FJL-J|\n|LJLJF---J\nL--7#L---7\nF--JF-7F7|\n|F7#L7||||\n|||F7|LJLJ\n|||||L---7\nLJLJL----J\n";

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

    /// Walk the finished board from any trace tile and count how many tiles the
    /// loop visits. Bumping into a tile that is not a trace, a connection that is
    /// not answered, or a tile that comes round twice all show up here.
    fn loop_length(board: &Board) -> usize {
        let stride = board.stride;
        let cells = &board.cells;
        let height = cells.len() / stride - 2;

        let mut visits: Vec<u16> = vec![0; cells.len()];

        // Find a trace tile and a direction it actually uses.
        let mut at = None;
        for row in 0..height {
            for column in 0..stride - 2 {
                let cell = (row + 1) * stride + column + 1;
                let shape = cells[cell];
                if shape as usize >= SHAPES.len() {
                    continue;
                }
                for bit in [UP, RIGHT, DOWN, LEFT] {
                    if SHAPES[shape as usize] & bit != 0 {
                        at = Some((cell, bit));
                        break;
                    }
                }
                if at.is_some() {
                    break;
                }
            }
            if at.is_some() {
                break;
            }
        }

        let (mut cell, mut bit) = at.expect("a board with no traces has no loop");
        let mut length = 0usize;

        loop {
            // Step over the edge, expecting the neighbour to answer it.
            let (back, step) = facing(bit, stride);
            let neighbour = (cell as isize + step) as usize;
            let there = cells[neighbour];
            assert!(
                (there as usize) < SHAPES.len() && SHAPES[there as usize] & back != 0,
                "the trace at {cell} connects where the neighbour does not"
            );

            length += 1;
            visits[cell] += 1;
            assert_eq!(visits[cell], 1, "the loop comes round the same tile twice");

            // Carry on out of the neighbour's other connection.
            let shape = SHAPES[there as usize];
            let onward = [UP, RIGHT, DOWN, LEFT]
                .into_iter()
                .find(|&bit| bit != back && shape & bit != 0)
                .expect("every trace tile has exactly two connections");

            cell = neighbour;
            bit = onward;
            if cell == at.unwrap().0 {
                break;
            }
        }

        length
    }

    #[test]
    fn the_worked_example_closes_into_the_puzzles_loop() {
        assert_eq!(picture(&closed(EXAMPLE)), EXAMPLE_LOOP);
    }

    #[test]
    fn the_worked_example_loop_takes_662985_microseconds() {
        assert_eq!(part2(EXAMPLE), 662985);
    }

    #[test]
    fn the_large_example_closes_into_the_puzzles_loop() {
        assert_eq!(picture(&closed(LARGE)), LARGE_LOOP);
    }

    #[test]
    fn the_large_example_loop_takes_2663193_microseconds() {
        assert_eq!(part2(LARGE), 2663193);
    }

    #[test]
    fn the_finished_board_is_one_loop_through_every_trace() {
        // The rule the second half is judged on: after the repair, no `.` is
        // left, and one walk from any tile returns to it having visited every
        // trace on the board exactly once.
        let board = closed(LARGE);
        let traces = board
            .cells
            .iter()
            .filter(|&&cell| (cell as usize) < SHAPES.len())
            .count();
        assert_eq!(loop_length(&board), traces);
        assert!(!picture(&board).contains(&b'.'));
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
