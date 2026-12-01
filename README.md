# aoc2026

Advent of Code 2026 in Rust. Every star, and **the entire process — reading all
25 inputs, solving all 50 parts, printing every answer — in under one second.**

```sh
make           # every solved day (Rust — the one that counts)
make day N=1   # one day
make bench     # where the time goes, Rust, per part
make inner     # the same for all five languages, one line each
make time      # the rule: whole process, /usr/bin/time -p
make wall      # the rule again, repeated, in microseconds
make compare   # all five, plus the JS twin and both runtimes
make js        # day 1 as plain JavaScript, for pricing Node's .ts layer
make bun       # day 1 under Bun instead of Node
make results   # append this run to results/timings.csv
make test      # cargo test + every language's self-check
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

Rust is the project. C, Go, Python and TypeScript exist for exactly one day so
far, as yardsticks: the same puzzle, the same rule, the same clock, to see what the
budget actually buys. Each one is written the way that language would write it, so
reading them side by side is the point.

Day 1, whole process, best of 20 runs (Apple M2):

| Language | Process | of which start-up | of which puzzle |
|---|---:|---:|---:|
| C | 2 303 µs | 2 212 µs | ~91 µs |
| Rust | 2 741 µs | 2 608 µs | ~132 µs |
| Go | 3 086 µs | 2 714 µs | ~371 µs |
| Python | 15 000 µs | 12 287 µs | ~2 713 µs |
| TypeScript (Node) | 64 662 µs | 31 852 µs | ~32 810 µs |

Every runtime spends one to thirty-one milliseconds simply arriving, and day 1's
arithmetic is not in that league. Node is the extreme: 32 ms for the VM, another
29 ms to load one TypeScript module, 0.4 ms for the puzzle.

In process, input already in memory, per part: C 4.0 µs, Rust 17.0 µs, Go 44.4 µs,
Python 158.4 µs, TypeScript 190.4 µs. Only C uses a different algorithm there
(counting array, no sort), so its lead is a data structure, not a compiler.

Two runtime footnotes with their own numbers: `ts/day01.js` is the same program
with the types deleted, and it costs Node **24 ms less** — that is what Node's
TypeScript layer costs on every run, whatever the file size. And the same `.ts`
file on **Bun** takes 8.0 ms end to end, which is less than Node needs to start
and do nothing. See [`results/README.md`](results/README.md) for that, the noise
floor, and why Go sits between Rust and Python.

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

## Layout

```
rust/                the project
  src/main.rs          cli and the read → solve → format → single write pipeline
  src/bench.rs         best-of-N timing, and timing the process from outside
  src/input.rs         inputs/dayNN.txt
  src/days/mod.rs      number → part1/part2
  src/days/dayNN.rs    one day each, sort_unstable over the ids
results/             the numbers and the answers, recorded, not remembered
inputs/              dayNN.txt, gitignored
```

The yardsticks, one file each, same algorithm unless noted:

```
c/day01.c            counting array, no sort (the fastest row, and why)
go/day01.go          slices.Sort over the ids
python/day01.py      bytes.split + Counter
ts/day01.ts          Map + sort, run by Node with the types stripped
tools/wall.py        one clock, used for every number in results/
tools/record.sh      appends a measurement run to results/timings.csv
```

Conventions, commands and the rules live in [`AGENTS.md`](AGENTS.md).
