#!/usr/bin/env python3
"""The month in total: every language, every day, added up.

    tools/tally.py [--days 1 2 3 ...]

Reads results/timings.csv and takes the most recent `process` row for each
(language, day), then sums those bests. What that number is: **twelve separate
whole-process runs**, one per day, start-up and input read and print included.
What it is not: one program doing twelve days, which no language but Rust has
(`./rust/target/release/aoc2026 all`, and `make time`). So it pays one start-up
per day, which is why the `start-up ×12` column is there — it is most of the
number for the compiled languages and almost none of it for Python.

Each row is a best of 20 from the day it was recorded, so a sum of rows is only
as comparable as the machine was between days. The `date` column of the run is
printed above the table for exactly that reason.

No numbers are invented here: everything is a column of the CSV, added up.
"""

import csv
import sys
from pathlib import Path

CSV = Path(__file__).resolve().parent.parent / "results" / "timings.csv"

# The five implementations, in the order the tables use, and how they are spelled.
LANGUAGES = [("c", "C"), ("rust", "Rust"), ("go", "Go"), ("ts", "TypeScript (Bun)"), ("python", "Python")]

# Day 12 is the last day of the month, and its part 2 is the epilogue, so a day
# is one process here and not two.
DAYS = [str(day) for day in range(1, 13)]


def latest(rows: list, scope: str) -> dict:
    """The most recent row per (language, day), and per language for day 0."""
    seen = {}
    for row in rows:
        if row["scope"] != scope:
            continue
        seen[(row["language"], row["day"])] = row
    return seen


def millis(microseconds: float) -> str:
    """A millionth of a second is noise on these numbers; a tenth of a ms is not.

    Thousands are separated by a space, the way every table in this repository
    writes them, so a pasted number matches the file it came from.
    """
    return f"{microseconds / 1000:,.1f} ms".replace(",", " ")


def main(argv: list) -> int:
    if "--help" in argv or "-h" in argv:
        print(__doc__.strip())
        return 0

    days = DAYS
    if "--days" in argv:
        days = argv[argv.index("--days") + 1 :]

    rows = list(csv.DictReader(CSV.open()))
    process = latest(rows, "process")
    startup = latest(rows, "startup")

    lines = []
    totals = []
    for language, name in LANGUAGES:
        picked = [process[(language, day)] for day in days if (language, day) in process]
        if len(picked) != len(days):
            missing = [day for day in days if (language, day) not in process]
            print(f"{name}: no recorded run for day(s) {', '.join(missing)}", file=sys.stderr)
            return 1

        best = sum(float(row["best_us"]) for row in picked)
        median = sum(float(row["median_us"]) for row in picked)
        boot = float(startup[(language, "0")]["best_us"])
        dates = sorted({row["date"] for row in picked})

        totals.append((name, best, median, len(picked), boot, dates))

    whole = sum(best for _, best, _, _, _, _ in totals)

    print(f"{len(days)} days, one whole-process run per day, summed — best of 20 each.")
    print()
    print("| Language | Whole month | Per day | Start-up ×" + str(len(days)) + " | Solving | Share |")
    print("|---|---:|---:|---:|---:|---:|")
    for name, best, median, count, boot, _ in totals:
        print(
            f"| {name} | {millis(best)} | {millis(best / count)} | {millis(boot * count)} "
            f"| {millis(best - boot * count)} | {100 * best / whole:.1f} % |"
        )
    print(
        f"| **all five** | **{millis(whole)}** | — | — | — "
        f"| **{100.0:.0f} %** |"
    )
    print()

    print("What one day is worth, so that nobody reads a total as a flat month:")
    for language, name in LANGUAGES:
        per_day = {
            day: float(process[(language, day)]["best_us"]) for day in days if (language, day) in process
        }
        worst = max(per_day, key=per_day.get)
        print(
            f"  {name:<16} day {worst:>2} is {millis(per_day[worst])} of the total, "
            f"{100 * per_day[worst] / sum(per_day.values()):.1f} %"
        )
    print()

    for name, best, median, count, boot, dates in totals:
        print(f"{name}: best-of-20 sum {millis(best)}, median sum {millis(median)}, recorded {', '.join(dates)}")

    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
