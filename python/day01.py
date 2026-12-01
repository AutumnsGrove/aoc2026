#!/usr/bin/env python3
"""Day 1 in Python: the honest fast version.

Same rule as the Rust version — the whole process, reading inputs/day01.txt from
the repository root. That includes interpreter start-up and the import of
collections, because leaving those out is exactly how Python gets to look fast.
Same output format as the other two, for the same reason.

The lesson is in the shape of the code: no Python loop touches individual
characters or lines. bytes.split() and Counter are C doing the work; the only
Python-level operations are a few int() calls and a multiply. A character loop
here would be roughly a hundred times slower than this, and that difference is
the whole point of the comparison.

Part 2 is part 1 from the other end of the same frequency table.
"""

import sys
import time
from collections import Counter

INPUT = "inputs/day01.txt"

EXAMPLE = (
    b"57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n"
)


def part1(raw: bytes) -> int:
    counts = Counter(raw.split())
    product = 1
    for token, _count in counts.most_common(3):
        product *= int(token)
    return product


def part2(raw: bytes) -> int:
    counts = Counter(raw.split())
    product = 1
    for token, _count in counts.most_common()[-3:]:
        product *= int(token)
    return product


def report(raw: bytes) -> None:
    print(f"day 01  part 1: {part1(raw)}  part 2: {part2(raw)}")


def bench() -> None:
    """Best of 200 per part, input already in memory.

    The same shape as the C `--bench` and the Rust `bench`: no process start-up,
    no file read, just the puzzle. This is the number that compares algorithms;
    the whole-process number compares runtimes.
    """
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
    want = (76 * 57 * 43, 45 * 78 * 55)
    got = (part1(EXAMPLE), part2(EXAMPLE))
    print(got[0], got[1], "ok" if got == want else "WRONG")
    return 0 if got == want else 1


def main(argv: list[str]) -> int:
    if "--help" in argv:
        print("usage: day01.py [--check | --bench]")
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
