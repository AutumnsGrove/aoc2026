#!/usr/bin/env python3
"""Day 11 in Python: the parser is the program, and part 2 is intervals.

Same rule as the other four implementations: the whole process, reading
inputs/day11.txt from the repository root, printing the same line as they do.

The machine has one register and no jumps, so there is nothing clever to do with
the execution — it is 187 steps of arithmetic. What this file is about is getting
the 187 lines into a shape Python runs cheaply, and the lesson is the same one as
days 1 and 2: let C do the splitting.

Part 2 inverts the software: every starting value that ends at 2026. Brute force
is out — the answers run to ±10^14 — so the set of values that still reach 2026
is carried backwards as a list of intervals. One instruction turns an interval
into at most two, and merging touching intervals after each step keeps the list
at a few hundred thousand entries instead of 2^84. Python is a decent fit for the
inversion and a poor fit for the run: the interval bookkeeping is ~23 M cheap
operations and wins on the language's `sort()` and list slicing rather than on
raw arithmetic speed.

- `line.split()` is a C-level split on any run of whitespace, so no regex, no
  `re` module, and no Python-level character loop anywhere in the parse.
- `int()` parses the signed constants in C as well — including the negative ones
  (`acc = -12998970072 - acc`), which is why the numbers are taken as words
  rather than scanned by hand.
- The program is then a list of `(op, value, op_char, limit)` tuples, where `op`
  is `operator.add` or a subtraction written out. `operator.add` is a function,
  so the loop pays one indirect call per instruction instead of a branch on a
  string — small, but it keeps the hot loop free of parsing concerns.

Tuples rather than dicts or objects: 187 of them, unpacked in the loop, is the
cheapest thing Python has for "fixed-shape record".
"""

import operator
import sys
import time

INPUT = "inputs/day11.txt"

# The item number the puzzle asks to locate: the North Pole hard copy of pi.
ITEM = 2026

# How many decimal places `--bench` needs; more would print noise, not detail.
BENCH_RUNS = 200


def parse(text):
    """Text in, instructions out.

    Each instruction becomes `(kind, value, comparison, limit)`:

    - `kind` is `operator.add` for `acc = acc + X`, or `None` for `acc = X - acc`
      (subtraction is not one of `operator`'s functions in a form that helps:
      the constant is on the left, so the line is written out).
    - `comparison` is `None`, `operator.lt` or `operator.gt`; `limit` is unused
      when it is None.

    A line that does not look like an instruction is skipped rather than raising:
    the last line of the file is empty, and a broken paste should be a wrong
    answer, not a traceback about the wrong thing.
    """
    program = []

    for line in text.splitlines():
        words = line.split()
        if len(words) < 5 or words[0] != "acc" or words[1] != "=":
            continue

        if words[2] == "acc" and words[3] == "+":
            kind = operator.add
            value = int(words[4])
        elif words[3] == "-" and words[4] == "acc":
            kind = None
            value = int(words[2])
        else:
            continue

        comparison = None
        limit = 0
        if len(words) >= 9 and words[5] == "if" and words[6] == "acc":
            comparison = {"<": operator.lt, ">": operator.gt}.get(words[7])
            if comparison is None:
                continue
            limit = int(words[8])

        program.append((kind, value, comparison, limit))

    return program


def run(program, start):
    """The whole language: one pass over the instructions, no jumps."""
    acc = start

    for kind, value, comparison, limit in program:
        if comparison is not None and not comparison(acc, limit):
            continue

        if kind is None:
            acc = value - acc
        else:
            acc = kind(acc, value)

    return acc


def locate(text):
    """Part 1: the accumulator after the software runs on item 2026."""
    return run(parse(text), ITEM)


# "No bound in this direction". The constants are about 10^14 and a bound can
# drift by about 10^17 at most, so this is unmistakably past any real bound.
UNBOUNDED = 1 << 100


def preimage(program, target):
    """Every starting value whose run ends at `target`, as sorted intervals.

    Each step backwards reads an interval of post-values and produces at most
    two intervals of pre-values:

    - the values where the instruction **ran**, inverted. Inverting `acc + X` is
      `acc - X`; inverting `X - acc` is itself with the ends swapped.
    - the values where it **skipped**, which are unchanged, but only where the
      guard is false.

    Those two are the halves of the guard's threshold, which is why a guard costs
    a comparison rather than a search.
    """
    spans = [(target, target)]

    for kind, value, comparison, limit in reversed(program):
        nxt = []

        for lo, hi in spans:
            if comparison is None:
                nxt.append((lo - value, hi - value) if kind is not None else (value - hi, value - lo))
                continue

            below = comparison is operator.lt
            if kind is operator.add:
                ran = (-UNBOUNDED, limit + value - 1) if below else (limit + value + 1, UNBOUNDED)
                skipped = (limit, UNBOUNDED) if below else (-UNBOUNDED, limit)
                inverse = lambda span: (span[0] - value, span[1] - value)
            else:
                ran = (value - limit + 1, UNBOUNDED) if below else (-UNBOUNDED, value - limit - 1)
                skipped = (limit, UNBOUNDED) if below else (-UNBOUNDED, limit)
                inverse = lambda span: (value - span[1], value - span[0])

            hit = (max(lo, ran[0]), min(hi, ran[1]))
            if hit[0] <= hit[1]:
                nxt.append(inverse(hit))
            hit = (max(lo, skipped[0]), min(hi, skipped[1]))
            if hit[0] <= hit[1]:
                nxt.append(hit)

        # Touching intervals are the same set of values, and merging them is what
        # keeps this linear instead of exponential.
        nxt.sort()
        merged = []
        for span in nxt:
            if merged and span[0] <= merged[-1][1] + 1:
                if span[1] > merged[-1][1]:
                    merged[-1] = (merged[-1][0], span[1])
            else:
                merged.append(span)
        spans = merged

    if any(lo <= -UNBOUNDED or hi >= UNBOUNDED for lo, hi in spans):
        raise AssertionError("an unbounded set of starting values is infinitely many answers")

    return spans


def locate_all(text):
    """Part 2: how many location IDs run through the software to item number."""
    return sum(hi - lo + 1 for lo, hi in preimage(parse(text), ITEM))


# The software the puzzle works through, and where it puts item 2026.
EXAMPLE = """\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"""
EXAMPLE_LOCATION = 3545
EXAMPLE_LOCATIONS = 40


def check():
    problems = []

    where = locate(EXAMPLE)
    if where != EXAMPLE_LOCATION:
        problems.append(f"example -> {where} (want {EXAMPLE_LOCATION})")

    locations = locate_all(EXAMPLE)
    if locations != EXAMPLE_LOCATIONS:
        problems.append(f"example locations -> {locations} (want {EXAMPLE_LOCATIONS})")

    print("\n".join(problems) if problems else "ok")
    return 1 if problems else 0


def best_ns(solve, text, runs):
    """Fastest of `runs` full solves, in nanoseconds, measured from inside.

    The parse is inside the measurement on purpose: it is most of the work on
    this day, and timing only the 187-instruction loop would compare a run with
    a hole in it. The other four languages include their parse too.
    """
    best = None

    for _ in range(runs):
        started = time.perf_counter_ns()
        solve(text)
        elapsed = time.perf_counter_ns() - started
        if best is None or elapsed < best:
            best = elapsed

    return best


def bench(text):
    # Part 1 is microseconds, part 2 is seconds in Python: best-of-3 is already
    # finding the fast run of the second, and best-of-200 would take five minutes.
    print(f"best {best_ns(locate, text, BENCH_RUNS)} ns per solve (part 1)")
    print(f"best {best_ns(locate_all, text, 3)} ns per solve (part 2)")


def main(argv):
    if "--help" in argv:
        print("usage: day11.py [--check | --bench]")
        return 0

    if "--check" in argv:
        return check()

    with open(INPUT, encoding="ascii") as handle:
        text = handle.read()

    if "--bench" in argv:
        bench(text)
        return 0

    print(f"day 11  part 1: {locate(text)}  part 2: {locate_all(text)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
