# aoc2026

Advent of Code 2026 in Rust. Every star, and **the entire process — reading all
25 inputs, solving all 50 parts, printing every answer — in under one second.**

```sh
make           # every solved day (Rust — the one that counts)
make day N=1   # one day
make bench     # where the time actually goes, per part
make time      # the rule: whole process, /usr/bin/time -p
make wall      # the rule again, repeated, in microseconds
make compare   # Rust, C and Python on the same clock
make results   # append this run to results/timings.csv
make test      # cargo test + the C and Python self-checks
```

## Why

Plenty of people will solve December by pasting each puzzle into an assistant and
taking the answer. The interesting part is not the answer; it is what happens when
the answer has to arrive in a microsecond. So the constraint here is a budget, not
a leaderboard: 50 answers under 1 s of wall clock, on a laptop, with the inputs
read from disk.

That makes the whole month a Rust course with daily homework. Everything is
measured (`make bench`), everything is committed, and the slow days get explained.

## Three languages

Rust is the project. C and Python exist for exactly one day so far, as yardsticks:
the same puzzle, the same rule, the same clock, to see what the budget actually
buys.

Day 1, whole process, best of 20 runs (Apple M2):

| Language | Process | of which start-up | of which puzzle |
|---|---:|---:|---:|
| Rust | 2 348 µs | 2 253 µs | ~95 µs |
| C | 1 962 µs | 1 940 µs | ~22 µs |
| Python | 12 847 µs | 10 574 µs | ~2 273 µs |

Python spends eleven milliseconds before it reads the file. That is the argument
for the rule, in one row.

In process, input already in memory, best of 200: Rust 16.5 µs, C 4.0 µs, Python
153.8 µs per part — but those three are **different algorithms**, so they are not a
language comparison. Read [`results/README.md`](results/README.md) for why, for
the noise floor, and for the machine these came off.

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
rust/              the project
  src/main.rs        cli and the read → solve → format → single write pipeline
  src/bench.rs       best-of-N timing, and timing the process from outside
  src/input.rs       inputs/dayNN.txt
  src/days/mod.rs    number → part1/part2
  src/days/dayNN.rs  one day each
c/day01.c          yardstick: the same puzzle in C
python/day01.py    yardstick: the same puzzle in Python
tools/wall.py      one clock, used for every number in results/
tools/record.sh    appends a measurement run to results/timings.csv
results/           the numbers and the answers, recorded, not remembered
inputs/            dayNN.txt, gitignored
```

Conventions, commands and the rules live in [`AGENTS.md`](AGENTS.md).
