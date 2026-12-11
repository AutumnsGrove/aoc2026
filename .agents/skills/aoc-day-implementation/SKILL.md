---
name: aoc-day-implementation
description: >
  Add or extend an Advent of Code day in this repository across all five
  implementations (Rust, C, Go, Python, TypeScript), verify they agree, measure
  them on the one shared clock, record the numbers and the answers, and push.
  Use when a new day unlocks, when the user says "solve day N", "do day N in
  <language>", "add a yardstick", "record the numbers", or asks to re-measure a
  day after a change.
license: MIT
metadata:
  author: autumn
  version: "1.0.0"
allowed-tools:
  - Read
  - Write
  - Edit
  - Bash(make:*)
  - Bash(git:*)
  - Bash(gh:*)
  - Bash(pbpaste:*)
  - Bash(cargo:*)
  - Bash(go:*)
  - Bash(cc:*)
  - Bash(bun:*)
  - Bash(python3:*)
---

# Day implementation across five languages

`~/Documents/Projects/aoc2026` (public: github.com/AutumnsGrove/aoc2026). Rust is
the project and must keep the promise: **`make time` — every solved day, whole
process, under 1 second.** C, Go, Python and TypeScript exist as yardsticks, so
the same puzzle can be read and measured five ways. Read `AGENTS.md` first; it
wins over this file if they ever disagree.

## Inputs

- `day`: the puzzle number, 1–25.
- `parts`: the puzzle text. Part 1 is public; part 2 text only appears on the
  site after part 1 is submitted, so it must come from the user.

## Goal

Both parts answered and accepted by the site, all five implementations printing a
byte-identical line, every number recorded in `results/`, and the work committed
and pushed — with the tree clean.

## Non-negotiables

- **Never commit `inputs/*.txt`.** Advent of Code asks repositories not to include
  inputs. `results/input-checksums.txt` is the only trace.
- **Never paste the input into the transcript.** It is thousands of tokens of
  noise. Use the clipboard route in step 1.
- **No dependencies.** No crate, no npm package, no pip install.
- **A new day is not finished until all five agree.** `make test` runs every
  self-check for every day; `make c && make go && make python && make ts && make
  day N=x` must print one identical line per day.
- **Every day goes into all five languages, the same day.** Rust first because it
  owns the promise, then C, Go, Python and TypeScript, all printing the same line.
  This is not a request-based extra; the five-way comparison is the point of the
  repository.
- **A number without a measurement is a guess** and does not go in a commit
  message, a README, or a conversation as a claim.

## Steps

### 1. Get the input onto disk without it entering the transcript [human]

Ask the user to copy the puzzle input, then:

```sh
pbpaste > inputs/dayNN.txt
make inputs      # writes sha256, line count, byte count to results/input-checksums.txt
```

Then take a **census** of the shape, never the contents. Reduce the input to the
handful of forms its lines take and count them: it is what tells you whether the
puzzle is well-posed, and what tells you which parser to write, before any code
exists.

```sh
wc -l -c inputs/dayNN.txt

# A list of numbers (day 1): every line is a number, and the frequency
# distribution says whether "three most" is unambiguous at all.
LC_ALL=C grep -c -v '^[0-9]*[[:space:]]*$' inputs/dayNN.txt   # want 0
sort -n inputs/dayNN.txt | uniq -c | awk '{print $1}' | sort -n | uniq -c

# Structured lines (day 11): replace every number with N, count the rest.
sed -E 's/-?[0-9]+/N/g' inputs/dayNN.txt | sort | uniq -c
```

Reach for the second by default. On day 11 it returned six shapes and showed that
53 lines put a *negative* constant on the left of `X - acc` — a parser written
from the puzzle text alone would have missed that until the answer was wrong.

Day 1, 2026's distribution, for the record: exactly one ID at the top count and
two at the second, two at the bottom count and one at the next — which is what
makes "three most" and "three least" unambiguous. If a boundary were tied, the
puzzle would be ill-posed and the user needs to know before solving it.

**Success criteria**: `inputs/dayNN.txt` exists, `make inputs` lists it, and
`git status` shows no change under `inputs/`.

### 2. Solve part 1 in Rust

Create `rust/src/days/dayNN.rs` with `pub fn part1(input: &[u8]) -> Answer`
(`Answer::Number(x)`, or `Answer::Coords(x, y)` for a day that answers with a
position), add
`pub mod dayNN;` and one entry to `DAYS` in `rust/src/days/mod.rs`.

**Part 2 usually does not exist yet.** The site only shows part 2 once part 1 has
been submitted and accepted, so a day is solved in two halves: part 1 in Rust,
part 1 in the four yardsticks (step 4), commit, user submits, and then part 2
starts again at Rust. Register the day now with `part2: None` — the binary prints
`part 2: —` until it is filled in, and every yardstick prints the same line.

Conventions that have been earning their keep:

- Parse over `&[u8]` with a hand-written state machine. No `split` into `Vec<&str>`,
  no regex, no `collect` in a solve.
- Tests live in the same file under `#[cfg(test)] mod tests`; include the puzzle's
  worked example (`--check` in every other language uses the same numbers).
- Get the star, commit, *then* tune. An optimisation without a before/after `make
  bench` pair is a guess.

```sh
make test          # cargo test plus every yardstick's self-check
make day N=7       # one day
make bench         # per part, in process
```

**Success criteria**: `cargo test` green, `make day N=x` prints a plausible answer,
and `make bench` reports microseconds rather than milliseconds.

### 3. Verify independently before the user submits

Do not send a number to the site because the program printed it. Re-derive it in a
**different tool, with a different structure**, printing only the aggregate that
is the answer — never the raw rows, which is how an input ends up in the
transcript.

- Counting days (day 1): let `sort` and `uniq` count, print the product.

  ```sh
  sort -n inputs/day01.txt | uniq -c | sort -rn | head -3 \
    | awk '{printf "count %d\n", $1; p = (p==0 ? $2+0 : p*($2+0))} END {printf "product %d\n", p}'
  ```

- Simulation days (day 11): a throwaway Python program with `re.fullmatch` per
  line and its own interpreter loop, printing the final accumulator *and* how
  many instructions it ran. The count is the point — it proves the second parser
  saw every line rather than skipping the ones it did not understand.

The shape of the check is always the same: no shared code with the solve, no
cleverness, and one number at the end.

**Success criteria**: the independent tool produces the same number as Rust. If
they disagree, the bug is in the Rust version and the site is not the place to
find out.

### 4. The other four languages, in this order: C, Go, Python, TypeScript/Bun

One file per day per language — `c/dayNN.c`, `go/dayNN/main.go`, `python/dayNN.py`,
`ts/dayNN.ts`. Nothing else needs touching: the `Makefile` has one pattern rule per
language and picks a new day up from `YDAYS` at the top (add the number there).
`make c N=2` runs one day in one language; `make c` runs them all.

Go keeps one package per day inside one module, so each day has its own `main` and
`make go` builds `go/dayNN` into `target/go/dayNN`.

Each implementation must:

- print the **same line** as the Rust binary: `day NN  part 1: X  part 2: Y`
- support `--check` (puzzle example → expects `ok`), `--bench` (best of 200, in
  process) and `--help`
- be written the way that language would be written, not as Rust with different
  punctuation

**Success criteria**: `make test` green — five self-checks and the Rust suite —
and `make agree` reporting `agree` for the day. `make agree` diffs the five output
lines themselves; do not settle for reading five lines and deciding they match.

### 5. Measure, and only then decide whether to optimise

```sh
make compare   # whole process, best of 20, all five
make inner     # in process, best of 200, per part
make results   # appends to results/timings.csv
```

**Success criteria**: new rows in `results/timings.csv`; if the story changed,
`results/README.md` updated with the number *and* its caveat in the same commit.

### 6. Record the answer

Add a row to `results/ANSWERS.md` and `results/answers.csv`, and update the day
table in `README.md`. `AGENTS.md` wants all three in the same commit as the code.
`pending` until the site accepts, then flip to `accepted`. A rejected answer stays
in the table.

**Success criteria**: both answer files carry the day/part, and the status matches
what the site actually said.

### 7. Commit and push

Conventional commit, straight to `main`, with the *why* in the body and real
measurements in it.

```sh
git add -A && git commit -m "feat(dayNN): <what>" && git push origin main
```

**Success criteria**: `git status` clean, `git log --oneline -1` shows the day,
push accepted.

## Per-language cheat sheet

| | The idiom that makes it "that language" | The trap |
|---|---|---|
| **Rust** | `impl Iterator + '_` for a walk; `sort_unstable`; `Option<fn>` for an unsolved part | Function pointers in `DAYS` must match `fn(&[u8]) -> Answer` exactly |
| **C** | counting array in BSS, `static inline`, `unsigned` everywhere | `printf` placeholders must match the type (`%llu` for `unsigned long long`); clear only the range you used, not 4 MB |
| **Go** | `slices.Sort`, `bool` flag instead of overloading, `if err != nil` | a byte-range loop with bounds checks costs ~1.3 ns/byte; Go's generic sort is ~2.6× Rust's |
| **Python** | `Counter(bytes.split())` — let C do the looping | never loop in Python over characters; `most_common()[-3:]` needs the full sort |
| **TypeScript** | `Map`, spread, numeric sort comparator; run by **Bun** | `.sort()` without a comparator is lexicographic; `??` not `||`; `Map` not `{}` |

## Traps this repository has already paid for

- Node's TypeScript support costs a flat **~21 ms** per run (the transformer load).
  Node was dropped on 2026-12-02; TypeScript means Bun.
- Bun 1.3.14 (Zig) vs 1.4.2 (Rust) differ in *module load* (13.5 ms → 4.1 ms), not
  in JavaScript speed — JavaScriptCore is C++ in both and was not touched.
- Tie-breaks must be identical in every implementation, or `make test` passes for
  the wrong reason. Walk ascending by ID and require a candidate to *strictly*
  beat the worst of the three.
- Two process measurements subtracted from each other cannot resolve differences
  under ~100 µs. Use `make inner` for anything that small.
- **`clock_gettime(CLOCK_MONOTONIC)` on macOS ticks in whole microseconds**, so a
  single timed solve under ~1 µs reads 0 ns and "best of 200" reports 0. The C
  bench times a batch of solves per measurement and divides (`c/day02.c`); a C
  `--bench` that prints 0 ns is this, not a fast program. Rust's `Instant` and
  Go's `time.Now` are not rounded, which is why only the C bench batches.
- **Every `--bench` must time the same span.** On day 11, Python and TypeScript
  timed only the instruction loop while Rust, C and Go timed parse plus loop, and
  the table claimed TypeScript was twice Rust's speed when it was eight times
  slower. Parse inside the measurement in all five, or in none of them.
- A C bench function that only *reads* globals will be hoisted out of the timing
  loop by clang. Write the result to a `volatile` sink or the measurement is of
  nothing — `c/day02.c` says so at the line.
