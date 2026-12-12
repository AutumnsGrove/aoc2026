#!/usr/bin/env python3
"""Day 12 in Python: the workshop schematic that unfolds into a fractal maze.

Same rule as the other four implementations: the whole process, reading
inputs/day12.txt from the repository root, printing the same line as they do.
Same algorithm as the Rust version — each room type is summarised by the
distances between its four doorways, composed one level at a time from its
side x side grid of blocks one level down — so diffing this file against
rust/src/days/day12.rs shows the two languages.

Where this file is Python and not Rust with different punctuation:

  - `for here in queue` is the breadth-first search: a list is a queue you can
    append to while iterating it, so there is no head index and no deque.
  - A line of the schematic is a bytes object, so a name grid is `b"".join` of
    `side` rows and the wall diagram can be indexed by byte — `floor[pixel]` is
    an `int`, which is why the test is `!= ord(".")`.
  - `heapq.heappush`/`heappop` over a list of `(steps, node)` tuples: the tuple
    comparison is the priority order, so the queue needs no class.
  - `FAR` is an `int` and not `float("inf")` on purpose: every distance stays an
    exact integer, so the answer prints as digits with no conversion at the end.
  - A row of the level matrix is a list of four, and a level is a list of those,
    so `below[kind][door][to]` reads as the puzzle does.

Cost: 36 room types x 9 compositions x 4 searches over 1 444 nodes. Nothing here
is per-pixel of the map, which is 10^13 pixels wide.
"""

import heapq
import sys
import time

INPUT = "inputs/day12.txt"

# A distance no path has: room to add a level's worth of steps without wrapping.
FAR = 1 << 62

# The four doorways, in an order that makes the opposite one `side ^ 1`.
UP, DOWN, LEFT, RIGHT = 0, 1, 2, 3

# Where each doorway is on a grid, as a step. Indexed by doorway.
STEP = [(-1, 0), (1, 0), (0, -1), (0, 1)]


def parse(raw: bytes) -> tuple:
    """Every room: (side, layouts, floors, name-to-room index, the room of T).

    The file is a header, a blank line, a `side` x `side` name grid, a blank
    line, and a `side` x `side` wall diagram. Blank lines are dropped first, so
    what is left is one run of `side` rows after another, and the side length is
    measured from the first row of the first block.
    """
    rows = [row.rstrip(b"\r") for row in raw.split(b"\n")]
    rows = [row for row in rows if row]

    side = 0
    index = {}
    layouts = []
    floors = []
    at = 0

    while at < len(rows):
        head = rows[at]
        at += 1
        if not head.startswith(b'Room "'):
            continue

        name = head[6]
        if side == 0:
            side = len(rows[at])

        layout = b"".join(rows[at : at + side])
        at += side
        floor = b"".join(rows[at : at + side])
        at += side

        if name not in index:
            index[name] = len(layouts)
            layouts.append(layout)
            floors.append(floor)

    return side, layouts, floors, index, index[ord("T")]


def doorway_distances(floor: bytes, side: int) -> list:
    """Distances between one mundane room's four doorways.

    Four breadth-first searches over the floor. A doorway that cannot reach
    another stays FAR: most rooms connect only two or three of their sides.
    """
    middle = side // 2
    doorway = [(0, middle), (side - 1, middle), (middle, 0), (middle, side - 1)]

    doors = [[FAR] * 4 for _ in range(4)]
    for start, (row, column) in enumerate(doorway):
        first = row * side + column
        distance = {first: 0}
        queue = [first]

        for here in queue:
            here_row, here_column = divmod(here, side)
            steps = distance[here] + 1
            for down, across in STEP:
                next_row, next_column = here_row + down, here_column + across
                if not (0 <= next_row < side and 0 <= next_column < side):
                    continue
                pixel = next_row * side + next_column
                if floor[pixel] != ord(".") or pixel in distance:
                    continue
                distance[pixel] = steps
                queue.append(pixel)

        for to, (row, column) in enumerate(doorway):
            pixel = row * side + column
            if pixel in distance:
                doors[start][to] = distance[pixel]

    return doors


def one_level_up(below: list, layouts: list, index: dict, side: int) -> list:
    """Every room's summary, one level up.

    A shortest-path search over the room's side x side grid of blocks, where
    walking inside a block costs what the level below says and crossing a doorway
    costs one step. The block's own four doorways are the middle child's, which is
    the middle of the middle row of the whole block at every level.
    """
    nodes = side * side * 4
    middle = side // 2
    doorway = [
        middle * 4 + UP,
        ((side - 1) * side + middle) * 4 + DOWN,
        (middle * side) * 4 + LEFT,
        (middle * side + side - 1) * 4 + RIGHT,
    ]

    above = []
    for kind, layout in enumerate(layouts):
        summary = [[FAR] * 4 for _ in range(4)]

        for start in range(4):
            distance = [FAR] * nodes
            source = doorway[start]
            distance[source] = 0
            queue = [(0, source)]

            while queue:
                steps, node = heapq.heappop(queue)
                if steps > distance[node]:
                    continue

                door, cell = node % 4, node // 4
                row, column = divmod(cell, side)

                inside = below[index[layout[cell]]]
                for to in range(4):
                    cost = inside[door][to]
                    if cost == FAR:
                        continue
                    reached = steps + cost
                    next_node = cell * 4 + to
                    if reached < distance[next_node]:
                        distance[next_node] = reached
                        heapq.heappush(queue, (reached, next_node))

                down, across = STEP[door]
                next_row, next_column = row + down, column + across
                if not (0 <= next_row < side and 0 <= next_column < side):
                    continue
                next_node = (next_row * side + next_column) * 4 + (door ^ 1)
                reached = steps + 1
                if reached < distance[next_node]:
                    distance[next_node] = reached
                    heapq.heappush(queue, (reached, next_node))

            summary[start] = [distance[doorway[to]] for to in range(4)]

        above.append(summary)

    return above


def across(raw: bytes, expansions: int) -> int:
    """Fewest steps from the leftmost column to the rightmost, after `expansions`.

    No expansion at all is already level 2 — T's name grid, deployed — so the
    number of composition steps is one more than the expansions.
    """
    side, layouts, floors, index, start = parse(raw)

    level = [doorway_distances(floor, side) for floor in floors]
    for _ in range(expansions + 1):
        level = one_level_up(level, layouts, index, side)

    return level[start][LEFT][RIGHT]


def part1(raw: bytes) -> int:
    return across(raw, 8)


def report(raw: bytes) -> None:
    # Day 12 has no part 2: the puzzle's second page is the epilogue, with no
    # question in it, so an em dash goes where the other days print an answer.
    print(f"day 12  part 1: {part1(raw)}  part 2: —")


def bench() -> None:
    """Best of 20, input already in memory, same shape as the other four."""
    with open(INPUT, "rb") as handle:
        raw = handle.read()

    best = float("inf")
    for _ in range(20):
        started = time.perf_counter()
        part1(raw)
        best = min(best, time.perf_counter() - started)
    print(f"best {best * 1e6:.1f} µs per solve (part 1)")


# The worked example: four 5x5 rooms — T, t, 9 and 2 — wound round each other.
# Its two stated answers are 40 steps before any expansion and 19 472 200 after
# eight, which is what --check pins.
EXAMPLE = b'''Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##

Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##

Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##

Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
'''


def check() -> int:
    problems = []

    if (steps := across(EXAMPLE, 0)) != 40:
        problems.append(f"0 expansions -> {steps} (want 40)")
    if (steps := across(EXAMPLE, 8)) != 19472200:
        problems.append(f"8 expansions -> {steps} (want 19472200)")

    side, layouts, _, _, start = parse(EXAMPLE)
    if (side, len(layouts), start) != (5, 4, 0):
        problems.append(f"example parsed as side {side}, {len(layouts)} rooms, T at {start}")

    print("\n".join(problems) or "ok")
    return 1 if problems else 0


def main(argv: list) -> int:
    if "--help" in argv:
        print("usage: day12.py [--check | --bench]")
        return 0

    if "--check" in argv:
        return check()

    if "--bench" in argv:
        bench()
        return 0

    with open(INPUT, "rb") as handle:
        report(handle.read())
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
