# Measured numbers

Every number here came from a command in this repository, on the machine below.
Nothing is estimated and nothing is remembered from a scrollback.

`timings.csv` is the log: one row per measurement, append-only, so December can be
read backwards. This file explains what the columns mean and what the numbers do
and do not prove.

```sh
make results     # append this run to timings.csv
make compare     # the same five runs, printed instead of recorded
make inner       # in-process timings, all five, no start-up
make inputs      # re-record input checksums after saving a new day
```

## The machine

| | |
|---|---|
| Machine | Apple M2 |
| OS | macOS 26.3 |
| Rust | rustc 1.91.1 (release build: fat LTO, 1 codegen unit, `panic=abort`) |
| C | Apple clang 21.0.0, `-std=c11 -O3 -march=native` |
| Go | go1.27.4, `-trimpath -ldflags='-s -w'` |
| Python | 3.13.13 (Miniforge), no third-party packages |
| TypeScript | Node v26.7.0, running `ts/day01.ts` directly (types stripped at parse) |

## Columns

| Column | Meaning |
|---|---|
| `date` | when the row was recorded |
| `machine` | `sysctl machdep.cpu.brand_string`, so a row from another box is obvious |
| `language` | `rust`, `c`, `go`, `python` or `ts` |
| `scope` | `process`: the whole program solving day 1. `startup`: a runtime doing nothing. `solve`: in process, input in memory, no start-up, no I/O |
| `day` | which puzzle; `0` for a `startup` row |
| `best_us` | fastest of 20 runs, microseconds |
| `median_us` | middle of 20 runs, microseconds |

`best` and `median` are both kept because they disagree: the median includes every
interruption, the best is what the code costs when nothing else is happening.
Optimising shows up in `best` first.

## What one run costs, day 1, both parts

Best of 20, whole process:

| Language | Process | Start-up | Work |
|---|---:|---:|---:|
| C | 2 303 µs | 2 212 µs | ~91 µs |
| Rust | 2 741 µs | 2 608 µs | ~132 µs |
| Go | 3 086 µs | 2 714 µs | ~371 µs |
| Python | 15 000 µs | 12 287 µs | ~2 713 µs |
| TypeScript (Node) | 64 662 µs | 31 852 µs | ~32 810 µs |

Read the `Work` column with its own caveat, in the next section. Read the `Process`
column as: every runtime spends one to thirty-one milliseconds arriving, and day
1's arithmetic is not in that league.

**The `Work` subtraction is only trustworthy at the top of this table.** It is the
difference between two measurements of a 2–3 millisecond number, so anything under
about 100 µs in that column is noise wearing a number. C at ~91 µs and Rust at
~132 µs are not distinguishable; Go at ~371 µs is a real difference, and Python's
and Node's are enormous.

### Node pays twice for arriving

`node -e ''` with no modules costs **31 852 µs**. Loading `ts/day01.ts` — reading
it, stripping the types, compiling the ES module — costs **60 951 µs** before the
puzzle begins. So Node's start-up is two layers, and only the first is comparable
to Python's or Go's:

| | Time |
|---|---:|
| Node VM, no modules | 31 852 µs |
| Node VM + load this one `.ts` module | 60 951 µs |
| Two solves (part 1 and part 2) | ~380 µs |

Three fifths of that program is the module system and the type-stripper. The
puzzle is 0.6 % of it.

## In process, input already in memory

Best of 200, the puzzle alone, each part doing its own parse:

| Language | Part 1 | Part 2 | How the frequency table is built |
|---|---:|---:|---|
| C | 4.0 µs | 5.0 µs | count straight into `counts[id]`, one pass, no sort |
| Rust | 17.0 µs | 17.0 µs | `Vec<u64>`, `sort_unstable`, walk the runs |
| Go | 44.4 µs | 38.0 µs | `[]int`, `slices.Sort`, walk the runs |
| Python | 158.4 µs | 164.2 µs | `bytes.split()` + `Counter` |
| TypeScript | 190.4 µs | 189.1 µs | `Map`, then sort the entries |

**Only C uses a different algorithm**, and it is the fastest row because of it. Rust,
Go, Python and TypeScript all sort. So the C number is not a language result, and
it is the standing reminder that the cheapest optimisation here is the data
structure, not the compiler. Giving C's counting array to any of the others is a
change of roughly fifteen lines, and results/README.md has no reason to guess what
it would do.

### Why Go is 2.6× slower than Rust at the same algorithm

Measured separately, because a number nobody can explain is a number to distrust:

| Go | Time |
|---|---:|
| parse only | 10.8 µs |
| parse + sort | 32.8 µs |
| sort of an already-sorted slice | 1.3 µs |

So the parse loop costs ~11 µs and the sort ~22 µs. Rust's parse is ~2 µs and its
sort ~15 µs for the same 2 007 integers. Go pays for bounds checks in a byte loop
that LLVM turns into something leaner in Rust, and for `slices.Sort` being generic
over a dictionary rather than specialised for `int`. Both are real, both are
irrelevant next to 2 700 µs of start-up.

## What the numbers say

- **Start-up is the whole story at this puzzle size.** Until a day's work reaches
  milliseconds, a whole-process number measures the runtime, not the code.
- **The same trick beats a better language.** C wins by not sorting. That is what
  a speed budget is for.
- **Python's floor is 12 ms and Node's is 32 ms.** They get one process for all 25
  days, so those floors are paid once — the budget is 1 000 ms, so neither is
  disqualified. They are simply starting 30 ms behind.
- **Go's floor is close to C's and Rust's** (2.7 ms against 2.2 and 2.6), which is
  the least intuitive result in the table: a garbage-collected runtime with a
  scheduler starts as fast as a C binary.

## Noise

Repeated runs of the *same* binary on the same input drifted by 7 % to 15 %
depending on the moment — a laptop, not a benchmark rig. So:

- Differences under ~10 % are not a result. Do not report them as one.
- `best` is the value to compare; `median` is context.
- A change has to show up as a bigger gap than the drift before it earns a commit
  message claiming it.

## The other files here

- `timings.csv` — the measurements, append-only.
- `ANSWERS.md` — every submitted answer and whether the site took it. An answer
  should exist in the repository, not only in a scrollback.
- `answers.csv` — the same rows, for anything that wants to diff them.
- `input-checksums.txt` — sha256, line count and byte count of each input. The
  inputs themselves never enter git; this is how a timing is tied to the exact
  numbers that produced it.
