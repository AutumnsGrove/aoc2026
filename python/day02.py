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

Part 2 keeps the same shape on purpose: `bytes.count` does the counting in C, and
then 947 Python-level hops spend the letters greedily. It could finish in six
steps instead — drain the current colour, jump to the next one that has letters,
drain that — and that would be a different algorithm from the other four, which
is exactly what a yardstick must not quietly become.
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

# The worked examples, program and expected distance for each part.
EXAMPLES = (
    (b"roygbv", 11, 31),
    (b"vbgyor", 30, 31),
    (b"vvvvvv", 35, 35),
    (b"obbvb", 16, 25),
    (b"rybryb", 16, 32),
    (b"vrvbvg", 21, 33),
    (b"groovyyoyo", 37, 55),
    (b"roygbvroygbvroygbv", 23, 103),
)


def colours(raw: bytes) -> bytes:
    """The program as colour indices, whitespace gone."""
    return raw.translate(None, WHITESPACE).translate(COLOURS)


def total_distance(prog: bytes) -> int:
    # b"\\x00" is red, the waypoint the robot starts on, so it is the "previous
    # colour" for the first instruction as well.
    return sum(DIST[prev][cur] for prev, cur in pairwise(b"\x00" + prog))


def rearranged_distance(prog: bytes) -> int:
    """Spend every letter, always taking the colour that moves furthest.

    From a waypoint of colour `at` the six possible distances belong to `at`,
    `at-1`, `at-2` and so on, so the inner loop walks backwards over six counters
    and takes the first that is not zero.
    """
    counts = [prog.count(colour) for colour in range(6)]
    at = 0
    total = 0

    for _ in range(len(prog)):
        for step in range(6):
            to = (at - step) % 6
            if counts[to]:
                counts[to] -= 1
                total += DIST[at][to]
                at = to
                break

    return total


def part1(raw: bytes) -> int:
    return total_distance(colours(raw))


def part2(raw: bytes) -> int:
    return rearranged_distance(colours(raw))


def report(raw: bytes) -> None:
    print(f"day 02  part 1: {part1(raw)}  part 2: {part2(raw)}")


def bench() -> None:
    """Best of 200, input already in memory: the same shape as the C --bench and
    the Rust bench, so the three numbers compare the same thing."""
    with open(INPUT, "rb") as handle:
        raw = handle.read()

    for name, solve in (("part 1", part1), ("part 2", part2)):
        best = float("inf")
        for _ in range(200):
            started = time.perf_counter()
            solve(raw)
            best = min(best, time.perf_counter() - started)
        print(f"best {best * 1e6:.1f} µs per solve ({name})")


def check() -> int:
    problems = []
    for program, want_given, want_rearranged in EXAMPLES:
        given, rearranged = part1(program), part2(program)
        if (given, rearranged) != (want_given, want_rearranged):
            problems.append(
                f"{program.decode()} -> {given}/{rearranged} "
                f"(want {want_given}/{want_rearranged})"
            )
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
