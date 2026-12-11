# AGENTS.md — aoc2026

Advent of Code 2026 in Rust, by Autumn. The point is not merely to get the stars;
it is to get **all fifty stars with the entire process finishing in under one
second** — the same challenge someone on Hacker News did in Rust. Autumn is
learning Rust as she goes, so the second job of this file is to keep the code
readable by someone who is still meeting the language.

Puzzle text is not stored in this repository (the site asks that it not be
redistributed). Each day module carries a two-line summary of its own rule
instead, which is what the code actually needs.

## The one rule

```sh
make time
```

That builds release and times the whole binary solving every solved day:
reading each input off disk, solving both parts, formatting, and printing. When
all 25 days are done, that number must be **under 1 second**. No warm-up runs, no
"excluding I/O", no per-day average that hides a slow day. If a change pushes it
over, the change is not finished.

Measured with `/usr/bin/time -p`, so it is the process wall clock, not a number
the program reports about itself. `/usr/bin/time -p` only resolves to 10 ms, so
for anything under a tenth of a second use `make wall` instead, which repeats the
run and reports microseconds.

The binary also prints its own `spent` line to stderr while working. That number
starts after process startup, which costs about 2 ms on its own — fine to ignore
at the one-second scale, useless for judging a 17 µs solve.

## Five languages, one rule

Rust is the project and the only language that has to keep the promise. `c/`,
`go/`, `python/` and `ts/` hold the same puzzles as **yardsticks**: measured with
the same clock, on the same input, to keep the one-second budget honest about what
it buys. They exist because Autumn knows Python well and wants a point of
reference in the languages she is learning — reading the same puzzle five ways is
the lesson.

Rules that keep the comparison from lying:

- A yardstick must print **the same answer** as the Rust version, and every
  implementation must pass a self-check (`--check`) against the puzzle's worked
  example. `make test` runs all five.
- Every number in `results/` comes from `tools/wall.py`, which times a spawned
  process from outside. Never compare a number from `make bench`/`make inner` (in
  process) to one from `make compare` (whole process); they measure different
  things, and the difference is milliseconds.
- A faster *algorithm* is not a faster *language*. On day 1 only
  `c/day01.c` counts instead of sorting, so its row wins on data structure. Say so
  in the same breath as the number, every time.
- Write each implementation the way that language would be written, not as Rust
  with different punctuation. Idioms are the lesson.
- **Every day gets all five implementations, the same day.** Not on request, and
  not Rust-first-then-maybe: a day is finished when C, Go, Python and TypeScript
  print the same line as Rust. The comparison is the point; a gap in it is a
  puzzle that can no longer be read five ways.

## Commands

```sh
make all        # answers for every solved day
make day N=1    # one day, while solving it
make bench      # best-of-200 timings per part, plus the whole pipeline
make inner      # the same for all five languages, one line each
make test       # cargo test, plus every language's self-check
make agree      # the five implementations print the same line
make time       # the rule
make wall       # the rule again, repeated, reported in microseconds
make c          # every yardstick day, in C
make c N=2      # day 2 only in C; go/python/ts take N= the same way
make python     # every yardstick day, in Python
make ts         # every yardstick day in TypeScript, run by Bun
make compare    # all five, on the same clock
make results    # append a measurement run to results/timings.csv
make inputs     # record the inputs' checksums, never the inputs
```

Underneath these are plain cargo commands; read the `Makefile` when in doubt.
The binary reads `inputs/dayNN.txt` **relative to the repository root**, so run
it from there.

## Layout

```
rust/src/main.rs      cli, the pipeline (read → solve → format → one write), bench driver
rust/src/bench.rs     best-of-N timing and duration formatting
rust/src/input.rs     inputs/dayNN.txt lookup and a legible missing-file error
rust/src/days/mod.rs  the day registry: number → part1/part2 function pointers
rust/src/days/dayNN.rs  one day per file
c/dayNN.c             yardstick: one file per day in C
go/dayNN/main.go      yardstick: one Go package per day, all in the one module
python/dayNN.py       yardstick: one file per day in Python
ts/dayNN.ts           yardstick: one file per day in TypeScript, run by Bun
tools/wall.py         the one clock every recorded number comes from
tools/record.sh       appends a run to results/timings.csv
results/              timings.csv, ANSWERS.md, and the README explaining both
inputs/               dayNN.txt, gitignored; see inputs/README.md
```

Adding a day is: write `rust/src/days/dayNN.rs` with `pub fn part1(&[u8]) -> Answer`,
add `pub mod dayNN;`, add one entry to `DAYS` — then the same day in the four
other languages, and its number to `YDAYS` at the top of the `Makefile`. No new
make targets: `make c`, `make test`, `make inner`, `make compare` and `make
results` all pick the new day up.

## Conventions, and the reasons

- **No dependencies.** `rust/Cargo.toml` has no `[dependencies]` section and should
  keep none. Every crate pulled in is compile time, a supply-chain surface, and a
  layer between the code and the machine. Speed here comes from knowing what the
  code does, not from a fast library.
- **An answer is an `Answer`.** `Answer::Number(u64)` is every day but one.
  Day 6 part 2 asked for a pair of coordinates and got `Answer::Coords(i64, i64)`
  — the deliberate signature change this rule existed to make room for, made once
  in `days/mod.rs` instead of sprinkling `String` through the registry. A new kind
  of answer grows the enum; `main.rs` still formats with one `{}`.
- **Input is `&[u8]`, not `&str`.** Puzzle input is ASCII. Counting bytes and
  parsing digits by hand avoids UTF-8 validation of data that is already known
  to be valid, and avoids `lines()` iterator overhead in hot loops.
- **No `regex`, no `split` into `Vec<&str>`, no `collect` in a solve.** Parsers
  are hand-written over the byte slice. Reach for a `Vec` only when the problem
  needs one; reach for `HashMap` only when the key space is genuinely sparse.
  Day 1 of a typical year is a counter array, not a hash map.
- **One write to stdout.** `main.rs` formats into a single `String` and writes it
  once. Never add a `println!` in a solve path; it costs a lock and a syscall per
  line and will show up in the bench.
- **Parts stay separate functions.** Sharing work between part 1 and part 2 is
  allowed and sometimes necessary, but do it as a measured optimisation on a
  specific day, not as an architecture imposed on all of them.
- **Comments say why.** The code says what. Assume the reader is Autumn in three
  weeks, mid-December, tired, and holding a puzzle she has half forgotten.

## Inputs are not published

This repository is public. Advent of Code's about page asks: *"If you're posting a
code repository somewhere, please don't include parts of Advent of Code like the
puzzle text or your inputs."* So it does not.

- `inputs/*.txt` is gitignored. `results/input-checksums.txt` is the only trace of
  an input: sha256, line count, byte count. Enough to prove which numbers produced
  an answer, nothing that would let someone else run the puzzle.
- No puzzle text is stored. Each day module's doc comment summarises its rule in
  one or two lines, which is what the code actually needs.
- The puzzle's worked example (twenty-one numbers) **is** embedded in every
  implementation's `--check`. That is a deliberate, documented exception: it is the
  only independent ground truth for the algorithm, it is a test fixture rather
  than an input, and it is the smallest one that can catch a broken
  implementation. If that turns out to be the wrong call, it is one constant per
  file to replace.

## Skills in this repository

Two skills live in `.agents/skills/` — the Agent Skills standard location, which pi
and other compatible tools discover per project:

- **`aoc-day-implementation`** — the whole dance for a new day: input via the
  clipboard, Rust first, yardsticks after, independent verification, measurement,
  recording, commit.
- **`explain-unfamiliar-code`** — how to explain Rust/C/Go/TypeScript syntax to
  someone who knows basic Python, with the day 1 question bank in its
  `references/` directory.

They are committed with the code because they are part of how this repository is
worked on, not personal configuration.

## Committing

Conventional Commits, one commit per meaningful step — solving a part, a tuning
pass, a doc change, a parser refactor. Subject under 50 characters, imperative.

**This repository commits straight to `main`.** That deliberately overrides the
one-branch-one-PR rule in `~/Documents/CLAUDE.md`: this is a solo daily project
with no reviewers, and a pull request per part would be twenty-five PRs of
ceremony before Christmas. If the repo ever gains a collaborator or CI, the
branch rule comes back.

Never commit `inputs/*.txt`, `target/`, or a `.env`.

## How to work with Autumn here

She drives AI to write code and is learning Rust by watching it happen, so:

- **Write the code, then explain the Rust idea in it.** Not a lecture on the
  language; the specific concept the code just used (`fn(&[u8]) -> u64` function
  pointers, why `black_box` exists, what fat LTO does, why `u8` arithmetic needs
  `u64`), tied to the lines in front of her.
- **Optimise in measured steps.** Run `make bench` before and after, show both
  numbers, and say why the change helped. An optimisation without a before/after
  pair is a guess and does not go in.
- **Prefer the simple version first**, get the star, commit, then tune. She
  merges nothing she has not seen work.
- **Name the trade-off** whenever clarity and speed disagree, and pick one on
  purpose.

## Status

`results/ANSWERS.md` is the answer of record — a submitted answer that the site
accepted, written down here, not in a chat window. `README.md` carries the day
table. Keep both current in the same commit as the code.
