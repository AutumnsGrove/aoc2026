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

## Commands

```sh
make all        # answers for every solved day
make day N=1    # one day, while solving it
make bench      # best-of-200 timings per part, plus the whole pipeline
make test       # cargo test
make time       # the rule
make wall       # the rule again, repeated, reported in microseconds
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
inputs/          dayNN.txt, gitignored; see inputs/README.md
```

Adding a day is: write `rust/src/days/dayNN.rs` with `pub fn part1(&[u8]) -> u64`,
add `pub mod dayNN;`, add one entry to `DAYS`.

## Conventions, and the reasons

- **No dependencies.** `rust/Cargo.toml` has no `[dependencies]` section and should
  keep none. Every crate pulled in is compile time, a supply-chain surface, and a
  layer between the code and the machine. Speed here comes from knowing what the
  code does, not from a fast library.
- **Answers are `u64`.** If a day ever genuinely needs text, change the day
  signature deliberately rather than sprinkling `String` through the registry.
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

See `README.md` for the day table. Keep it current in the same commit as the code.
