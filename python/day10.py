#!/usr/bin/env python3
"""Day 10 in Python: robots, shelters and one broadcast instruction at a time.

Same rule as the other four implementations: the whole process, reading
inputs/day10.txt from the repository root, printing the same line as they do.
Same algorithms as the Rust version — BFS distances plus a subset DP for part 1,
one automaton per crystal-isolated maze plus A* for part 2 — so diffing this file
against rust/src/days/day10.rs is the two languages.

Where this file is Python and not Rust with different punctuation:

  - A region is just a list of strings. Part 1's BFS uses a `deque`, and part 2's
    flood fill uses a set of `(x, y)` tuples; there is no reason to flatten the
    grid into bytes when the grids are a few thousand cells.
  - The assignment is a dict-free subset DP: `best[mask]` is a list, `bit_count()`
    says which robot is next, and `1 << n` is the shelter set. That is the same
    recurrence as the Rust code, written the way Python reads.
  - Part 2's automata are tuples `(transitions, start, goal, distances)`, and the
    product state is one big integer. Python's `int` is arbitrary precision, so
    the packed key needs no `u64` argument; `key >> shift & mask` decodes a robot.
  - `heapq` is the A* open list. The heuristic is the largest remaining
    robot-to-shelter distance: one broadcast moves each robot at most one step,
    so the slowest robot is a lower bound on the answer.

The example is checked in both modes: 28 * 36 * 48 = 48384 individually, and
21 * 16 * 34 = 11424 in broadcast mode.
"""

import heapq
import sys
import time
from collections import deque

INPUT = "inputs/day10.txt"

# Up, down, left, right — the order every automaton is indexed by.
DIRS = ((0, -1), (0, 1), (-1, 0), (1, 0))

INF = 10**18


def regions(raw):
    """Yield each map as a list of non-empty lines, split on blank lines."""
    block = []
    for line in raw.splitlines():
        if line.strip():
            block.append(line)
        elif block:
            yield block
            block = []
    if block:
        yield block


def positions(grid, wanted):
    """Every `wanted` character's `(x, y)`, in reading order."""
    return [
        (x, y)
        for y, line in enumerate(grid)
        for x, cell in enumerate(line)
        if cell == wanted
    ]


def walkable_neighbours(grid, x, y):
    """The four neighbours of a cell that a robot may step onto."""
    height = len(grid)
    width = len(grid[0])
    for dx, dy in DIRS:
        nx, ny = x + dx, y + dy
        if 0 <= nx < width and 0 <= ny < height and grid[ny][nx] != "#":
            yield nx, ny


def distances(grid, robots, shelters):
    """Shortest walking distance from every robot to every shelter.

    One BFS per robot. `dist[y][x]` is `None` when the crystals cut the two apart.
    """
    matrix = []
    for sx, sy in robots:
        dist = [[None] * len(grid[0]) for _ in range(len(grid))]
        dist[sy][sx] = 0
        queue = deque([(sx, sy)])
        while queue:
            x, y = queue.popleft()
            for nx, ny in walkable_neighbours(grid, x, y):
                if dist[ny][nx] is None:
                    dist[ny][nx] = dist[y][x] + 1
                    queue.append((nx, ny))
        matrix.append([INF if dist[y][x] is None else dist[y][x] for x, y in shelters])
    return matrix


def assignment(cost):
    """The cheapest pairing of robots to distinct shelters.

    `best[mask]` is the least cost of filling exactly the shelters in `mask` with
    the first `popcount(mask)` robots. That count is why the state needs no
    separate robot dimension: the number of shelters already filled says which
    robot is next.
    """
    n = len(cost)
    best = [INF] * (1 << n)
    best[0] = 0

    for mask in range(1 << n):
        robot = mask.bit_count()
        if robot == n or best[mask] == INF:
            continue
        for shelter in range(n):
            if mask & (1 << shelter):
                continue
            started = mask | (1 << shelter)
            total = best[mask] + cost[robot][shelter]
            if total < best[started]:
                best[started] = total

    return best[-(1)]


def part1(raw):
    product = 1
    for grid in regions(raw):
        robots = positions(grid, "@")
        shelters = positions(grid, "S")
        product *= assignment(distances(grid, robots, shelters))
    return product


def automata(grid):
    """Split one region into its crystal-isolated components.

    On this lake every component holds exactly one robot and one shelter, so a
    component is a deterministic automaton over the robot's position: four
    transitions per cell, and a blocked direction is a self-loop (the robot
    waits). Returns `(transitions, start, goal, distance-to-goal)` per component.
    """
    width = len(grid[0])
    height = len(grid)
    walk = {(x, y) for y in range(height) for x in range(width) if grid[y][x] != "#"}
    seen = set()
    out = []

    for seed in sorted(walk):
        if seed in seen:
            continue

        members = []
        stack = [seed]
        seen.add(seed)
        while stack:
            x, y = stack.pop()
            members.append((x, y))
            for nx, ny in walkable_neighbours(grid, x, y):
                if (nx, ny) not in seen:
                    seen.add((nx, ny))
                    stack.append((nx, ny))
        members.sort()

        index = {cell: i for i, cell in enumerate(members)}
        inside = set(members)

        transitions = []
        for x, y in members:
            here = index[(x, y)]
            for dx, dy in DIRS:
                nx, ny = x + dx, y + dy
                transitions.append(index[(nx, ny)] if (nx, ny) in inside else here)

        start = index[next(cell for cell in members if grid[cell[1]][cell[0]] == "@")]
        goal = index[next(cell for cell in members if grid[cell[1]][cell[0]] == "S")]

        dist = [None] * len(members)
        dist[goal] = 0
        queue = deque([goal])
        while queue:
            state = queue.popleft()
            x, y = members[state]
            for nx, ny in walkable_neighbours(grid, x, y):
                nxt = index[(nx, ny)]
                if dist[nxt] is None:
                    dist[nxt] = dist[state] + 1
                    queue.append(nxt)

        out.append((transitions, start, goal, dist))

    return out


def broadcast(comps):
    """Shortest direction word that parks every robot in its own shelter.

    A* over the product of the automata, with one packed integer as the key. The
    key uses `ceil(log2(size))` bits per component; Python's integer is wider than
    the 64 bits the Rust version is limited to, so no packing guard is needed.
    """
    shifts = []
    masks = []
    shift = 0
    for _, _, _, dist in comps:
        bits = (len(dist) - 1).bit_length()
        shifts.append(shift)
        masks.append((1 << bits) - 1 if bits else 0)
        shift += bits

    def state(key, index):
        return (key >> shifts[index]) & masks[index]

    start = 0
    goal = 0
    for index, (_, first, last, _) in enumerate(comps):
        start |= first << shifts[index]
        goal |= last << shifts[index]

    def heuristic(key):
        return max(dist[state(key, index)] for index, (_, _, _, dist) in enumerate(comps))

    best = {start: 0}
    open_list = [(heuristic(start), 0, start)]

    while open_list:
        _, spent, key = heapq.heappop(open_list)
        if best.get(key) != spent:
            continue
        if key == goal:
            return spent

        following = [0] * 4
        floor = [0] * 4
        for index, (transitions, _, _, dist) in enumerate(comps):
            here = state(key, index) * 4
            for direction in range(4):
                there = transitions[here + direction]
                following[direction] |= there << shifts[index]
                floor[direction] = max(floor[direction], dist[there])

        spent += 1
        for direction in range(4):
            candidate = following[direction]
            if best.get(candidate, INF) <= spent:
                continue
            best[candidate] = spent
            heapq.heappush(open_list, (spent + floor[direction], spent, candidate))

    raise RuntimeError("no broadcast word parks every robot")


def part2(raw):
    product = 1
    for grid in regions(raw):
        product *= broadcast(automata(grid))
    return product


def report(raw):
    print(f"day 10  part 1: {part1(raw)}  part 2: {part2(raw)}")


# The three worked regions, with both parts' totals from the puzzle.
EXAMPLE = """\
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
"""


def check():
    problems = []

    first = part1(EXAMPLE)
    if first != 48384:
        problems.append(f"part 1 example -> {first} (want 48384)")

    second = part2(EXAMPLE)
    if second != 11424:
        problems.append(f"part 2 example -> {second} (want 11424)")

    for number, grid in enumerate(regions(EXAMPLE), start=1):
        robots = positions(grid, "@")
        shelters = positions(grid, "S")
        want = {1: (28, 21), 2: (36, 16), 3: (48, 34)}[number]
        got = (assignment(distances(grid, robots, shelters)), broadcast(automata(grid)))
        if got != want:
            problems.append(f"region {number} -> {got} (want {want})")

    print("\n".join(problems) if problems else "ok")
    return 1 if problems else 0


def bench():
    raw = open(INPUT).read()

    # Part 1 is microseconds; part 2 is tens of milliseconds and best-of-5 is
    # already finding the fast run.
    for name, solve, runs in (("part 1", part1, 200), ("part 2", part2, 5)):
        best = INF
        for _ in range(runs):
            started = time.perf_counter()
            solve(raw)
            best = min(best, (time.perf_counter() - started) * 1e6)
        print(f"best {best:.1f} µs per solve ({name})")


def main(argv):
    if "--help" in argv:
        print("usage: day10.py [--check | --bench]")
        return 0

    if "--check" in argv:
        return check()

    if "--bench" in argv:
        bench()
        return 0

    report(open(INPUT).read())
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
