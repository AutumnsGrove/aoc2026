//! Day 6 — the tangled lighting system: a square grid of lights, handed to us as
//! adjacency lists instead of a picture.
//!
//! Each line is `light-neighbour,neighbour,...` and connections have no
//! direction, so the input is an undirected graph. The Elves call it a grid
//! because that is what the wires physically make; the job is to find the light
//! in the exact middle of that grid without ever drawing it.
//!
//! The graph *is* a square grid, and a square grid can be recognised from one
//! fact: only the four corners touch exactly two lights. Everything on an edge
//! (not at a corner) touches three, and everything inside touches four. So the
//! middle light is found with two breadth-first searches and no coordinates at
//! all:
//!
//! - A breadth-first search from one corner finds the corner diagonally across
//!   from it, at distance `2 * m` where the grid is `m + 1` lights on a side.
//! - The corner *beside* the first one is the corner at distance `m`.
//! - The only light at distance `m` from both of those corners is the middle
//!   one: the first says `row + column == m`, the second says `row - column == 0`,
//!   and together they say `(m/2, m/2)`.
//!
//! `m` has to be even for that light to exist, which is the same statement as
//! "the grid has an odd number of lights on a side" — the puzzle asking for *the*
//! middle light is what tells us it does.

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

    // The number being read, and the light whose neighbour list we are in. IDs
    // are positive, so `0` means "no number in hand yet".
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

/// The ID of the light in the exact middle of the grid.
pub fn part1(input: &[u8]) -> u64 {
    let wires = layout(&parse(input));
    let lights = (wires.starts.len() - 1) as u32;

    let mut dist = vec![u32::MAX; lights as usize];
    let mut from_beside = vec![u32::MAX; lights as usize];

    // A light touching exactly two others is a corner of the square.
    let corners: Vec<u32> = (0..lights).filter(|&id| degree(&wires, id) == 2).collect();
    assert_eq!(corners.len(), 4, "the wires do not form a square grid");

    let corner = corners[0];
    let opposite = distances(&wires, corner, &mut dist);

    // Across the grid is `m + m`; along one side is `m`.
    let m = dist[opposite as usize] / 2;

    let beside = *corners
        .iter()
        .find(|&&id| id != corner && dist[id as usize] == m)
        .expect("no corner beside the first one");

    distances(&wires, beside, &mut from_beside);

    let middle = (0..lights)
        .find(|&id| dist[id as usize] == m && from_beside[id as usize] == m)
        .expect("the grid has no middle light");

    middle as u64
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


    #[test]
    fn the_worked_example_puts_6_in_the_middle() {
        assert_eq!(part1(EXAMPLE), 6);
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

        // From the top-left corner: the far corner is four steps away, and the
        // middle is two steps whichever way you go.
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
