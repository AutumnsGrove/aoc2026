#!/usr/bin/env python3
"""Day 6 in Python: the tangled lighting system, read as a graph.

Same rule as the other four implementations: the whole process, reading
inputs/day06.txt from the repository root, printing the same line as they do.
Same algorithm as the Rust version — the wires are adjacency lists, two
breadth-first searches from a corner give every light a (row, column), and part 2
picks which of the eight ways up the grid the three anchor lights say it is.

Where this file is Python and not Rust with different punctuation:

  - The graph is a `defaultdict(list)` keyed by light ID. There is no counting-sort
    layout here: a dict of lists is one line to build and one line to read, and at
    1 681 lights the difference Rust cares about is noise Python cannot see.
  - `raw.split()` splits on every run of whitespace, so the lines arrive without
    a newline and a CR from a Windows paste is gone too — no `.strip()` anywhere.
  - `distances` returns a dict and `from_beside[light]` is a plain lookup: a
    missing key would be a bug, and Python would rather raise than pretend.
  - The eight orientations are a comprehension over `swap in (False, True)` and
    `sign in (1, -1)`, which is exactly the shape of the set: two axis choices
    times two signs each. The winning one is found with `all(...)` over the other
    two anchors, generator expressions inside a `for`/`if`.
"""

import sys
import time
from collections import defaultdict, deque

INPUT = "inputs/day06.txt"

# Light 1 at 47,30, light 2 at 29,59, light 3 at 56,35.
ANCHORS = {1: (47, 30), 2: (29, 59), 3: (56, 35)}

# The light part 2 asks for: the one ID past the dense block of 1 to 1680.
WANTED = 2026

# The eight ways to turn a square over and around, as
# (swap the axes?, sign of the first, sign of the second).
SYMMETRIES = [
    (swap, first, second)
    for swap in (False, True)
    for first in (1, -1)
    for second in (1, -1)
]


def wires(raw: bytes) -> dict:
    """Each light to the lights it is wired to, in both directions."""
    adj = defaultdict(list)

    for line in raw.split():
        light, _, others = line.partition(b"-")
        a = int(light)
        for other in others.split(b","):
            b = int(other)
            adj[a].append(b)
            adj[b].append(a)

    return adj


def distances(adj: dict, start: int) -> tuple:
    """Every light's distance from `start`, and the one that came out furthest."""
    dist = {start: 0}
    queue = deque([start])
    furthest = start

    while queue:
        light = queue.popleft()
        for neighbour in adj[light]:
            if neighbour not in dist:
                dist[neighbour] = dist[light] + 1
                # Breadth-first order means the last light discovered is one of
                # the furthest, so nothing has to be compared.
                furthest = neighbour
                queue.append(neighbour)

    return dist, furthest


def board(raw: bytes) -> tuple:
    """Every light's (row, column), in a frame the corners define.

    One corner is (0,0) and the corner `m` steps along one edge is (0,m). A
    light's distance from the first is `row + column`; from the second,
    `row + (m - column)`. Two equations, two unknowns, no drawing.
    """
    adj = wires(raw)

    # A light touching exactly two others is a corner of the square.
    corners = sorted(light for light, near in adj.items() if len(near) == 2)
    if len(corners) != 4:
        raise SystemExit("the wires do not form a square grid")

    first = corners[0]
    from_first, far = distances(adj, first)
    across = from_first[far]
    m = across // 2

    beside = next(
        corner for corner in corners if corner != first and from_first[corner] == m
    )
    from_beside, _ = distances(adj, beside)

    cells = {}
    for light, dist in from_first.items():
        row = (dist + from_beside[light] - m) // 2
        cells[light] = (row, dist - row)

    return cells, across


def turn(symmetry: tuple, cell: tuple) -> tuple:
    """One of the eight, applied to a position."""
    swap, first, second = symmetry
    row, column = cell

    if swap:
        return first * column, second * row
    return first * row, second * column


def orient(cells: dict, wanted: int, anchors: dict) -> tuple:
    """Where light `wanted` lands once lights 1, 2 and 3 sit on `anchors`.

    One anchor fixes where the grid sits, once the turn is chosen; the other two
    are what choose the turn, because only one of the eight puts all three there.
    """
    for symmetry in SYMMETRIES:
        x, y = turn(symmetry, cells[1])
        shift = anchors[1][0] - x, anchors[1][1] - y

        def placed(light: int) -> tuple:
            x, y = turn(symmetry, cells[light])
            return x + shift[0], y + shift[1]

        if all(placed(light) == anchors[light] for light in (2, 3)):
            return placed(wanted)

    raise SystemExit("no orientation puts lights 1, 2 and 3 where the puzzle says")


def part1(raw: bytes) -> int:
    """The ID of the light in the middle of the grid."""
    cells, across = board(raw)
    middle = across // 4

    return next(light for light, cell in cells.items() if cell == (middle, middle))


def part2(raw: bytes) -> tuple:
    """The coordinates of light 2026, once the grid is the right way up."""
    cells, _ = board(raw)
    return orient(cells, WANTED, ANCHORS)


def report(raw: bytes) -> None:
    first, second = part2(raw)
    print(f"day 06  part 1: {part1(raw)}  part 2: {first},{second}")


def bench() -> None:
    """Best of 20, input already in memory, same shape as the other four."""
    with open(INPUT, "rb") as handle:
        raw = handle.read()

    for name, solve in (("part 1", part1), ("part 2", part2)):
        best = float("inf")
        for _ in range(20):
            started = time.perf_counter()
            solve(raw)
            best = min(best, time.perf_counter() - started)
        print(f"best {best * 1e6:.1f} µs per solve ({name})")


# The worked example, and both of its answers: the middle light is 6, and with
# light 1 at 11,20, light 2 at 10,22 and light 3 at 12,20, light 7 is at 12,22.
EXAMPLE = b"7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n"
EXAMPLE_ANCHORS = {1: (11, 20), 2: (10, 22), 3: (12, 20)}


def check() -> int:
    problems = []

    middle = part1(EXAMPLE)
    if middle != 6:
        problems.append(f"part 1 example -> {middle} (want 6)")

    cells, _ = board(EXAMPLE)
    placed = orient(cells, 7, EXAMPLE_ANCHORS)
    if placed != (12, 22):
        problems.append(f"part 2 example -> {placed[0]},{placed[1]} (want 12,22)")

    # The frame is whichever corner the input lists first, so this pins the
    # arithmetic rather than one particular choice: the far corner is (2,2) and
    # the middle is (1,1) whatever corner is (0,0).
    if (cells[2], cells[3], cells[6]) != ((0, 0), (2, 2), (1, 1)):
        problems.append("the corner frame is wrong")

    print("\n".join(problems) or "ok")
    return 1 if problems else 0


def main(argv: list) -> int:
    if "--help" in argv:
        print("usage: day06.py [--check | --bench]")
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
