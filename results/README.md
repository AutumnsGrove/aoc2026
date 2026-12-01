# Measured numbers

Every number here came from a command in this repository, on the machine below.
Nothing is estimated and nothing is remembered from a scrollback.

`timings.csv` is the log: one row per measurement, append-only, so December can be
read backwards. This file explains what the columns mean and what the numbers do
and do not prove.

```sh
make results     # append this run to timings.csv
make compare     # the same three runs, printed instead of recorded
make inputs      # re-record input checksums after saving a new day
```

## The other files here

- `timings.csv` — the measurements, append-only.
- `ANSWERS.md` — every submitted answer and whether the site took it. An answer
  should exist in the repository, not only in a scrollback.
- `answers.csv` — the same rows, for anything that wants to diff them.
- `input-checksums.txt` — sha256, line count and byte count of each input. The
  inputs themselves never enter git; this is how a timing is tied to the exact
  numbers that produced it.

## The machine

| | |
|---|---|
| Machine | Apple M2 |
| OS | macOS 26.3 |
| Rust | rustc 1.91.1 (release build: fat LTO, 1 codegen unit, `panic=abort`) |
| C | Apple clang 21.0.0, `-std=c11 -O3 -march=native` |
| Python | 3.13.13 (Miniforge), no third-party packages |

## Columns

| Column | Meaning |
|---|---|
| `date` | when the row was recorded |
| `machine` | `sysctl machdep.cpu.brand_string`, so a row from another box is obvious |
| `language` | `rust`, `c`, or `python` |
| `scope` | `process`: the whole program solving day 1. `startup`: the same program doing nothing. `solve`: in process, input already in memory, no start-up, no I/O |
| `day` | which puzzle; `0` for a `startup` row |
| `best_us` | fastest of 20 runs, microseconds |
| `median_us` | middle of 20 runs, microseconds |

`best` and `median` are both kept because they disagree: the median is what you
get on average and includes every interruption, the best is what the code costs
when nothing else is happening. Optimising shows up in `best` first.

## What one run costs, 2026-12-01

Day 1, both parts, whole process, best of 20 (second recorded run in
`timings.csv`; the first one was part 1 only and is still in the log):

| Language | Process | Startup (nothing) | Work |
|---|---:|---:|---:|
| Rust | 2 348 µs | 2 253 µs | ~95 µs |
| C | 1 962 µs | 1 940 µs | ~22 µs |
| Python | 12 847 µs | 10 574 µs | ~2 273 µs |

Read the `Work` column, not the `Process` column. Day 1's arithmetic is between
0.05 ms and 1.6 ms, and every runtime spends one to eleven milliseconds simply
arriving. A whole-process number on a puzzle this small is a measurement of
process start-up with a rounding error where the puzzle should be.

That is not a reason to stop measuring the whole process — it is the rule, and by
day 20 the puzzle will be bigger than the runtime. It is a reason to read the
`startup` rows as the floor they are.

## In process, input already in memory

Best of 200, the puzzle alone, per part:

| Language | Part 1 | Part 2 | How |
|---|---:|---:|---|
| Rust | 16.5 µs | 16.5 µs | parse into a `Vec<u64>`, `sort_unstable`, walk the runs |
| C | 4.0 µs | 4.0 µs | parse and count straight into `counts[id]`, one pass, no sort |
| Python | 153.8 µs | 154.3 µs | `bytes.split()` + `Counter.most_common` |

Both parts are the same frequency table read from opposite ends, so each number
above is the whole cost of one part — parse included. Under `all` the Rust and C
versions each pay that twice, once per part: 32.9 µs and 8.0 µs. A shared pass
would halve both, and is the obvious optimisation if day 1 ever matters to the
budget. It does not yet.

**These are not a language comparison.** They are three different algorithms:
Rust sorts, C counts. C is four times faster here because the C version never
sorts anything, not because C is four times faster than Rust.

The fix is to write the counting version in Rust and then re-measure, which is a
one-pass change to `rust/src/days/day01.rs`. It waits until part 2's rule is
known, because part 2 may well change what needs counting.

What the numbers *do* already say, and it is the interesting part:

- **The same trick beats a better language.** Giving up the sort is worth more
  than any compiler. That is the lesson a speed budget is for.
- **Python's floor is 11 ms.** It could receive the fastest algorithm ever
  written and still lose to a Rust program that does nothing, and still consume
  more than 1 % of a one-second budget before solving anything.
- **C's start-up is 300 µs cheaper than Rust's.** `std` initialisation, mostly.
  At 25 days in one process that is paid once, which is why `aoc2026 all` is one
  process and not twenty-five.

## Noise

Repeated runs of the *same* binary on the same input drifted by 7 % to 15 %
depending on the moment — a laptop, not a benchmark rig. So:

- Differences under ~10 % are not a result. Do not report them as one.
- `best` is the value to compare; `median` is context.
- A change has to show up as a bigger gap than the drift before it earns a
  commit message claiming it.
