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

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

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

// ---------------------------------------------------------------------------
// Part 2: one instruction, every robot.
//
// Broadcast mode sends the same direction to the whole group, and a robot that
// cannot move in that direction simply waits. The crystals split every region
// into connected components, and on this lake each component holds exactly one
// robot and exactly one shelter — so robots never block each other, and each
// component is a little deterministic automaton: a state is the cell the robot
// stands on, and a direction is a transition that moves or stays put.
//
// The task is then the shortest word over {up, down, left, right} that leaves
// every automaton in its shelter. That word is a path through the product of the
// automata, and A* finds it. The heuristic is the largest single-robot distance
// to its own shelter: one instruction can shorten any robot's remaining walk by
// at most one step, so that maximum is a lower bound on what is left. On the
// largest region here that bound is enough to keep the search to a few thousand
// nodes per robot; without it the product would be 17^12 states.
//
// The state key packs every robot's cell into one `u64`, `ceil(log2(size))` bits
// per component. The real input's worst case is twelve 17-cell mazes, which is
// 60 bits; the assert below is the honest limit of that choice.
// ---------------------------------------------------------------------------

/// One isolated robot's maze, as a four-way deterministic automaton.
struct Automaton {
    /// `trans[state * 4 + direction]` is the next state; direction order is up,
    /// down, left, right, matching `STEPS`.
    trans: Vec<u16>,
    start: u16,
    goal: u16,
    /// Steps from every cell to the shelter, for the A* heuristic.
    dist: Vec<u16>,
}

/// Up, down, left, right — the direction order the whole part assumes.
const STEPS: [(i32, i32); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

/// Split a region into connected walkable components, one automaton each.
///
/// A component is grown by flood fill from an unvisited walkable cell. The
/// crystals are what make this decomposition possible: a robot can never leave
/// its component, so components cannot interact and the broadcast problem is the
/// intersection of their individual ones.
fn automata(region: &Region) -> Vec<Automaton> {
    let cells = region.width * region.height;
    let mut seen = vec![false; cells];
    let mut out = Vec::new();

    for seed in 0..cells {
        if seen[seed] || !region.walkable[seed] {
            continue;
        }

        let mut members: Vec<u32> = Vec::new();
        let mut stack = vec![seed as u32];
        seen[seed] = true;

        while let Some(cell) = stack.pop() {
            members.push(cell);
            let index = cell as usize;
            let column = index % region.width;
            let row = index / region.width;

            for (column_step, row_step) in STEPS {
                let next_column = column as i32 + column_step;
                let next_row = row as i32 + row_step;
                if next_column < 0
                    || next_row < 0
                    || next_column as usize >= region.width
                    || next_row as usize >= region.height
                {
                    continue;
                }
                let next = next_row as usize * region.width + next_column as usize;
                if region.walkable[next] && !seen[next] {
                    seen[next] = true;
                    stack.push(next as u32);
                }
            }
        }

        // Absolute cell -> local state index. The component is small, so this
        // table is rebuilt per component rather than kept for the region; it is
        // also how the robot and shelter below are found without another scan of
        // the members.
        let mut local = vec![u16::MAX; cells];
        for (state, &cell) in members.iter().enumerate() {
            local[cell as usize] = state as u16;
        }

        // The lake is built so that each component isolates one robot with one
        // shelter. If that ever changed, robots in one component could block each
        // other and the automaton would have to describe the whole component's
        // configuration, not one robot's position.
        let start = region
            .robots
            .iter()
            .find(|&&cell| local[cell as usize] != u16::MAX)
            .map(|&cell| local[cell as usize])
            .expect("every component holds one robot");
        let goal = region
            .shelters
            .iter()
            .find(|&&cell| local[cell as usize] != u16::MAX)
            .map(|&cell| local[cell as usize])
            .expect("every component holds one shelter");

        // Transitions: a direction moves to a walkable neighbour in this
        // component, and otherwise leaves the robot where it is. That "otherwise"
        // is the whole difference between broadcast mode and part 1 — a blocked
        // instruction is a wait, not an error.
        let mut trans = Vec::with_capacity(members.len() * 4);
        for &cell in &members {
            let index = cell as usize;
            let column = index % region.width;
            let row = index / region.width;

            for (column_step, row_step) in STEPS {
                let next_column = column as i32 + column_step;
                let next_row = row as i32 + row_step;
                let next = if next_column >= 0
                    && next_row >= 0
                    && (next_column as usize) < region.width
                    && (next_row as usize) < region.height
                {
                    next_row as usize * region.width + next_column as usize
                } else {
                    index
                };

                trans.push(if region.walkable[next] {
                    local[next]
                } else {
                    local[index]
                });
            }
        }

        // Distance to the shelter, breadth first over the same component. Every
        // cell here is connected to the goal by construction, so no cell is left
        // at the `u16::MAX` sentinel.
        let mut dist = vec![u16::MAX; members.len()];
        dist[goal as usize] = 0;
        let mut queue = vec![goal];
        let mut head = 0;
        while head < queue.len() {
            let state = queue[head] as usize;
            head += 1;
            let cell = members[state] as usize;
            let column = cell % region.width;
            let row = cell / region.width;

            for (column_step, row_step) in STEPS {
                let next_column = column as i32 + column_step;
                let next_row = row as i32 + row_step;
                if next_column < 0
                    || next_row < 0
                    || next_column as usize >= region.width
                    || next_row as usize >= region.height
                {
                    continue;
                }
                let next = next_row as usize * region.width + next_column as usize;
                if !region.walkable[next] {
                    continue;
                }
                let next = local[next] as usize;
                if dist[next] == u16::MAX {
                    dist[next] = dist[state] + 1;
                    queue.push(next as u16);
                }
            }
        }

        out.push(Automaton {
            trans,
            start,
            goal,
            dist,
        });
    }

    out
}

/// Bits needed to hold a state index in `0..states`.
fn bits_for(states: usize) -> u32 {
    // `states - 1` is the largest index; its highest set bit is the last bit the
    // key needs. One state needs no bits at all.
    usize::BITS - (states.max(1) - 1).leading_zeros()
}

/// The shortest broadcast word that parks every robot in its own shelter.
///
/// A* over the product of the automata. The key packs all state indices into one
/// `u64`, so the open and visited tables are keyed by a number rather than a
/// tuple — which is what keeps this search cheap enough to run at all.
fn broadcast(comps: &[Automaton]) -> u64 {
    let count = comps.len();

    // Where each component's state lives inside the packed key, and how to mask
    // it back out. The total is asserted below: on this lake it is at most 60
    // bits, and a `u64` key is what makes the search simple.
    let mut shifts = Vec::with_capacity(count);
    let mut masks = Vec::with_capacity(count);
    let mut shift = 0u32;
    for comp in comps {
        let bits = bits_for(comp.dist.len());
        shifts.push(shift);
        masks.push(if bits == 0 { 0 } else { (1u64 << bits) - 1 });
        shift += bits;
    }
    assert!(
        shift <= u64::BITS,
        "the product state does not fit in a u64"
    );

    let state = |key: u64, index: usize| ((key >> shifts[index]) & masks[index]) as usize;

    let mut start = 0u64;
    let mut goal = 0u64;
    for (index, comp) in comps.iter().enumerate() {
        start |= (comp.start as u64) << shifts[index];
        goal |= (comp.goal as u64) << shifts[index];
    }

    // The heuristic at a key: the robot with the longest walk left. One
    // broadcast moves each robot at most one step, so no robot can be finished
    // sooner than its distance, and the slowest one sets the floor.
    let heuristic = |key: u64| -> u32 {
        let mut worst = 0u32;
        for (index, comp) in comps.iter().enumerate() {
            worst = worst.max(comp.dist[state(key, index)] as u32);
        }
        worst
    };

    // `best[key]` is the smallest `g` reached so far. The heuristic is
    // consistent — a step changes it by at most one — so the first time a key is
    // popped its `g` is optimal, and a stale entry is skipped by the check below.
    let mut best: HashMap<u64, u32> = HashMap::new();
    let mut open: BinaryHeap<Reverse<(u32, u32, u64)>> = BinaryHeap::new();

    best.insert(start, 0);
    open.push(Reverse((heuristic(start), 0, start)));

    while let Some(Reverse((_, spent, key))) = open.pop() {
        if best.get(&key) != Some(&spent) {
            continue;
        }
        if key == goal {
            return spent as u64;
        }

        // Build all four successors in one pass over the components. Decoding the
        // key once per component instead of once per direction is the difference
        // between `n` shifts and `4n` of them per node.
        let mut next = [0u64; 4];
        let mut floor = [0u32; 4];
        for (index, comp) in comps.iter().enumerate() {
            let from = state(key, index);
            let base = from * 4;
            let shift = shifts[index];
            for direction in 0..4 {
                let to = comp.trans[base + direction] as usize;
                next[direction] |= (to as u64) << shift;
                floor[direction] = floor[direction].max(comp.dist[to] as u32);
            }
        }

        let spent = spent + 1;
        for direction in 0..4 {
            let candidate = next[direction];
            if best.get(&candidate).is_some_and(|&old| old <= spent) {
                continue;
            }
            best.insert(candidate, spent);
            open.push(Reverse((spent + floor[direction], spent, candidate)));
        }
    }

    unreachable!("every region has a word that parks its robots")
}

/// One region's fewest instructions in broadcast mode.
fn broadcast_total(region: &Region) -> u64 {
    broadcast(&automata(region))
}

/// The product of every region's broadcast minimum.
fn broadcast_product(input: &[u8]) -> u64 {
    parse(input)
        .iter()
        .map(broadcast_total)
        .fold(1u64, u64::saturating_mul)
}

/// The product of the fewest broadcast instructions for each region.
pub fn part2(input: &[u8]) -> Answer {
    Answer::Number(broadcast_product(input))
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
    fn broadcast_mode_takes_21_16_and_34_on_the_worked_example() {
        let totals: Vec<u64> = parse(EXAMPLE).iter().map(broadcast_total).collect();
        assert_eq!(totals, vec![21, 16, 34]);
    }

    #[test]
    fn the_worked_example_multiplies_to_11424_in_broadcast_mode() {
        assert_eq!(part2(EXAMPLE), 11424);
    }

    #[test]
    fn one_maze_in_broadcast_mode_is_just_its_shortest_path() {
        // With a single robot there is nobody to wait for, so the broadcast word
        // is a shortest path. `#@.S#` needs two rights.
        assert_eq!(part2(b"#@.S#\n"), 2);
        // Crystals in the way force the long way round, and a blocked instruction
        // is a wait rather than a wall.
        assert_eq!(part2(b"#@#S#\n#.#.#\n#...#\n##.##\n"), 6);
    }

    #[test]
    fn broadcast_mode_is_not_the_sum_of_individual_walks() {
        // Two 1x7 corridors with the robots at opposite ends. One instruction is
        // one move for each robot, so both reach their shelters in six steps even
        // though the two individual walks add up to twelve.
        assert_eq!(part2(b"#@.....S#\n#S.....@#\n"), 6);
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
