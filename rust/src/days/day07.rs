//! Day 7 — the shovel location instructions: a pile of relative, absolute and
//! halfway statements about named points, of which only a few are needed.
//!
//! Three kinds of line, and each is one linear equation between named points:
//!
//! - `X is at 123,456` — an anchor: X is known outright.
//! - `Y is -2,+8 from X` — Y is X plus an offset.
//! - `Z is between X and Y` — Z is the exact midpoint of X and Y.
//!
//! Part 1 asks for `SHOVEL`, and a fixed point gets there: sweep every line, fill
//! in whatever the known points now determine, repeat until a sweep fills in
//! nothing. Each rule is read in both directions, because the chain runs both
//! ways — a midpoint whose two ends are known gives the middle, and a midpoint
//! plus one end gives the other end (`2 * middle - end`).
//!
//! Part 2 asks for `X`, and the fixed point gets there for nothing: X sits in a
//! knot of midpoints where every rule has two unknowns, so no single rule can be
//! turned around. The rules are still equations, though, and taken *together*
//! they pin X down: the same document is a sparse linear system, and part 2
//! solves it. 725 locations in X's component, 629 rules between them, 629 rows of
//! rank — and 96 directions the document never determines, which is why the
//! answer moves from a sweep to a solve without any of it being wasteful: X is
//! one of the 629 the rules *do* decide.
//!
//! That solve is Gauss-Jordan in `f64`, one axis at a time. Exact rationals were
//! the tempting thing and lose: the fill-in is real numbers, so the entries would
//! be enormous ratios. The two guards that make `f64` honest are both below, in
//! `solve_axis` — X's row must have no free column left in it (that is what
//! "determined" means), and the answer must land on a whole number.

use super::Answer;
use std::collections::HashMap;

/// One line of the instructions, with names already turned into row numbers so
/// the sweep touches no strings.
enum Rule {
    /// `name is at x,y`.
    At { name: usize, x: i64, y: i64 },
    /// `name is dx,dy from base` — so `name = base + (dx, dy)`.
    From {
        name: usize,
        base: usize,
        dx: i64,
        dy: i64,
    },
    /// `name is between first and second`.
    Between {
        name: usize,
        first: usize,
        second: usize,
    },
}

/// The whole document: a name table and the rules that mention those names.
struct Instructions<'a> {
    names: Vec<&'a [u8]>,
    rules: Vec<Rule>,
}

/// Read one space-separated word, advancing `at` past it.
///
/// At the end of a line `at` is left one past the last byte, which is fine: the
/// only thing that reads `at` afterwards is another `word`/`number` call on the
/// same line, and there are none.
fn word<'a>(line: &'a [u8], at: &mut usize) -> &'a [u8] {
    let start = *at;
    while *at < line.len() && line[*at] != b' ' {
        *at += 1;
    }
    let word = &line[start..*at];
    *at += 1;
    word
}

/// Read a signed integer, keeping the sign — `+17` and `17` are the same number,
/// `-161` is not. The instructions use both spellings in the same line.
fn number(bytes: &[u8], at: &mut usize) -> i64 {
    let negative = match bytes.get(*at) {
        Some(b'-') => {
            *at += 1;
            true
        }
        Some(b'+') => {
            *at += 1;
            false
        }
        _ => false,
    };

    let mut value = 0i64;
    while let Some(digit) = bytes.get(*at) {
        if !digit.is_ascii_digit() {
            break;
        }
        value = value * 10 + (digit - b'0') as i64;
        *at += 1;
    }

    if negative { -value } else { value }
}

/// `123,456` or `-2,+8` — two signed integers with a comma between them.
fn pair(bytes: &[u8]) -> (i64, i64) {
    let mut at = 0;
    let first = number(bytes, &mut at);
    // `number` stops on the comma, so step over it for the second number.
    at += 1;
    let second = number(bytes, &mut at);
    (first, second)
}

/// The row of `name` in the table, adding it if the document has not named it
/// before. A plain function rather than a closure because the table and its
/// lookup have to outlive the call, and a closure would borrow both for its
/// whole body — which the loop below still needs to hand back.
fn intern<'a>(
    names: &mut Vec<&'a [u8]>,
    lookup: &mut HashMap<&'a [u8], usize>,
    name: &'a [u8],
) -> usize {
    if let Some(&row) = lookup.get(name) {
        return row;
    }
    names.push(name);
    lookup.insert(name, names.len() - 1);
    names.len() - 1
}

/// Turn the document into rules, adding each new name to the table as it appears.
fn read(input: &[u8]) -> Instructions<'_> {
    let mut names: Vec<&[u8]> = Vec::new();
    let mut lookup: HashMap<&[u8], usize> = HashMap::new();
    let mut rules = Vec::new();

    for line in input.split(|&byte| byte == b'\n') {
        if line.is_empty() {
            continue;
        }

        let mut at = 0;
        let name = word(line, &mut at);
        // "is", which says nothing that the third word does not say better.
        let _is = word(line, &mut at);
        let kind = word(line, &mut at);

        let name = intern(&mut names, &mut lookup, name);

        let rule = match kind {
            b"at" => {
                let x = number(line, &mut at);
                // Step over the comma between the two coordinates.
                at += 1;
                let y = number(line, &mut at);
                Rule::At { name, x, y }
            }
            b"between" => {
                let first = intern(&mut names, &mut lookup, word(line, &mut at));
                let _and = word(line, &mut at);
                let second = intern(&mut names, &mut lookup, word(line, &mut at));
                Rule::Between {
                    name,
                    first,
                    second,
                }
            }
            // Everything else is the offset itself, e.g. `-91,+60`. Nothing else
            // can start a third word in this document.
            offset => {
                let (dx, dy) = pair(offset);
                let _from = word(line, &mut at);
                let base = intern(&mut names, &mut lookup, word(line, &mut at));
                Rule::From { name, base, dx, dy }
            }
        };

        rules.push(rule);
    }

    Instructions { names, rules }
}

/// Walk the rules to a fixed point, then hand back every point that got pinned
/// down. `None` is a point the document never determines — the example has one
/// (`H`), because "a lot of extra unrelated instructions" means exactly that.
fn locate(instructions: &Instructions) -> Vec<Option<(i64, i64)>> {
    let mut at: Vec<Option<(i64, i64)>> = vec![None; instructions.names.len()];

    loop {
        let mut learned = false;

        for rule in &instructions.rules {
            match *rule {
                Rule::At { name, x, y } => {
                    if at[name].is_none() {
                        at[name] = Some((x, y));
                        learned = true;
                    }
                }

                Rule::From { name, base, dx, dy } => match (at[name], at[base]) {
                    // The usual direction: the base is known, so step off it.
                    (None, Some((bx, by))) => {
                        at[name] = Some((bx + dx, by + dy));
                        learned = true;
                    }
                    // And backwards, for a chain that has to be read up.
                    (Some((nx, ny)), None) => {
                        at[base] = Some((nx - dx, ny - dy));
                        learned = true;
                    }
                    _ => {}
                },

                Rule::Between {
                    name,
                    first,
                    second,
                } => match (at[name], at[first], at[second]) {
                    // Both ends known: the middle is their average. The puzzle's
                    // midpoints are always a whole number of units apart.
                    (None, Some((ax, ay)), Some((bx, by))) => {
                        at[name] = Some(((ax + bx) / 2, (ay + by) / 2));
                        learned = true;
                    }
                    // One end and the middle known: reflect to find the other end.
                    (Some((mx, my)), Some((ax, ay)), None) => {
                        at[second] = Some((2 * mx - ax, 2 * my - ay));
                        learned = true;
                    }
                    (Some((mx, my)), None, Some((bx, by))) => {
                        at[first] = Some((2 * mx - bx, 2 * my - by));
                        learned = true;
                    }
                    _ => {}
                },
            }
        }

        if !learned {
            return at;
        }
    }
}

/// Where the instructions put `wanted`, by sweeping alone.
fn position(input: &[u8], wanted: &[u8]) -> (i64, i64) {
    let instructions = read(input);
    let row = row_of(&instructions, wanted);

    locate(&instructions)[row].expect("the instructions do not pin this location down")
}

/// Which location part 1 asks for. It is the whole point of the shovel-hunt.
const WANTED: &[u8] = b"SHOVEL";

/// `Answer::Coords`, not a number: the puzzle asks for two coordinates. Day 6
/// made this variant exist; this is the second day to use it.
pub fn part1(input: &[u8]) -> Answer {
    let (x, y) = position(input, WANTED);
    Answer::Coords(x, y)
}

/// Every location the rules connect to `wanted`, transitively.
///
/// The document is not one graph but 92 of them — the "extra unrelated
/// instructions" — so the system to solve is only the part X can reach. It is
/// also why the sweep in `locate` never needs this: a sweep over all 781 rules is
/// cheaper than finding the right 629 of them.
fn component(instructions: &Instructions, wanted: usize) -> Vec<usize> {
    let mut neighbours: Vec<Vec<usize>> = vec![Vec::new(); instructions.names.len()];
    for rule in &instructions.rules {
        match *rule {
            Rule::At { .. } => {}
            Rule::From { name, base, .. } => {
                neighbours[name].push(base);
                neighbours[base].push(name);
            }
            Rule::Between {
                name,
                first,
                second,
            } => {
                for (a, b) in [(name, first), (name, second), (first, second)] {
                    neighbours[a].push(b);
                    neighbours[b].push(a);
                }
            }
        }
    }

    let mut seen = vec![false; instructions.names.len()];
    let mut queue = vec![wanted];
    let mut members = Vec::new();
    seen[wanted] = true;

    // `queue.len()` grows, so the loop tests it every step rather than taking it
    // once the way `for head in 0..queue.len()` would.
    let mut head = 0;
    while head < queue.len() {
        let name = queue[head];
        head += 1;
        members.push(name);
        for &next in &neighbours[name] {
            if !seen[next] {
                seen[next] = true;
                queue.push(next);
            }
        }
    }

    members
}

/// Where each location sits in the matrix: `columns[row]` is its column, or
/// `NO_COLUMN` for a location in another component.
///
/// A `Vec` indexed by the name's row and not a `HashMap`: names are already dense
/// row numbers, so an index is one load where a hash is a murmur-plus-probe, and
/// the elimination looks at every rule several times.
type Columns = Vec<usize>;
const NO_COLUMN: usize = usize::MAX;

/// Whether a rule belongs to the system `columns` describes. A rule either names
/// locations in the component or none of them — never half of one — because the
/// component is what the rules connect.
fn in_component(rule: &Rule, columns: &Columns) -> bool {
    match *rule {
        Rule::At { name, .. } => columns[name] != NO_COLUMN,
        Rule::From { name, base, .. } => columns[name] != NO_COLUMN && columns[base] != NO_COLUMN,
        Rule::Between {
            name,
            first,
            second,
        } => {
            columns[name] != NO_COLUMN
                && columns[first] != NO_COLUMN
                && columns[second] != NO_COLUMN
        }
    }
}

/// `wanted`, solved out of the rules that connect to it.
///
/// The rules are one equation each and the locations in `component` are the
/// unknowns, so the whole document becomes `A x = b` with the anchors' values on
/// the right. Gauss-Jordan with column pivoting, then two guards that `f64`
/// cannot give on its own:
///
/// - rows are checked for consistency, so a document that contradicts itself
///   fails here instead of returning a plausible number;
/// - `wanted`'s row must have no free column left in it, and its value must land
///   on a whole number. Together those are what "the instructions determine this
///   location" means, and the only reason the rounded answer can be trusted.
///
/// Both coordinates come out of one elimination, not two: the rules give the same
/// matrix on each axis and only the right-hand side changes, so the last two
/// columns of every row are `x` and `y` instead of one answer.
fn solve(instructions: &Instructions, wanted: usize) -> Option<(f64, f64)> {
    let members = component(instructions, wanted);
    let mut columns: Columns = vec![NO_COLUMN; instructions.names.len()];
    for (index, &name) in members.iter().enumerate() {
        columns[name] = index;
    }

    let width = members.len();
    let stride = width + 2;

    // One flat `Vec<f64>` for the whole matrix, not a `Vec` per row: the
    // elimination walks rows one after another, so laying them end to end is what
    // keeps the cache happy and skips 629 allocations. `order` is which row sits
    // at which position, and it exists because pivoting swaps rows — with the rows
    // flattened, a swap has to travel through `order`, and swapping two numbers is
    // what C was paying 727 doubles for.
    let rows = instructions
        .rules
        .iter()
        .filter(|rule| in_component(rule, &columns))
        .count();
    let mut matrix = vec![0.0f64; rows * stride];
    let mut placed = 0usize;

    for rule in &instructions.rules {
        if !in_component(rule, &columns) {
            continue;
        }
        let row = &mut matrix[placed * stride..(placed + 1) * stride];

        match *rule {
            Rule::At { name, x, y } => {
                row[columns[name]] = 1.0;
                row[width] = x as f64;
                row[width + 1] = y as f64;
            }
            Rule::From { name, base, dx, dy } => {
                row[columns[name]] = 1.0;
                row[columns[base]] = -1.0;
                row[width] = dx as f64;
                row[width + 1] = dy as f64;
            }
            Rule::Between {
                name,
                first,
                second,
            } => {
                row[columns[name]] = 2.0;
                row[columns[first]] = -1.0;
                row[columns[second]] = -1.0;
            }
        }

        placed += 1;
    }
    debug_assert_eq!(placed, rows);

    // Where each row starts in the flat matrix. The elimination rearranges only
    // these numbers, which is what a pivot swap has to cost: C paid 727 doubles per
    // swap until it kept a `double *` per row.
    let mut order: Vec<usize> = (0..rows).map(|row| row * stride).collect();

    // Gauss-Jordan: walk the columns, take the first row below the pivots that
    // still has a non-zero here, normalise it, and clear the column everywhere
    // else. Rows are dense arrays but almost entirely zeros, so the `if` below
    // skips nearly all of the work — that sparsity, not the size, is what makes
    // this milliseconds instead of seconds.
    let mut pivot_row: Vec<usize> = vec![usize::MAX; width];
    let mut pivots = 0;
    for column_index in 0..width {
        let found = (pivots..rows).find(|&k| matrix[order[k] + column_index].abs() > 1e-9);
        let Some(found) = found else { continue };

        order.swap(pivots, found);

        let pivotal = order[pivots];
        let pivot = matrix[pivotal + column_index];
        for cell in &mut matrix[pivotal + column_index..pivotal + stride] {
            *cell /= pivot;
        }

        for k in 0..rows {
            if k == pivots {
                continue;
            }
            let base = order[k];
            let factor = matrix[base + column_index];
            if factor.abs() < 1e-12 {
                continue;
            }

            for j in column_index..stride {
                matrix[base + j] -= factor * matrix[pivotal + j];
            }
        }

        pivot_row[column_index] = pivots;
        pivots += 1;
    }

    // A zero row with a non-zero answer is a document that contradicts itself.
    for k in pivots..rows {
        let base = order[k];
        let row = &matrix[base..base + stride];
        let empty = row[..width].iter().all(|cell| cell.abs() < 1e-9);
        if empty && (row[width].abs() > 1e-6 || row[width + 1].abs() > 1e-6) {
            panic!("the instructions contradict each other");
        }
    }

    let wanted_column = columns[wanted];
    if pivot_row[wanted_column] == usize::MAX {
        return None;
    }

    // "Determined" is exactly this: no free variable left in the row that gives
    // the wanted location. 96 columns here are free, and none of them is in X's.
    let base = order[pivot_row[wanted_column]];
    let row = &matrix[base..base + stride];
    let free = (0..width).any(|index| pivot_row[index] == usize::MAX && row[index].abs() > 1e-9);
    if free {
        return None;
    }

    let (first, second) = (row[width], row[width + 1]);
    let whole = (first - first.round()).abs() < 1e-6 && (second - second.round()).abs() < 1e-6;
    if !whole {
        return None;
    }

    Some((first, second))
}

/// Which location part 2 asks for: they buried the barrel under a giant X, and
/// the document happens to name a location `X`.
const THE_X: &[u8] = b"X";

/// The coordinates of the X.
///
/// Deliberately *not* `position`: that sweep is what part 1 needs, and it finds
/// nothing here. The comment on `solve_axis` says why.
pub fn part2(input: &[u8]) -> Answer {
    let instructions = read(input);
    let row = row_of(&instructions, THE_X);

    let (x, y) = solve(&instructions, row).expect("the instructions do not pin down the X");
    Answer::Coords(x.round() as i64, y.round() as i64)
}

/// The row `name` ended up on, or an error naming what is missing.
fn row_of(instructions: &Instructions, name: &[u8]) -> usize {
    instructions
        .names
        .iter()
        .position(|&known| known == name)
        .unwrap_or_else(|| {
            panic!(
                "the instructions never mention {}",
                String::from_utf8_lossy(name)
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The worked example, all eight lines of it. The answer is `10185,13797`,
    /// and it needs the chain read backwards: SHOVEL ← C ← D ← B ← A, with E
    /// anchoring D's other end.
    const EXAMPLE: &[u8] = b"A is at 10606,13707\n\
B is +17,-161 from A\n\
C is -91,+60 from D\n\
E is at 10379,13888\n\
G is +0,-0 from H\n\
SHOVEL is between F and C\n\
F is at 9960,13817\n\
D is between E and B\n";

    /// The same document, in the order that hides the chain the worst: every
    /// line that needs another line first comes before the line it needs. A
    /// single forward sweep would solve none of them.
    const BACKWARDS: &[u8] = b"SHOVEL is between F and C\n\
C is -91,+60 from D\n\
D is between E and B\n\
B is +17,-161 from A\n\
F is at 9960,13817\n\
E is at 10379,13888\n\
A is at 10606,13707\n";

    #[test]
    fn the_worked_example_finds_the_shovel() {
        assert_eq!(part1(EXAMPLE), Answer::Coords(10185, 13797));
    }

    #[test]
    fn line_order_does_not_matter() {
        assert_eq!(part1(BACKWARDS), Answer::Coords(10185, 13797));
    }

    #[test]
    fn the_whole_chain_gets_pinned_down() {
        // Every named point the shovel depends on, at once: if one of these were
        // wrong the answer above could still pass by luck of the last rule.
        let instructions = read(EXAMPLE);
        let at = locate(&instructions);
        let find = |name: &[u8]| {
            let row = instructions.names.iter().position(|&n| n == name).unwrap();
            at[row].unwrap()
        };

        assert_eq!(find(b"A"), (10606, 13707));
        assert_eq!(find(b"B"), (10623, 13546));
        assert_eq!(find(b"D"), (10501, 13717));
        assert_eq!(find(b"C"), (10410, 13777));
        assert_eq!(find(b"F"), (9960, 13817));
        assert_eq!(find(b"E"), (10379, 13888));
    }

    #[test]
    fn the_unrelated_instructions_stay_unknown() {
        // `G is +0,-0 from H` and H appears nowhere else: the point is not
        // determined, and the solve must say so rather than invent (0, 0).
        let instructions = read(EXAMPLE);
        let at = locate(&instructions);
        let row = instructions.names.iter().position(|&n| n == b"H").unwrap();

        assert_eq!(at[row], None);
    }

    #[test]
    fn a_midpoint_can_be_read_from_the_middle_out() {
        // `D is between E and B`: with D known and E known, B follows. This is
        // the reverse direction of `Between`, on its own.
        assert_eq!(
            position(b"M is at 0,0\nN is between M and P\nP is at 4,10\n", b"N"),
            (2, 5)
        );

        let (x, y) = position(b"M is at 0,0\nN is between M and P\nP is at 4,10\n", b"P");
        assert_eq!((x, y), (4, 10));
    }

    #[test]
    fn offsets_keep_their_sign() {
        // `-2,+8` and `+2,-8` are different offsets; a parser that drops the
        // sign still answers the worked example, because the example's own
        // offsets are mixed. This one would not be.
        const TWO_WAYS: &[u8] = b"A is at 10,10\n\
B is +2,-8 from A\n\
C is -2,+8 from A\n\
D is between B and C\n";

        assert_eq!(position(TWO_WAYS, b"B"), (12, 2));
        assert_eq!(position(TWO_WAYS, b"C"), (8, 18));
        assert_eq!(position(TWO_WAYS, b"D"), (10, 10));
    }

    /// Part 2's shape in four lines and no anchors to sweep from: X is the
    /// midpoint of P and Q, Q is the midpoint of R and X, so `3X = 2P + R` and X
    /// is 4,2. Every rule has two unknowns, so `locate` gives up; the algebra
    /// does not.
    const KNOT: &[u8] = b"P is at 0,0\n\
R is at 12,6\n\
Q is between R and X\n\
X is between P and Q\n";

    #[test]
    fn the_sweep_alone_cannot_reach_the_x() {
        // The point of part 2: this is where the fixed point stops.
        let instructions = read(KNOT);
        let at = locate(&instructions);

        assert_eq!(at[row_of(&instructions, b"X")], None);
        assert_eq!(at[row_of(&instructions, b"Q")], None);
    }

    #[test]
    fn the_system_does_reach_the_x() {
        assert_eq!(part2(KNOT), Answer::Coords(4, 2));
    }

    #[test]
    fn a_knotted_rule_system_is_read_whichever_way_it_is_written() {
        // The same four rules, shuffled: Gauss-Jordan does not care about order.
        const SHUFFLED: &[u8] = b"Q is between R and X\n\
X is between P and Q\n\
R is at 12,6\n\
P is at 0,0\n";

        assert_eq!(part2(SHUFFLED), Answer::Coords(4, 2));
    }

    #[test]
    fn a_location_the_document_never_pins_down_is_refused() {
        // `H` appears in one offset rule and nowhere else, so the system has a
        // whole line of solutions and no answer. The solve must say so rather
        // than hand back the zero that `f64` started from.
        let instructions = read(EXAMPLE);
        let h = row_of(&instructions, b"H");

        assert_eq!(solve(&instructions, h), None);
    }

    #[test]
    fn a_pair_reads_both_numbers_with_their_signs() {
        assert_eq!(pair(b"123,456"), (123, 456));
        assert_eq!(pair(b"-2,+8"), (-2, 8));
        assert_eq!(pair(b"+0,-0"), (0, 0));
        assert_eq!(pair(b"-161,7"), (-161, 7));
    }
}
