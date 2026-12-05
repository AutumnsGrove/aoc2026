#!/usr/bin/env python3
"""Day 5 in Python: every value the microwave's screen can show in three presses.

Same rule as the other four implementations: the whole process, reading
inputs/day05.txt from the repository root, printing the same line as they do.
Same algorithm as the Rust version — three rounds of breadth-first search from 0
over the values, every button applied to every value in the round before,
duplicates dropped at the end.

Where this file is Python and not Rust with different punctuation:

  - Part 2's whole search is `for value in queue` while the body appends to
    `queue`: Python's list iterator re-checks the length every step, so the queue
    is the work and the answer at once, with no index to write out.
  - A button is a callable, made by `make_button` from the text between its
    brackets: `lambda v: v * factor` already holds the factor, so the search is
    `for press in buttons` and never asks which kind of button it is holding.
  - The frontier is a set, and one set comprehension does a whole round:
    `{press(v) for v in frontier for press in buttons}`. The duplicates are free,
    which is why the rounds here are three lines instead of a loop with a sort.
  - Digit rewriting is `str.replace` and octal is `format(v, "o")` — both are the
    obvious Python, and both build a string. `int()` reads it back, which also
    throws away the leading zero that a replacement can leave.
"""

import re
import sys
import time

INPUT = "inputs/day05.txt"

PRESSES = 3

# One past the largest value the screen can show: four digits, so 0..9999.
LIMIT = 10_000

# One pair of brackets; the group is what is inside them, which is the button.
BRACKETED = re.compile(rb"\[([^\]]*)\]")

# Part 1's worked example: those buttons, and the values the puzzle says they
# reach in three presses.
EXAMPLE = b"[9] [*9] [/2] [1->9] [oct] [bksp]"
EXAMPLE_VALUES = [
    0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891, 999,
]


def make_button(body: bytes):
    """Turn the text between a pair of brackets into `value -> value`."""
    if body == b"oct":
        # The digits of the octal form, read back as decimal digits.
        return lambda v: int(format(v, "o"))

    if body == b"bksp":
        # 0 // 10 is 0, so "one digit or none" needs no special case.
        return lambda v: v // 10

    if body.startswith(b"*"):
        factor = int(body[1:])
        return lambda v: v * factor

    if body.startswith(b"/"):
        divisor = int(body[1:])
        return lambda v: v // divisor

    arrow = body.find(b"->")
    if arrow >= 0:
        from_digit, to_digit = body[:arrow], body[arrow + 2 :]
        return lambda v: int(str(v).replace(from_digit.decode(), to_digit.decode()))

    digit = int(body)
    # A lone 0 is replaced rather than added to: no leading zeros.
    return lambda v: digit if v == 0 else v * 10 + digit


def parse(raw: bytes) -> list:
    """Every button in the input, in order."""
    return [make_button(body) for body in BRACKETED.findall(raw)]


def reachable(raw: bytes, presses: int = PRESSES) -> set:
    """Every value the screen can show in at most `presses` presses."""
    buttons = parse(raw)

    values = {0}
    frontier = {0}

    for _ in range(presses):
        # One round: every press applied to everything the last round found.
        # A value reached earlier can be pressed again, which only ever produces
        # values that three presses reach anyway.
        frontier = {press(v) for v in frontier for press in buttons}
        values |= frontier

    return values


def part1(raw: bytes) -> int:
    return sum(reachable(raw))


def part2(raw: bytes) -> int:
    """The same walk, pressed until nothing new turns up.

    `for value in queue` while the loop body appends to `queue` is well defined in
    Python — the iterator re-checks the length every step — so the queue is the
    answer as well as the work, and no index is written out.
    """
    buttons = parse(raw)

    seen = {0}
    queue = [0]

    for value in queue:
        for press in buttons:
            # A button that would push past four digits does nothing, which is a
            # step back to the value we are standing on and so already seen.
            nxt = press(value)
            if nxt < LIMIT and nxt not in seen:
                seen.add(nxt)
                queue.append(nxt)

    return sum(queue)


def report(raw: bytes) -> None:
    print(f"day 05  part 1: {part1(raw)}  part 2: {part2(raw)}")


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


def check() -> int:
    problems = []

    values = sorted(reachable(EXAMPLE))
    if values != EXAMPLE_VALUES:
        problems.append(f"part 1 example reaches {values} (want {EXAMPLE_VALUES})")

    total = part1(EXAMPLE)
    if total != 4268:
        problems.append(f"part 1 example -> {total} (want 4268)")

    # The list in this file is the ground truth, so it had better sum too.
    if sum(EXAMPLE_VALUES) != 4268:
        problems.append(f"the example list sums to {sum(EXAMPLE_VALUES)}, not 4268")

    # Part 2's example is the same six buttons searched to exhaustion: the puzzle
    # says those values sum to 35 332 647.
    all_values = part2(EXAMPLE)
    if all_values != 35332647:
        problems.append(f"part 2 example -> {all_values} (want 35332647)")

    print("\n".join(problems) or "ok")
    return 1 if problems else 0


def main(argv: list) -> int:
    if "--help" in argv:
        print("usage: day05.py [--check | --bench]")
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
