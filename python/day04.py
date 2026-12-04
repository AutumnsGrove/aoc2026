#!/usr/bin/env python3
"""Day 4 in Python: the shortest instruction sequence that reprints a barcode.

Same rule as the other four implementations: the whole process, reading
inputs/day04.txt from the repository root, printing the same line as they do.
Same algorithm as the Rust version — part 1 walks the period of each short
barcode with a bitmask per residue class; part 2 glues the document into one long
barcode and rejects a period by the first distance that is a multiple of it and
carries two different known colors.

Where this file is Python and not Rust with different punctuation: part 2's
conflict test is `any(a and b and a != b for a, b in zip(bar, bar[d:]))`. `zip`
over two views of the same bytes compares every pair at distance `d` in one
expression, and `any` stops at the first word of disagreement — no index, no
bounds, no loop written out. It is the same idea as day 1's `Counter` and day
3's set of tuples: let the C inside the standard library do the per-element work
and keep only the rule in Python.

Part 1 keeps the bitmask because eight bytes is too small to gain anything from
trickery, and part 2 needs the memo because the same distance comes up from
several periods and a 20 000-byte scan is not free even in C.
"""

import sys
import time

INPUT = "inputs/day04.txt"

COLOR = {
    ord("r"): 1 << 0,
    ord("o"): 1 << 1,
    ord("y"): 1 << 2,
    ord("g"): 1 << 3,
    ord("b"): 1 << 4,
    ord("v"): 1 << 5,
}

# Part 1's worked example: the six short barcodes, and the 16 they total.
PART1_EXAMPLE = b"rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n"

# Part 2's: the same document rewritten with stray newlines — as one barcode it
# needs 16 instructions, the puzzle says.
PART2_EXAMPLE = (
    b"rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n"
    b"?y??v?or\n????r?o\n??\n?????\n?r??v?r\n"
)


def shortest(line: bytes) -> int:
    """The fewest instructions that print one barcode."""
    length = len(line)
    for period in range(1, length + 1):
        classes = [0] * period

        for i, byte in enumerate(line):
            classes[i % period] |= COLOR.get(byte, 0)

        # One bit per color, so a class with more than one bit holds two colors.
        if all(mask & (mask - 1) == 0 for mask in classes):
            return period

    # Unreachable: period = length always fits.
    return length


def part1(raw: bytes) -> int:
    return sum(shortest(line) for line in raw.split(b"\n") if line)


def conflicts(bar: bytes, distance: int) -> bool:
    """Is there a pair of known, different colors exactly `distance` apart?

    `bar` is already mapped to one bit per color with `?` as 0, so "known" is
    "not zero" and two different nonzero bytes are two different colors.
    """
    return any(a and b and a != b for a, b in zip(bar, bar[distance:]))


def part2(raw: bytes) -> int:
    bar = bytes(COLOR.get(byte, 0) for byte in raw if byte not in b"\n\r")
    length = len(bar)
    if length == 0:
        return 0

    # 0 = distance not asked about yet, True = clean, False = conflicts.
    memo: dict[int, bool] = {}

    for period in range(1, length + 1):
        fits = True

        # Two positions share a residue class exactly when their distance is a
        # multiple of the period, so one conflicting multiple rules it out.
        for multiple in range(period, length, period):
            bad = memo.get(multiple)
            if bad is None:
                bad = conflicts(bar, multiple)
                memo[multiple] = bad
            if bad:
                fits = False
                break

        if fits:
            return period

    return length


def report(raw: bytes) -> None:
    print(f"day 04  part 1: {part1(raw)}  part 2: {part2(raw)}")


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
        print(f"best {best * 1e3:.1f} ms per solve ({name})")


def check() -> int:
    problems = []

    if part1(PART1_EXAMPLE) != 16:
        problems.append(f"part 1 example -> {part1(PART1_EXAMPLE)} (want 16)")
    if part2(PART2_EXAMPLE) != 16:
        problems.append(f"part 2 example -> {part2(PART2_EXAMPLE)} (want 16)")

    print("\n".join(problems) or "ok")
    return 1 if problems else 0


def main(argv: list[str]) -> int:
    if "--help" in argv:
        print("usage: day04.py [--check | --bench]")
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
