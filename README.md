# aoc2026

Advent of Code 2026 in Rust. Every star, and **the entire process — reading all
25 inputs, solving all 50 parts, printing every answer — in under one second.**

```sh
make all      # every solved day
make day N=1  # one day
make bench    # where the time actually goes
make time     # the rule
make wall     # the rule, repeated, in microseconds
```

## Why

Plenty of people will solve December by pasting each puzzle into an assistant and
taking the answer. The interesting part is not the answer; it is what happens when
the answer has to arrive in a microsecond. So the constraint here is a budget, not
a leaderboard: 50 answers under 1 s of wall clock, on a laptop, with the inputs
read from disk.

That makes the whole month a Rust course with daily homework. Everything is
measured (`make bench`), everything is committed, and the slow days get explained.

## Inputs

Not in git — Advent of Code inputs are personal and [the site asks that they not
be published](https://adventofcode.com/about). Save yours as
`inputs/dayNN.txt`; see [`inputs/README.md`](inputs/README.md). The binary runs
from the repository root and reads them from there.

## Status

| Day | Puzzle | Part 1 | Part 2 |
|----:|--------|:------:|:------:|
| 1 | Dusty Shed | … | — |

`…` means the code exists here but the answer has not been accepted by the site
yet. `✔` means the site took it.

Times from `make time` (all solved days in one process):

| Date | Days solved | Wall clock |
|------|------------:|-----------:|
| — | 0 | — |

## Where the time goes

Measured, not guessed, on day 1:

| What | Time |
|------|-----:|
| process start + exit, solving nothing | 2.00 ms |
| `aoc2026 all` with day 1 present | 2.06 ms |
| ...of which solving day 1 | 16.7 µs |
| ...of which reading day 1's 8 KB input | ~9 µs |

The lesson is already visible: the process itself costs two milliseconds
before a single puzzle is touched, so day 1's arithmetic is 3 % of the run.
At this scale all 25 days would finish in about 4 ms. The one-second budget
will not be lost to overhead — it will be lost to the two or three days each
year that want a graph search or a simulation, and those are the ones this
repository is really about.

## Layout

```
rust/src/main.rs        cli and the read → solve → format → single write pipeline
rust/src/bench.rs       best-of-N timing
rust/src/input.rs       inputs/dayNN.txt
rust/src/days/mod.rs    number → part1/part2
rust/src/days/dayNN.rs  one day each
```

Conventions, commands and the rules live in [`AGENTS.md`](AGENTS.md).
