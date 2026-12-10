//! Day 10 — isolated groups of robots on an icy grid.
//!
//! Each region is a map of paths (`.`), crystals (`#`), robots (`@`) and shelters
//! (`S`), separated from the next region by a blank line. Robots walk one step at
//! a time along paths and shelters — never over a crystal — and no two may share a
//! tile, so every robot needs a different shelter. An instruction moves one robot
//! one step, so the cost of a robot-to-shelter pairing is the plain grid distance:
//! move them one at a time and the "no two on a tile" rule never costs a detour.
//!
//! That turns each region into the assignment problem: shortest distances from
//! every robot to every shelter, then the cheapest pairing of all of them. The
//! largest region here has twelve robots, so the exact answer is a subset DP over
//! the shelters — 2^12 states — rather than anything cleverer. The answer is the
//! product of the regions' costs.

use super::Answer;

/// A wall byte. Everything else — path, robot, shelter — can be walked on.
const CRYSTAL: u8 = b'#';

/// Stands in for "no route", chosen to be far above any real distance but small
/// enough that adding several of them cannot overflow a `u64`.
const UNREACHABLE: u64 = u64::MAX / 4;

/// One map, with the robots' and shelters' cell indices kept in reading order.
///
/// A cell index is `row * width + column`; the puzzle only ever asks about the
/// 4-neighbourhood, so keeping the grid flat and the width beside it is enough.
struct Region {
    width: usize,
    height: usize,
    /// One entry per cell: can a robot stand here? `#` cannot.
    walkable: Vec<bool>,
    robots: Vec<u32>,
    shelters: Vec<u32>,
}

impl Region {
    fn new(width: usize) -> Self {
        Region {
            width,
            height: 0,
            walkable: Vec::new(),
            robots: Vec::new(),
            shelters: Vec::new(),
        }
    }

    /// Add one line to the map, padded to the first line's width.
    ///
    /// Padding is the same bargain day 9 made: a trailing `.` lost in a paste
    /// should not shear every row after it, and a `#` is the honest fill for a
    /// cell that is not there.
    fn push_row(&mut self, line: &[u8]) {
        let row = self.height;
        self.height += 1;

        for column in 0..self.width {
            let cell = line.get(column).copied().unwrap_or(CRYSTAL);
            let index = row * self.width + column;

            self.walkable.push(cell != CRYSTAL);
            match cell {
                b'@' => self.robots.push(index as u32),
                b'S' => self.shelters.push(index as u32),
                _ => {}
            }
        }
    }
}

/// Split the input into regions on blank lines.
///
/// The robot and shelter positions are recorded here, in the order they appear,
/// because that order is the only identity a robot needs: two robots on the same
/// kind of tile are interchangeable, and the assignment below only cares which
/// robot is which far enough to pair it with a shelter.
fn parse(input: &[u8]) -> Vec<Region> {
    let mut regions = Vec::new();
    let mut current: Option<Region> = None;

    for raw in input.split(|&byte| byte == b'\n') {
        let line = raw.strip_suffix(b"\r").unwrap_or(raw);

        if line.is_empty() {
            if let Some(region) = current.take() {
                regions.push(region);
            }
            continue;
        }

        let region = current.get_or_insert_with(|| Region::new(line.len()));
        region.push_row(line);
    }

    if let Some(region) = current.take() {
        regions.push(region);
    }
    regions
}

/// Shortest walking distance from every robot to every shelter, in a flat
/// `robots × shelters` row-major matrix. `UNREACHABLE` where the crystals cut the
/// two apart entirely.
///
/// One breadth-first search per robot, over the shared `dist` buffer: the grid is
/// unweighted, so BFS is the shortest path, and re-clearing one array per robot
/// is cheaper than allocating a fresh one. The queue is a ring of cell indices,
/// which is exactly what BFS needs when every edge costs one step.
fn costs(region: &Region) -> Vec<u64> {
    let robots = region.robots.len();
    let shelters = region.shelters.len();
    let cells = region.width * region.height;

    let mut cost = vec![UNREACHABLE; robots * shelters];
    let mut dist = vec![u32::MAX; cells];
    let mut queue = vec![0u32; cells];

    for robot in 0..robots {
        dist.fill(u32::MAX);

        let start = region.robots[robot] as usize;
        dist[start] = 0;
        queue[0] = start as u32;
        let (mut head, mut tail) = (0usize, 1usize);

        while head < tail {
            let cell = queue[head] as usize;
            head += 1;
            let steps = dist[cell];

            let column = cell % region.width;
            let row = cell / region.width;

            // Four explicit neighbours: the modulo above already gives the
            // column, so the edge tests are two compares and no subtraction that
            // could wrap past zero.
            let neighbours = [
                (column > 0).then(|| cell - 1),
                (column + 1 < region.width).then(|| cell + 1),
                (row > 0).then(|| cell - region.width),
                (row + 1 < region.height).then(|| cell + region.width),
            ];

            for next in neighbours.into_iter().flatten() {
                if !region.walkable[next] || dist[next] != u32::MAX {
                    continue;
                }
                dist[next] = steps + 1;
                queue[tail] = next as u32;
                tail += 1;
            }
        }

        for shelter in 0..shelters {
            let steps = dist[region.shelters[shelter] as usize];
            if steps != u32::MAX {
                cost[robot * shelters + shelter] = steps as u64;
            }
        }
    }

    cost
}

/// The cheapest way to give every robot its own shelter.
///
/// A subset DP, and the state is worth reading slowly because it is the whole
/// algorithm: `best[mask]` is the least total distance for putting the first
/// `popcount(mask)` robots into exactly the shelters in `mask`. The shelters are
/// filled in some order, and the number already filled tells you which robot is
/// next — so no separate "which robot" dimension is needed, and the table is 2^n
/// not 2^n × n.
///
/// Masks are visited in increasing order. Every transition adds one shelter, so
/// it lands on a strictly larger mask, which is therefore not yet used as a
/// source — one forward pass is the whole dynamic program.
fn minimum_instructions(cost: &[u64], shelters: usize) -> u64 {
    let full = 1usize << shelters;
    let mut best = vec![UNREACHABLE; full];
    best[0] = 0;

    for mask in 0..full {
        let robot = mask.count_ones() as usize;
        if robot == shelters || best[mask] == UNREACHABLE {
            continue;
        }

        for shelter in 0..shelters {
            if mask & (1 << shelter) != 0 {
                continue;
            }
            let total = best[mask] + cost[robot * shelters + shelter];
            let next = mask | (1 << shelter);
            if total < best[next] {
                best[next] = total;
            }
        }
    }

    best[full - 1]
}

/// One region's fewest instructions.
fn region_total(region: &Region) -> u64 {
    let shelters = region.shelters.len();
    debug_assert_eq!(
        region.robots.len(),
        shelters,
        "every region on the lake has as many robots as shelters"
    );
    minimum_instructions(&costs(region), shelters)
}

/// The product of every region's minimum, as the puzzle asks.
fn product(input: &[u8]) -> u64 {
    parse(input)
        .iter()
        .map(region_total)
        .fold(1u64, u64::saturating_mul)
}

/// The product of the fewest instructions needed in each region.
pub fn part1(input: &[u8]) -> Answer {
    Answer::Number(product(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three regions the puzzle works through, and their three totals.
    const EXAMPLE: &[u8] = b"\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn the_worked_example_is_three_regions() {
        assert_eq!(parse(EXAMPLE).len(), 3);
    }

    #[test]
    fn the_worked_example_regions_take_28_36_and_48() {
        let totals: Vec<u64> = parse(EXAMPLE).iter().map(region_total).collect();
        assert_eq!(totals, vec![28, 36, 48]);
    }

    #[test]
    fn the_worked_example_multiplies_to_48384() {
        assert_eq!(part1(EXAMPLE), 48384);
    }

    #[test]
    fn a_robot_and_a_shelter_side_by_side_cost_one_step() {
        // The smallest possible region: distances are the only thing being
        // summed, and there is no assignment choice to make.
        assert_eq!(part1(b"#@S#\n"), 1);
    }

    #[test]
    fn crystals_are_not_walked_on() {
        // The direct route is blocked, so the robot has to go round: two steps
        // right, one down, two left, one down. A shortest-path walk that stepped
        // onto a crystal would say 3.
        assert_eq!(part1(b"#@#S#\n#.#.#\n#...#\n##.##\n"), 6);
    }

    #[test]
    fn the_cheapest_pairing_is_not_always_the_nearest_pair() {
        // Robots at columns 1 and 10, shelters at 9 and 11 on one open row.
        // Greedy takes the single nearest pair first — the right robot to the
        // shelter at 9, one step — and leaves the left robot ten steps from the
        // other shelter: 11 in total. Giving the near shelter to the left robot
        // (8 steps) and the right robot its own neighbour (1 step) costs 9. The
        // DP has to find that, so this is the test that would fail if it only
        // ever looked at nearest pairs.
        assert_eq!(part1(b"#@.......S@S.#\n"), 9);
    }

    #[test]
    fn blank_lines_and_a_trailing_newline_do_not_make_extra_regions() {
        assert_eq!(parse(b"#@S#\n\n#@S#\n\n").len(), 2);
        assert_eq!(parse(b"\n\n#@S#\n").len(), 1);
    }

    #[test]
    fn every_worked_example_region_has_a_complete_pairing() {
        // Not every robot can reach every shelter — the crystals wall some pairs
        // apart — but each region does have a pairing that covers all of them,
        // which is the only reachability the solve actually needs. A missing
        // route would leave this at `UNREACHABLE`.
        for (index, region) in parse(EXAMPLE).into_iter().enumerate() {
            let total = region_total(&region);
            assert!(
                total != UNREACHABLE,
                "worked-example region {index} has no complete pairing"
            );
        }
    }
}
