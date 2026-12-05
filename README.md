# aoc2026

Advent of Code 2026 in Rust. Every star, and **the entire process — reading all
25 inputs, solving all 50 parts, printing every answer — in under one second.**

```sh
make           # every solved day (Rust — the one that counts)
make day N=1   # one day
make bench     # where the time goes, Rust, per part
make inner     # the same for all five languages, one block per day
make time      # the rule: whole process, /usr/bin/time -p
make wall      # the rule again, repeated, in microseconds
make compare   # all five, on the same clock
make c N=2     # one day in one yardstick language (c, go, python, ts)
make results   # append this run to results/timings.csv
make test      # cargo test + every language's self-check, every day
```

## Why

Plenty of people will solve December by pasting each puzzle into an assistant and
taking the answer. The interesting part is not the answer; it is what happens when
the answer has to arrive in a microsecond. So the constraint here is a budget, not
a leaderboard: 50 answers under 1 s of wall clock, on a laptop, with the inputs
read from disk.

That makes the whole month a Rust course with daily homework. Everything is
measured (`make bench`), everything is committed, and the slow days get explained.

## Five languages

Rust is the project. C, Go, Python and TypeScript exist as yardsticks, one per
day, in all four languages: the same puzzle, the same rule, the same clock, to see
what the budget actually buys. Each one is written the way that language would
write it, so reading them side by side is the point.

Every day, whole process, best of 20 runs (Apple M2, 2026-12-05):

| Language | Day 1 | Day 2 | Day 3 | Day 4 | Day 5 | Start-up |
|---|---:|---:|---:|---:|---:|---:|
| C | 2 024 µs | 1 956 µs | 6 391 µs | 2 270 µs | 2 045 µs | 2 015 µs |
| Rust | 2 418 µs | 2 314 µs | 6 484 µs | 2 571 µs | 2 223 µs | 2 308 µs |
| Go | 2 979 µs | 2 735 µs | 7 220 µs | 3 672 µs | 2 780 µs | 2 700 µs |
| TypeScript (Bun) | 8 443 µs | 8 325 µs | 25 531 µs | 10 489 µs | 7 984 µs | 3 983 µs |
| Python | 13 326 µs | 12 023 µs | 166 652 µs | 27 257 µs | 15 722 µs | 10 709 µs |

Read that table for the runtimes, not the puzzles. Days 1, 2 and 5 spend more
milliseconds arriving than solving, and their columns disagree by less than the
machine's noise — a process number cannot tell those puzzles apart. Day 3 is
big enough to see: every language but Python spends more time solving than
starting. Day 4 falls back under the start-up line again — 0.24 ms of Rust work
inside a 2.5 ms process — because a period search over 24 KB is cheap once it is
aimed at the right formulation. Day 5 is the extreme case: 50 bytes of input, a
few thousand button presses, 2 µs of Rust, so its whole column is the runtime
clocking in for work. Start-up is `--help`, the same program doing nothing.

In process, input already in memory, best of 200:

| Language | Day 1 part 1 | Day 2 part 1 | Day 2 part 2 | Day 3 part 1 | Day 3 part 2 | Day 4 part 1 | Day 4 part 2 | Day 5 part 1 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| C | 4.0 µs | 0.34 µs | 3.45 µs | 0.71 ms | 3.43 ms | 114 µs | 94 µs | 3.1 µs |
| Rust | 18.3 µs | 0.50 µs | 3.46 µs | 0.74 ms | 3.22 ms | 123 µs | 121 µs | 2.2 µs |
| Go | 55.2 µs | 0.75 µs | 5.50 µs | 0.85 ms | 3.17 ms | 147 µs | 329 µs | 4.6 µs |
| TypeScript (Bun) | 95.1 µs | 13.2 µs | 16.7 µs | 3.0 ms | 7.8 ms | 0.45 ms | 0.40 ms | 26.5 µs |
| Python | 148.7 µs | 42.5 µs | 145.1 µs | 39.3 ms | 114.5 ms | 7.2 ms | 8.6 ms | 30.0 µs |

Day 3's and day 4's Python and Bun rows are best of 20, not 200: a solve is tens
of milliseconds, and 200 of them would be a minute of waiting for the same answer.
Day 5's C row is where the two sorts show: `qsort`'s comparator is a call per
compare and cost 4.5 µs, a written-out insertion sort 3.1 µs, and `calloc`-ing
three buffers per solve cost another 3 µs on top of that — so all three are
`static` here and none is allocated. Rust's `sort_unstable` and `Vec` are already
what C had to write by hand, which is why the Rust row is the quicker one.

**Only day 1's C row uses a different algorithm** (counting array, no sort), so
its lead there is a data structure, not a compiler. Days 2 and 3 are the same
walk in all five — day 3's only difference is what "is there a tree here" costs
(a byte compare in the compiled four, a `Set` lookup in Bun, a tuple `set` in
Python).

Day 5 is the same walk in all five, with one thing a language chooses rather than
the algorithm: rewriting digits is arithmetic in C and Rust (`% 10` and `place`)
and string work everywhere else (`strings.ReplaceAll`, `str.replace`,
`split(...).join(...)`), because that is what those languages make easy. At 2–5 µs
a solve the choice does not show; the C row having the slower in-process time than
Rust is the sort and the allocator, not the digits.

Day 4 is the same two searches in all five languages, but two different ones
*within* the day. One of those differences was measured and is not a language
result at all: a `switch` on the color byte cost C 199 µs on part 1 and a 256-byte
table cost it 114 µs, and the same change took Rust from 152 to 120 and Go from
248 to 146. Every one of the five now uses a table. The other difference is the
algorithm: part 1 walks each short barcode's period directly, while part 2 glues
the document into one 20 000-byte barcode and rejects a period by its conflicting
*distances* instead, because the direct search there would have been 400 million
byte compares.

TypeScript here runs on **Bun**, which takes a `.ts` file end to end in ~4 ms —
less than Node needed to start and do nothing (30.8 ms). We measured that: on
Node, deleting the type annotations saved 24 ms, because Node loads its
TypeScript transformer on every run, whatever the file size. Node was then
dropped. See [`results/README.md`](results/README.md) for that, the noise floor,
and why Go sits between Rust and Python.

## Inputs

Not in git — Advent of Code inputs are personal and [the site asks that they not
be published](https://adventofcode.com/about). Save yours as `inputs/dayNN.txt`;
see [`inputs/README.md`](inputs/README.md). Every implementation runs from the
repository root and reads them from there.

## Status

Answers are in [`results/ANSWERS.md`](results/ANSWERS.md) — `✔` means the site
accepted it.

| Day | Puzzle | Part 1 | Part 2 |
|----:|--------|:------:|:------:|
| 1 | Dusty Shed | ✔ | ✔ |
| 2 | Waypoint robot | ✔ | ✔ |
| 3 | Misty forest | ✔ | ✔ |
| 4 | Container barcodes | ✔ | ✔ |
| 5 | Fancy microwave | pending | … |

## Layout

```
rust/                the project
  src/main.rs          cli and the read → solve → format → single write pipeline
  src/bench.rs         best-of-N timing, and timing the process from outside
  src/input.rs         inputs/dayNN.txt
  src/days/mod.rs      number → part1/part2
  src/days/dayNN.rs    one day each
results/             the numbers and the answers, recorded, not remembered
inputs/              dayNN.txt, gitignored
```

The yardsticks, one file each per day, same algorithm unless noted:

```
c/dayNN.c            one C program per day
  day01              counting array, no sort (the fastest row, and why)
go/dayNN/main.go     one Go package per day, all in one module
python/dayNN.py      one Python file per day
ts/dayNN.ts          one TypeScript file per day, run by Bun
tools/wall.py        one clock, used for every number in results/
tools/record.sh      appends a measurement run to results/timings.csv
```

Conventions, commands and the rules live in [`AGENTS.md`](AGENTS.md).
