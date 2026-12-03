//! Day 3 — trees at the corners of a square.
//!
//! The map is a grid of `#` (tree) and `.` (ground). Count every set of four
//! trees that sits on the four corners of a grid-aligned square, which means the
//! two rows are `side` apart *and* the two columns are the same `side` apart.
//!
//! The whole puzzle is one observation: a square is named by its top-left corner
//! and its side, so the search is `side`, then row, then column — not "every four
//! trees", which would be a hundred million combinations for a map this size.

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

/// Every square on the map: pick the side, the top row, the left column.
pub fn part1(input: &[u8]) -> u64 {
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

    squares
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
        (b"#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n", 2),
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

    #[test]
    fn a_map_without_a_final_newline_is_the_same_map() {
        assert_eq!(part1(b"##\n##"), part1(b"##\n##\n"));
        assert_eq!(part1(b"##\n##"), 1);
    }
}
