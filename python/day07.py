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
    """Every line, as three lists: anchors, offsets and midpoints.

    Lists and not dicts on purpose: day 7's document defines some locations two
    or three times, and those repeats are extra equations, not corrections. A dict
    keyed by name would keep the last one and quietly lose the rest — which is
    enough to cut the graph into 84 pieces instead of 92 connected groups.
    """
    anchors = []
    offsets = []
    midpoints = []

    for line in raw.splitlines():
        name, _, shape, *rest = line.split(" ")

        if shape == "at":
            x, y = rest[0].split(",")
            anchors.append((name, int(x), int(y)))
        elif shape == "between":
            midpoints.append((name, rest[0], rest[2]))
        else:
            # The third word is the offset itself; `from` and the base follow.
            dx, dy = shape.split(",")
            offsets.append((name, rest[1], int(dx), int(dy)))

    return anchors, offsets, midpoints


def locate(raw: str) -> dict:
    """Every location the document pins down, swept to a fixed point.

    Each rule is read in both directions, because the chain from an anchor to the
    shovel runs both ways: a midpoint with both ends known gives the middle, and
    a midpoint with one end known gives the other end.
    """
    anchors, offsets, midpoints = instructions(raw)
    known = {name: (x, y) for name, x, y in anchors}

    while True:
        before = len(known)

        for name, base, dx, dy in offsets:
            if name not in known and base in known:
                (bx, by) = known[base]
                known[name] = (bx + dx, by + dy)
            elif name in known and base not in known:
                (nx, ny) = known[name]
                known[base] = (nx - dx, ny - dy)

        for name, first, second in midpoints:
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


def connected(offsets: list, midpoints: list) -> dict:
    """Name -> the name at the root of its connected group.

    The document is 92 separate graphs — the "extra unrelated instructions" — and
    the system part 2 solves is only the one X is in.
    """
    parent = {}

    def find(name: str) -> str:
        parent.setdefault(name, name)
        while parent[name] != name:
            parent[name] = parent[parent[name]]
            name = parent[name]
        return name

    def join(a: str, b: str) -> None:
        a, b = find(a), find(b)
        if a != b:
            parent[a] = b

    for name, base, _, _ in offsets:
        join(name, base)
    for name, first, second in midpoints:
        join(name, first)
        join(name, second)

    return {name: find(name) for name in parent}


def part2(raw: str) -> tuple:
    """The coordinates of the X, out of the linear system the rules make.

    The sweep in `locate` cannot get there: every rule around X has two unknowns,
    so no rule can be turned around on its own. Together they are still equations,
    so the document becomes `A x = b` and Gauss-Jordan solves it, once for both
    coordinates — the coefficients are the same, only the answers differ.

    Two guards keep floats honest: X's row must have no free column left in it
    (that is what "the instructions determine this location" means), and the
    answer must land on a whole number.
    """
    anchors, offsets, midpoints = instructions(raw)

    group = connected(offsets, midpoints)
    if "X" not in group:
        raise SystemExit("the instructions never mention X")
    root = group["X"]
    names = sorted(name for name, at in group.items() if at == root)
    column = {name: index for index, name in enumerate(names)}
    width = len(names)

    matrix = []
    for name, x, y in anchors:
        if name in column:
            row = [0.0] * (width + 2)
            row[column[name]] = 1.0
            row[width], row[width + 1] = float(x), float(y)
            matrix.append(row)
    for name, base, dx, dy in offsets:
        if name in column:
            row = [0.0] * (width + 2)
            row[column[name]] = 1.0
            row[column[base]] = -1.0
            row[width], row[width + 1] = float(dx), float(dy)
            matrix.append(row)
    for name, first, second in midpoints:
        if name in column:
            row = [0.0] * (width + 2)
            row[column[name]] = 2.0
            row[column[first]] = -1.0
            row[column[second]] = -1.0
            matrix.append(row)

    # Gauss-Jordan with column pivoting. The rows are dense but almost entirely
    # zeros, and the `if` below skips those, which is what keeps this from being
    # the tens of seconds a dense 725-by-725 elimination would take in Python.
    pivot_row = [-1] * width
    pivots = 0
    for col in range(width):
        found = next(
            (k for k in range(pivots, len(matrix)) if abs(matrix[k][col]) > 1e-9),
            None,
        )
        if found is None:
            continue  # a free column: no rule decides this location

        matrix[pivots], matrix[found] = matrix[found], matrix[pivots]
        pivot = matrix[pivots][col]
        matrix[pivots] = [cell / pivot for cell in matrix[pivots]]

        for k, row in enumerate(matrix):
            factor = row[col]
            if k == pivots or abs(factor) < 1e-12:
                continue
            above = matrix[pivots]
            matrix[k] = [cell - factor * other for cell, other in zip(row, above)]

        pivot_row[col] = pivots
        pivots += 1

    for row in matrix[pivots:]:
        if all(abs(cell) < 1e-9 for cell in row[:width]) and any(
            abs(cell) > 1e-6 for cell in row[width:]
        ):
            raise SystemExit("the instructions contradict each other")

    here = column.get("X")
    if here is None or pivot_row[here] < 0:
        raise SystemExit("the instructions do not pin down the X")

    answer = matrix[pivot_row[here]]
    if any(pivot_row[col] < 0 and abs(answer[col]) > 1e-9 for col in range(width)):
        raise SystemExit("the X is not determined: its row still leans on a free column")

    x, y = round(answer[width]), round(answer[width + 1])
    if abs(answer[width] - x) > 1e-6 or abs(answer[width + 1] - y) > 1e-6:
        raise SystemExit("the answer is not a whole number")
    return x, y


def report(raw: str) -> None:
    first, second = part1(raw)
    x, y = part2(raw)
    print(f"day 07  part 1: {first},{second}  part 2: {x},{y}")


def bench() -> None:
    """Best of 20, input already in memory, same shape as the other four."""
    raw = open(INPUT).read()

    for name, solve in (("part 1", part1), ("part 2", part2)):
        # Part 2 is milliseconds, so twenty runs of it is a second of waiting for
        # a number four significant figures long. Five is enough there, twenty
        # where the solve is microseconds.
        runs = 20 if name == "part 1" else 5

        best = float("inf")
        for _ in range(runs):
            started = time.perf_counter()
            solve(raw)
            best = min(best, time.perf_counter() - started)

        print(f"best {best * 1e6:.1f} µs per solve ({name})")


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

    # Part 2's example: every rule around the X has two unknowns, so the sweep
    # gives up there and only the algebra answers. 3X = 2P + R = 12,6 puts the X
    # at 4,2.
    knot = """P is at 0,0
R is at 12,6
Q is between R and X
X is between P and Q
"""
    if (found := part2(knot)) != (4, 2):
        problems.append(f"part 2 example -> {found} (want (4, 2))")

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
