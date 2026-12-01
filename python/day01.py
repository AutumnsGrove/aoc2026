#!/usr/bin/env python3
"""Day 1 part 1 in Python: the honest fast version.

Same rule as the Rust version — the whole process, reading inputs/day01.txt
from the repository root. That includes interpreter start-up and the import of
collections, because leaving those out is exactly how Python gets to look fast.

The lesson is in the shape of the code: no Python loop touches individual
characters or lines. bytes.split() and Counter.most_common() are C doing the
work; the only Python-level operations are three int() calls and a multiply.
A character loop here would be roughly a hundred times slower than this, and
that difference is the whole point of the comparison.
"""

import sys
import time
from collections import Counter

INPUT = "inputs/day01.txt"

EXAMPLE = (
    b"57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n"
)


def top_three_product(raw: bytes) -> int:
    counts = Counter(raw.split())
    product = 1
    for token, _count in counts.most_common(3):
        product *= int(token)
    return product


def part1(path: str) -> int:
    with open(path, "rb") as handle:
        return top_three_product(handle.read())


def bench() -> None:
    """Best of 200 solves with the input already in memory.

    The same shape as the C `--bench` and the Rust `bench`: no process
    start-up, no file read, just the puzzle. This is the number that compares
    algorithms; the whole-process number compares runtimes.
    """
    with open(INPUT, "rb") as handle:
        raw = handle.read()

    best = float("inf")
    for _ in range(200):
        started = time.perf_counter()
        top_three_product(raw)
        best = min(best, time.perf_counter() - started)

    print(f"best {best * 1e6:.1f} µs per solve")


def main(argv: list[str]) -> int:
    if "--help" in argv:
        print("usage: day01.py [--check | --bench]")
        return 0

    if "--bench" in argv:
        bench()
        return 0

    if "--check" in argv:
        want = 76 * 57 * 43
        got = top_three_product(EXAMPLE)
        print(got, "ok" if got == want else "WRONG")
        return 0 if got == want else 1

    print(part1(INPUT))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
