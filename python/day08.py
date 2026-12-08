#!/usr/bin/env python3
"""Day 8 in Python: the pass password word.

Same rule as the other four implementations: the whole process, reading
inputs/day08.txt from the repository root, printing the same line as they do.
Same algorithms as the Rust version, part 1 building the string and part 2
jumping over it, so diffing this file against rust/src/days/day08.rs is the two
languages.

Where this file is Python and not Rust with different punctuation:

  - The input is three `key: value` lines, so it is a dict built by
    `line.partition(":")` and then three lookups. No hand-written scanner, and a
    missing key raises with its own name in the message instead of a default.
  - The grown string is a `bytearray`, so a step is `text += text[a:b][::-1]`:
    one slice, one reverse, one append. That reads exactly like the rule the
    puzzle states, which is the reason to write it this way in Python.
  - `math.isqrt` is the integer square root, so `steps_for` is a closed form with
    no float in it at all — no rounding to argue about at 10^14.
  - Part 2's answer is a `bytes` object from a generator, decoded once at the
    end. Python has arbitrary-precision integers, so nothing here can overflow.
"""

import sys
import time
from math import isqrt

INPUT = "inputs/day08.txt"

# Part 2's shift: the warden's new protocol adds a hundred trillion.
LATER = 100_000_000_000_000


def parameters(raw: str) -> tuple:
    """The seed, the start and the length, by name."""
    found = {}

    for line in raw.splitlines():
        key, colon, value = line.partition(":")
        if colon:
            found[key.strip()] = value.strip()

    try:
        return found["Seed"], int(found["Password start"]), int(found["Password length"])
    except (KeyError, ValueError) as problem:
        raise SystemExit(f"{INPUT} does not have the three parameters: {problem}")


def length_after(seed: int, steps: int) -> int:
    """The length after `steps` steps: the seed plus 1+2+…+steps.

    That triangle number is the whole reason part 2 never builds the string: it
    says where every block starts without any block being there.
    """
    return seed + steps * (steps + 1) // 2


def steps_for(seed: int, needed: int) -> int:
    """The fewest steps after which the string holds `needed` letters."""
    if needed <= seed:
        return 0

    steps = isqrt(2 * (needed - seed))
    while length_after(seed, steps) < needed:
        steps += 1
    while steps and length_after(seed, steps - 1) >= needed:
        steps -= 1

    return steps


def grow(seed: bytes, needed: int) -> bytes:
    """The seed grown until it holds `needed` letters.

    Step N copies the N letters at positions N..2N-1 in reverse onto the end,
    which as a Python slice is `text[last - step + 1 : last + 1][::-1]`.
    """
    text = bytearray(seed)
    step = 1

    while len(text) < needed:
        last = 2 * step - 2
        text += text[last - step + 1 : last + 1][::-1]
        step += 1

    return bytes(text)


def letter_at(seed: bytes, at: int) -> int:
    """The letter at index `at` (from 0) without building the string.

    Find the step whose block holds `at`, map the index through that step's
    reversal (`2k-2-offset`), and ask again of the shorter string. A letter in the
    newest block arrives below index 2k, and 2k letters need only about 2*sqrt(k)
    steps, so the step count divides down 14 000 000 → 7 500 → 175 → 26 → 10 → 6 →
    4 → 2 → 1: nine rounds, not fourteen million.
    """
    steps = steps_for(len(seed), at + 1)

    while steps:
        before = length_after(len(seed), steps - 1)
        if at < before:
            # Older than this block: jump to the first string that holds it.
            steps = steps_for(len(seed), at + 1)
            continue

        at = 2 * steps - 2 - (at - before)
        steps -= 1

    return seed[at]


def part1(raw: str) -> str:
    """The password: `length` letters from `start`."""
    seed, start, length = parameters(raw)
    last = start + length - 1

    return grow(seed.encode(), last)[start - 1 : last].decode()


def part2(raw: str) -> str:
    """The same password with the start moved a hundred trillion letters out."""
    seed, start, length = parameters(raw)
    first = start - 1 + LATER

    return bytes(letter_at(seed.encode(), first + offset) for offset in range(length)).decode()


def report(raw: str) -> None:
    print(f"day 08  part 1: {part1(raw)}  part 2: {part2(raw)}")


def bench() -> None:
    """Best of 20, input already in memory, same shape as the other four."""
    raw = open(INPUT).read()

    for name, solve in (("part 1", part1), ("part 2", part2)):
        best = float("inf")

        for _ in range(20):
            started = time.perf_counter()
            solve(raw)
            best = min(best, time.perf_counter() - started)

        print(f"best {best * 1e6:.1f} µs per solve ({name})")


# The worked example: `dceacbed`, and `edebcaac` once the start moves a hundred
# trillion letters out. Both come from the puzzle, which is what makes them ground
# truth rather than this file checking itself.
EXAMPLE = """Seed: abcde
Password start: 60
Password length: 8
"""


def check() -> int:
    problems = []

    if (found := part1(EXAMPLE)) != "dceacbed":
        problems.append(f"part 1 example -> {found} (want dceacbed)")

    if (found := part2(EXAMPLE)) != "edebcaac":
        problems.append(f"part 2 example -> {found} (want edebcaac)")

    # The jump against the string it jumps over: 60 steps of the example seed is
    # 1 835 letters, and `letter_at` has to place every one of them.
    seed = b"abcde"
    text = grow(seed, length_after(len(seed), 60))
    for at, want in enumerate(text):
        if (got := letter_at(seed, at)) != want:
            problems.append(f"letter {at} -> {got!r} (want {want!r})")
            break

    print("\n".join(problems) or "ok")
    return 1 if problems else 0


def main(argv: list) -> int:
    if "--help" in argv:
        print("usage: day08.py [--check | --bench]")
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
