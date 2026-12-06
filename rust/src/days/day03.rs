//! Day 3 — trees at the corners of a square.
//!
//! The map is a grid of `#` (tree) and `.` (ground). Count every set of four
//! trees that sits on the four corners of a grid-aligned square, which means the
//! two rows are `side` apart *and* the two columns are the same `side` apart.
//!
//! The whole puzzle is one observation: a square is named by its top-left corner
//! and its side, so the search is `side`, then row, then column — not "every four
//! trees", which would be a hundred million combinations for a map this size.
use super::Answer;

/// A tree, as the input spells it. Ground is simply "not this byte".
const TREE: u8 = b'#';

/// The grid's shape: how many columns, how many rows, and how many bytes from the
/// start of one row to the start of the next (the newline included, so the byte
/// after a row is the first byte of the next one).
///
/// Called once per solve, so it walks the input once to find a newline and counts
/// newlines. That is cheaper than a `Vec<&[u8]>` of rows and keeps the solve
/// working on one flat slice.
fn dimensions(input: &[u8]) -> (usize, usize, usize) {
    let stride = match input.iter().position(|&byte| byte == b'\n') {
        Some(at) => at + 1,
        None => input.len(),
    };

    // The newline, and a CR if the file came from Windows, are not columns.
    let mut width = stride;
    while width > 0 && (input[width - 1] == b'\n' || input[width - 1] == b'\r') {
        width -= 1;
    }

    let newlines = input.iter().filter(|&&byte| byte == b'\n').count();
    let height = if input.is_empty() || input.ends_with(b"\n") {
        newlines
    } else {
        newlines + 1
    };

    (width, height, stride)
}

/// Every grid-aligned square on the map: pick the side, the top row, the left
/// column.
pub fn part1(input: &[u8]) -> Answer {
    let (width, height, stride) = dimensions(input);

    let mut squares = 0u64;

    // A square of side `s` needs s + 1 rows and s + 1 columns, so `side` stops
    // one short of the smaller dimension.
    for side in 1..width.min(height) {
        for row in 0..height - side {
            let top = row * stride;
            let bottom = (row + side) * stride;

            for col in 0..width - side {
                if input[top + col] == TREE
                    && input[top + col + side] == TREE
                    && input[bottom + col] == TREE
                    && input[bottom + col + side] == TREE
                {
                    squares += 1;
                }
            }
        }
    }

    Answer::Number(squares)
}

/// Every square at any rotation, which is part 1 plus the tilted ones.
///
/// A square is named by one of its four *sides*, and a side is two trees. Turn
/// that side a quarter turn — `(dx, dy)` becomes `(-dy, dx)` — and it lands on
/// the other two corners. A side can carry a square on either hand, so both
/// quarter turns are tried; one of them is usually outside the map, and both can
/// be inside.
///
/// Every square has four sides, so this counts each one four times. Dividing by
/// four at the end is cheaper than deduplicating: no set, no sort, no corner
/// ordering to get right.
pub fn part2(input: &[u8]) -> Answer {
    let (width, height, stride) = dimensions(input);

    // `isize` because a rotated corner can land off the left or top edge, which
    // `usize` would turn into a huge number instead of a rejection.
    let right = width as isize;
    let bottom_edge = height as isize;

    let mut trees: Vec<(isize, isize)> = Vec::new();
    for row in 0..height {
        for col in 0..width {
            if input[row * stride + col] == TREE {
                trees.push((col as isize, row as isize));
            }
        }
    }

    // A closure over the raw input, so there is no second grid to build: one
    // bounds test and one byte compare per corner.
    let is_tree = |x: isize, y: isize| -> bool {
        x >= 0
            && y >= 0
            && x < right
            && y < bottom_edge
            && input[y as usize * stride + x as usize] == TREE
    };

    let mut corners = 0u64;

    for (i, &(x1, y1)) in trees.iter().enumerate() {
        for &(x2, y2) in &trees[i + 1..] {
            let dx = x2 - x1;
            let dy = y2 - y1;

            if is_tree(x1 - dy, y1 + dx) && is_tree(x2 - dy, y2 + dx) {
                corners += 1;
            }
            if is_tree(x1 + dy, y1 - dx) && is_tree(x2 + dy, y2 - dx) {
                corners += 1;
            }
        }
    }

    Answer::Number(corners / 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every worked example from the puzzle text, with the number of squares it
    /// is said to contain. The four language yardsticks check the same list.
    const EXAMPLES: &[(&[u8], u64)] = &[
        // One square each.
        (b"#...#\n.....\n.....\n.....\n#...#\n", 1),
        (b".#..#\n.....\n.....\n.#..#\n.....\n", 1),
        (b".....\n.....\n.##..\n.##..\n.....\n", 1),
        (b"#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 1),
        // Two squares each.
        (b"#..#\n.##.\n.##.\n#..#\n", 2),
        (b"#...#\n.....\n..#.#\n.....\n#.#.#\n", 2),
        (
            b"#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n",
            2,
        ),
        (b".##..\n.##.#\n.....\n#.##.\n..##.\n", 2),
        // Four small and one large.
        (b"#.#.#\n.....\n#.#.#\n.....\n#.#.#\n", 5),
        // Every size of square in a solid block: 16 + 9 + 4 + 1.
        (b"#####\n#####\n#####\n#####\n#####\n", 30),
    ];

    #[test]
    fn the_worked_examples() {
        for &(map, want) in EXAMPLES {
            assert_eq!(part1(map), want, "map:\n{}", String::from_utf8_lossy(map));
        }
    }

    #[test]
    fn a_square_is_not_a_rectangle() {
        // Four corners of a 2x1 rectangle: no square, because a square needs the
        // row gap and the column gap to be the same number.
        assert_eq!(part1(b"#..#\n....\n#..#\n"), 0);
    }

    #[test]
    fn the_corners_have_to_be_trees() {
        // The diamond's four edges are trees, the corners are not.
        assert_eq!(part1(b".#.\n#.#\n.#.\n"), 0);
    }

    #[test]
    fn rows_do_not_wrap_around() {
        // A square whose right column would be the next row's first column if the
        // grid were read as one long line. It is not: 0, not 1.
        assert_eq!(part1(b"#....\n#....\n"), 0);
    }

    #[test]
    fn an_empty_or_blank_map_has_no_squares() {
        assert_eq!(part1(b""), 0);
        assert_eq!(part1(b"...\n...\n"), 0);
    }

    /// Part 2's worked examples: the four tilted squares, the two maps with six,
    /// the five-square map and the solid seven-by-seven with 196.
    const ROTATED: &[(&[u8], u64)] = &[
        (b"#...#\n.....\n.....\n.....\n#...#\n", 1),
        (b".#...\n....#\n.....\n#....\n...#.\n", 1),
        (b"..#..\n.....\n#...#\n.....\n..#..\n", 1),
        (
            b"....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n",
            1,
        ),
        (
            b"#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n",
            6,
        ),
        (
            b"..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n",
            6,
        ),
        (b"#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 5),
        (
            b"#######\n#######\n#######\n#######\n#######\n#######\n#######\n",
            196,
        ),
    ];

    #[test]
    fn the_rotated_worked_examples() {
        for &(map, want) in ROTATED {
            assert_eq!(part2(map), want, "map:\n{}", String::from_utf8_lossy(map));
        }
    }

    #[test]
    fn every_grid_aligned_square_is_still_a_square() {
        for &(map, _) in EXAMPLES {
            assert!(part2(map) >= part1(map));
        }
        assert_eq!(part2(b"#####\n#####\n#####\n#####\n#####\n"), 50);
    }

    #[test]
    fn a_rotated_square_needs_four_real_corners() {
        // The diamond's outline is four trees, so it is one square.
        assert_eq!(part2(b".#.\n#.#\n.#.\n"), 1);
        // Move one corner a cell: no square at all, at any rotation.
        assert_eq!(part2(b".#.\n#..\n.#.\n"), 0);
    }

    #[test]
    fn a_map_without_a_final_newline_is_the_same_map() {
        assert_eq!(part1(b"##\n##"), part1(b"##\n##\n"));
        assert_eq!(part1(b"##\n##"), 1);
    }
}
