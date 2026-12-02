#!/usr/bin/env python3
"""Day 2 in Python: the honest fast version.

Same rule as the other four implementations: the whole process, reading
inputs/day02.txt from the repository root, printing the same line as they do.
That includes interpreter start-up and the import of itertools, because leaving
those out is exactly how Python gets to look fast.

The lesson is the same shape as day 1: push the per-byte work into C, and leave
Python only the sum over pairs.

- `bytes.translate(None, delete)` removes the whitespace, in C.
- `bytes.translate(table)` turns the program into its colour indices 0..5, in C.
  After that first byte the program is no longer letters, so nothing else in this
  file has to know what "y" means.
- `itertools.pairwise` walks (previous, current) pairs in C, so the gap between
  consecutive waypoints is a C-level walk as well, not an index loop.

What is left is a Python-level generator: one 6x6 tuple lookup per instruction,
947 of them. That is the number the comparison is about — a per-character Python
loop costs roughly a hundred times what the same walk costs in C or Rust, and no
amount of micro-optimising the expression changes the order of magnitude.
"""

import sys
import time
from itertools import pairwise

INPUT = "inputs/day02.txt"

WHITESPACE = b" \t\r\n"

# roygbv -> 0..5, so the parse result can be indexed into DIST directly.
COLOURS = bytes.maketrans(b"roygbv", bytes(range(6)))

# DIST[from][to]: steps forward to the next waypoint of colour `to`, with zero
# steps read as a full lap. dist[v][v] == 6 is the rule that a colour is always
# six ahead of itself.
DIST = (
    (6, 1, 2, 3, 4, 5),
    (5, 6, 1, 2, 3, 4),
    (4, 5, 6, 1, 2, 3),
    (3, 4, 5, 6, 1, 2),
    (2, 3, 4, 5, 6, 1),
    (1, 2, 3, 4, 5, 6),
)

# The four worked examples, program and expected distance.
EXAMPLES = (
    (b"roygbv", 11),
    (b"vbgyor", 30),
    (b"vvvvvv", 35),
    (b"obbvb", 16),
)


def colours(raw: bytes) -> bytes:
    """The program as colour indices, whitespace gone."""
    return raw.translate(None, WHITESPACE).translate(COLOURS)


def total_distance(prog: bytes) -> int:
    # b"\\x00" is red, the waypoint the robot starts on, so it is the "previous
    # colour" for the first instruction as well.
    return sum(DIST[prev][cur] for prev, cur in pairwise(b"\x00" + prog))


def part1(raw: bytes) -> int:
    return total_distance(colours(raw))


def report(raw: bytes) -> None:
    print(f"day 02  part 1: {part1(raw)}  part 2: —")


def bench() -> None:
    """Best of 200, input already in memory: the same shape as the C --bench and
    the Rust bench, so the three numbers compare the same thing."""
    with open(INPUT, "rb") as handle:
        raw = handle.read()

    best = float("inf")
    for _ in range(200):
        started = time.perf_counter()
        part1(raw)
        best = min(best, time.perf_counter() - started)
    print(f"best {best * 1e6:.1f} µs per solve (part 1)")


def check() -> int:
    problems = [
        f"{program.decode()} -> {got} (want {want})"
        for program, want in EXAMPLES
        if (got := total_distance(colours(program))) != want
    ]
    print("\n".join(problems) or "ok")
    return 1 if problems else 0


def main(argv: list[str]) -> int:
    if "--help" in argv:
        print("usage: day02.py [--check | --bench]")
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
