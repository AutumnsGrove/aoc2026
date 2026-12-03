#!/usr/bin/env python3
"""Day 3 in Python: trees at the corners of a square, at any rotation.

Same rule as the other four implementations: the whole process, reading
inputs/day03.txt from the repository root, printing the same line as they do.
Same algorithm as the Rust version too, so the comparison is about the language:

- Part 1 names a square by its side, its top row and its left column, then tests
  the four corners.
- Part 2 names a square by one of its four sides, which is two trees. Turn the
  side a quarter turn, (dx, dy) -> (-dy, dx), and the other two corners fall out;
  try both turns, then divide by four because every square has four sides.

Where this file is Python and not Rust with different punctuation: the map is a
`set` of (x, y) tuples, not a byte slice a corner index has to be computed for.
That is the same trade day 1 made with `Counter`: let the C inside the standard
library do the per-cell work, and leave Python only the pair loop that expresses
the rule. It is also why part 1 costs 42 ms here and part 2 costs 270 — 1340
trees make 897 thousand pairs, and a Python-level pair loop is a Python-level
pair loop. The Rust version does the same 897 thousand pairs in 3.3 ms.

The bench is best of 20, not best of 200: at 40 ms and 270 ms a solve, 200 runs
would be a minute of waiting for the same answer. The other four keep 200 runs.
"""

import sys
import time

INPUT = "inputs/day03.txt"
TREE = ord("#")

# Every worked example from the puzzle text, both parts: (map, grid-aligned
# squares, squares at any rotation).
EXAMPLES = (
    (b"#...#\n.....\n.....\n.....\n#...#\n", 1, 1),
    (b".#..#\n.....\n.....\n.#..#\n.....\n", 1, 1),
    (b".....\n.....\n.##..\n.##..\n.....\n", 1, 1),
    (b"#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 1, 5),
    (b"#..#\n.##.\n.##.\n#..#\n", 2, 2),
    (b"#...#\n.....\n..#.#\n.....\n#.#.#\n", 2, 2),
    (b"#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n", 2, 4),
    (b".##..\n.##.#\n.....\n#.##.\n..##.\n", 2, 3),
    (b"#.#.#\n.....\n#.#.#\n.....\n#.#.#\n", 5, 6),
    (b"#####\n#####\n#####\n#####\n#####\n", 30, 50),
    (b".#...\n....#\n.....\n#....\n...#.\n", 0, 1),
    (b"..#..\n.....\n#...#\n.....\n..#..\n", 0, 1),
    (b"....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n", 0, 1),
    (b"#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n", 5, 6),
    (b"..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n", 0, 6),
    (b"#######\n#######\n#######\n#######\n#######\n#######\n#######\n", 91, 196),
)


def parse(raw: bytes) -> tuple[set[tuple[int, int]], int, int]:
    """The trees as (x, y) pairs, plus the grid's width and height."""
    rows = raw.split(b"\n")
    while rows and not rows[-1]:
        rows.pop()  # the trailing newline makes an empty last row
    width = len(rows[0]) if rows else 0
    trees = {
        (x, y)
        for y, row in enumerate(rows)
        for x, char in enumerate(row)
        if char == TREE
    }
    return trees, width, len(rows)


def part1(raw: bytes) -> int:
    trees, width, height = parse(raw)

    squares = 0
    # A square of side s needs s + 1 rows and s + 1 columns, so the side stops
    # one short of the smaller dimension.
    for side in range(1, min(width, height)):
        for row in range(height - side):
            for col in range(width - side):
                if (
                    (col, row) in trees
                    and (col + side, row) in trees
                    and (col, row + side) in trees
                    and (col + side, row + side) in trees
                ):
                    squares += 1

    return squares


def part2(raw: bytes) -> int:
    trees, _, _ = parse(raw)
    # Sorted so the walk is the same order every run; a set's order is not.
    points = sorted(trees)

    corners = 0
    for i, (x1, y1) in enumerate(points):
        for x2, y2 in points[i + 1 :]:
            dx, dy = x2 - x1, y2 - y1

            # Quarter turn one way, then the other: a side can carry a square on
            # either hand. Off the map is simply not in the set.
            if (x1 - dy, y1 + dx) in trees and (x2 - dy, y2 + dx) in trees:
                corners += 1
            if (x1 + dy, y1 - dx) in trees and (x2 + dy, y2 - dx) in trees:
                corners += 1

    # Every square has four sides, so it was counted four times.
    return corners // 4


def report(raw: bytes) -> None:
    print(f"day 03  part 1: {part1(raw)}  part 2: {part2(raw)}")


def bench() -> None:
    """Best of 20, input already in memory: the same shape as the C --bench and
    the Rust bench, so the three numbers compare the same thing."""
    with open(INPUT, "rb") as handle:
        raw = handle.read()

    for name, solve in (("part 1", part1), ("part 2", part2)):
        best = float("inf")
        for _ in range(20):
            started = time.perf_counter()
            solve(raw)
            best = min(best, time.perf_counter() - started)
        print(f"best {best * 1e3:.1f} ms per solve ({name})")


def check() -> int:
    problems = []
    for map_, want_aligned, want_any in EXAMPLES:
        aligned, any_ = part1(map_), part2(map_)
        if (aligned, any_) != (want_aligned, want_any):
            problems.append(
                f"{map_.decode().splitlines()[0]}... -> {aligned}/{any_} "
                f"(want {want_aligned}/{want_any})"
            )
    print("\n".join(problems) or "ok")
    return 1 if problems else 0


def main(argv: list[str]) -> int:
    if "--help" in argv:
        print("usage: day03.py [--check | --bench]")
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
