#!/usr/bin/env python3
"""Day 7 in Python: the shovel location instructions.

Same rule as the other four implementations: the whole process, reading
inputs/day07.txt from the repository root, printing the same line as they do.
Same algorithm as the Rust version — three kinds of equation between named
points, swept until a sweep learns nothing new — so diffing this file against
rust/src/days/day07.rs is the two languages.

Where this file is Python and not Rust with different punctuation:

  - The document is split once with `read_text().splitlines()` and each line with
    `.split(" ")`, which is the whole parser. `int()` already accepts both `+17`
    and `-17`, so no sign ever needs looking at.
  - The three shapes become three dicts and one list of rules, and the sweep is a
    plain `for` over them. There is no attempt to hash names into rows: strings
    are the keys, and Python hashes them already.
  - A location that the document never determines is simply absent from
    `known` — the example's `H` is not in the dict, and asking for it raises
    rather than inventing a `None` to check everywhere else.
  - `while learned:` with a flag set inside the loop is how the fixed point is
    spelled; the alternative, `while (before := len(known)) != ...`, hides the
    same test inside a walrus.
"""

import sys
import time

INPUT = "inputs/day07.txt"

# What part 1 asks for.
WANTED = "SHOVEL"


def instructions(raw: str) -> tuple:
    """Every line, as (name -> offset, name -> (base, dx, dy), name -> (a, b))."""
    anchors = {}
    offsets = {}
    midpoints = {}

    for line in raw.splitlines():
        name, _, shape, *rest = line.split(" ")

        if shape == "at":
            x, y = rest[0].split(",")
            anchors[name] = (int(x), int(y))
        elif shape == "between":
            midpoints[name] = (rest[0], rest[2])
        else:
            # The third word is the offset itself; `from` and the base follow.
            dx, dy = shape.split(",")
            offsets[name] = (rest[1], int(dx), int(dy))

    return anchors, offsets, midpoints


def locate(raw: str) -> dict:
    """Every location the document pins down, swept to a fixed point.

    Each rule is read in both directions, because the chain from an anchor to the
    shovel runs both ways: a midpoint with both ends known gives the middle, and
    a midpoint with one end known gives the other end.
    """
    anchors, offsets, midpoints = instructions(raw)
    known = dict(anchors)

    while True:
        before = len(known)

        for name, (base, dx, dy) in offsets.items():
            if name not in known and base in known:
                (bx, by) = known[base]
                known[name] = (bx + dx, by + dy)
            elif name in known and base not in known:
                (nx, ny) = known[name]
                known[base] = (nx - dx, ny - dy)

        for name, (first, second) in midpoints.items():
            if name not in known and first in known and second in known:
                (ax, ay), (bx, by) = known[first], known[second]
                known[name] = ((ax + bx) // 2, (ay + by) // 2)
            elif name in known and first in known and second not in known:
                (mx, my), (ax, ay) = known[name], known[first]
                known[second] = (2 * mx - ax, 2 * my - ay)
            elif name in known and second in known and first not in known:
                (mx, my), (bx, by) = known[name], known[second]
                known[first] = (2 * mx - bx, 2 * my - by)

        if len(known) == before:
            return known


def part1(raw: str) -> tuple:
    """The coordinates of SHOVEL."""
    return locate(raw)[WANTED]


def report(raw: str) -> None:
    first, second = part1(raw)
    # Part 2's text is not readable until the site accepts part 1, so there is
    # nothing to print for it yet — the other four print the same em dash.
    print(f"day 07  part 1: {first},{second}  part 2: —")


def bench() -> None:
    """Best of 20, input already in memory, same shape as the other four."""
    raw = open(INPUT).read()

    best = float("inf")
    for _ in range(20):
        started = time.perf_counter()
        part1(raw)
        best = min(best, time.perf_counter() - started)

    print(f"best {best * 1e6:.1f} µs per solve (part 1)")


# The worked example, and its answer: 10185,13797. The chain has to be read
# backwards (SHOVEL ← C ← D ← B ← A), and G's offset from H never resolves,
# because H is mentioned nowhere else.
EXAMPLE = """A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"""


def check() -> int:
    problems = []

    if part1(EXAMPLE) != (10185, 13797):
        problems.append(f"part 1 example -> {part1(EXAMPLE)} (want (10185, 13797))")

    # The whole chain, not only the shovel: a rule read the wrong way round could
    # still land SHOVEL in the right place by luck of the last midpoint.
    known = locate(EXAMPLE)
    for name, want in {
        "A": (10606, 13707),
        "B": (10623, 13546),
        "D": (10501, 13717),
        "C": (10410, 13777),
        "F": (9960, 13817),
        "E": (10379, 13888),
    }.items():
        if known.get(name) != want:
            problems.append(f"{name} -> {known.get(name)} (want {want})")

    # The unrelated instructions must stay unknown rather than default to 0,0.
    if "H" in known:
        problems.append(f"H was invented as {known['H']}")

    print("\n".join(problems) or "ok")
    return 1 if problems else 0


def main(argv: list) -> int:
    if "--help" in argv:
        print("usage: day07.py [--check | --bench]")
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
