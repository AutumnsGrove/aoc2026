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

Every day, whole process, best of 20 runs (Apple M2, 2026-12-02):

| Language | Day 1 | Day 2 | Start-up |
|---|---:|---:|---:|
| C | 1 966 µs | 1 881 µs | 1 842 µs |
| Rust | 2 392 µs | 2 152 µs | 2 189 µs |
| Go | 2 870 µs | 2 728 µs | 2 650 µs |
| TypeScript (Bun) | 8 721 µs | 8 780 µs | 4 008 µs |
| Python | 13 022 µs | 11 558 µs | 10 621 µs |

Read that table for the runtimes, not the puzzles. Every one of them spends more
milliseconds arriving than day 1 and day 2 together spend solving, and the two
day columns disagree by less than the machine's noise — a process number cannot
tell the two puzzles apart. Start-up is `--help`, the same program doing nothing.

In process, input already in memory, best of 200:

| Language | Day 1 part 1 | Day 2 part 1 | Day 2 part 2 |
|---|---:|---:|---:|
| C | 4.0 µs | 0.36 µs | 3.45 µs |
| Rust | 17.5 µs | 0.54 µs | 3.71 µs |
| Go | 44.0 µs | 0.79 µs | 5.38 µs |
| TypeScript (Bun) | 91.9 µs | 13.6 µs | 16.4 µs |
| Python | 151.5 µs | 42.5 µs | 148.6 µs |

**Only day 1's C row uses a different algorithm** (counting array, no sort), so
its lead there is a data structure, not a compiler. Day 2 is the same two walks in
all five.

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
| 1 | Dusty Shed | ✔ | … |
| 2 | Waypoint robot | ✔ | ✔ |
| 3 | Misty forest | pending | … |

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
