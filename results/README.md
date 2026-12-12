# Measured numbers

Every number here came from a command in this repository, on the machine below.
Nothing is estimated and nothing is remembered from a scrollback.

Yardsticks now exist for **every** day, in all four other languages, because
reading the same puzzle five ways is the lesson. So this file is about day 1
(where the runtime questions were asked and answered), day 2 (where the clock was
too coarse to see the work), day 3 (the first puzzle big enough to separate the
languages), day 4 (the first day where the algorithm changed *inside* the puzzle,
and where a `switch` was measured to be worth 85 µs), day 5 (C's `qsort` and
`calloc` priced against plain C, then a part 2 big enough — 238 µs of Rust — that
three of the five languages stop hiding inside their start-up), day 6 (the first
answer that is not a number, and the first day C beats Rust on the allocator rather
than on the algorithm) day 7 (the first day whose two parts need different
algorithms — a fixed point, then a linear system — and the first day where a solve
is milliseconds in every language, by nature rather than by accident) and day 9
(the first day that needs a search, and the first where a language-specific bug —
a Go slice sharing an array, a TypeScript bit running out — hid in only one of the
five) day 10 (the first day whose two parts are different problems: an
assignment, then a shortest common word), day 11 (the first day whose part 2 is
an inversion, and the first where inverting costs a thousand times running) and
day 12 (the first day whose map is too large to build: 6.1 × 10^12 pixels on a side,
answered by composing four-doorway summaries up from the rooms), and then the month
in total.

`timings.csv` is the log: one row per measurement, append-only, so December can be
read backwards. This file explains what the columns mean and what the numbers do
and do not prove.

```sh
make results     # append this run to timings.csv, every day, every language
make compare     # the same runs, printed instead of recorded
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
| TypeScript | Bun 1.4.2, running `ts/dayNN.ts` directly (transpiler is in the binary) |

## Columns

| Column | Meaning |
|---|---|
| `date` | when the row was recorded |
| `machine` | `sysctl machdep.cpu.brand_string`, so a row from another box is obvious |
| `language` | `rust`, `c`, `go`, `python` or `ts` (Bun; before 2026-12-02, Node) |
| `scope` | `process`: the whole program solving **one** day (`day` says which). `startup`: the same program doing nothing. `solve`: in process, input in memory, no start-up, no I/O |
| `day` | which puzzle; `0` for a `startup` row |
| `best_us` | fastest of 20 runs, microseconds |
| `median_us` | middle of 20 runs, microseconds |

`best` and `median` are both kept because they disagree: the median includes every
interruption, the best is what the code costs when nothing else is happening.
Optimising shows up in `best` first.

## What one run costs, day 1 to day 6

Best of 20, whole process, one day per row. Days 1 to 5 on 2026-12-05, day 6 and
a fresh start-up row on 2026-12-06 with the machine at load average 5 to 8 — see
[Noise](#noise). The start-up column stays the 2026-12-05 one so that it belongs
to the same session as the days beside it.

| Language | Day 1 | Day 2 | Day 3 | Day 4 | Day 5 | Day 6 | Start-up |
|---|---:|---:|---:|---:|---:|---:|---:|
| C | 1 858.9 µs | 1 882.9 µs | 6 306.8 µs | 2 299.9 µs | 2 284.7 µs | 2 056.4 µs | 1 910.5 µs |
| Rust | 2 535.2 µs | 2 284.7 µs | 6 591.7 µs | 2 524.8 µs | 2 450.5 µs | 2 497.6 µs | 2 234.3 µs |
| Go | 2 844.5 µs | 2 583.6 µs | 6 992.9 µs | 3 227.2 µs | 3 918.2 µs | 2 962.5 µs | 2 583.0 µs |
| TypeScript (Bun) | 8 221.9 µs | 8 105.8 µs | 25 188.3 µs | 10 258.5 µs | 12 223.1 µs | 12 162.6 µs | 4 029.7 µs |
| Python | 12 748.9 µs | 11 428.2 µs | 166 597.2 µs | 26 535.9 µs | 26 974.1 µs | 18 146.3 µs | 10 607.7 µs |

Read this table for the runtimes, not the puzzles:

- **A single-day process number is start-up to within its own noise.** Rust day 1
  is 2 535 µs and Rust `--help` is 2 234 µs, while Rust day 5 — 240 µs of search —
  is 2 450 µs. The day with a sort and a `Vec<u64>` is not measurably slower than
  the day with two table walks, and the day with two breadth-first searches is not
  measurably slower than arriving and doing nothing. Which is the point: 240 µs
  inside 2.2 ms of arriving is not a signal.
- **Nothing here is a comparison of languages' arithmetic.** For that, the next
  section, which takes start-up out.
- **Day 3 is the first day a process number can see.** Rust day 3 is 6 484 µs
  against 2 308 µs of start-up: 4.2 ms of actual work, twice what arriving costs.
  For the first time in this repository the solve is the bigger half of the
  process, which is also why day 3 is the first day the languages separate here
  at all. Python is the exception and has been since day 1: 2.4 ms of solving
  against 10.6 ms of interpreter start-up is already visible, and on day 3 it is
  156 ms against 10.7 ms.
- **Day 4 is under the start-up line again.** Rust day 4 is 2 571 µs against
  2 308 µs of `--help`: 0.26 ms of solving inside 2.3 ms of arriving. Only Python
  separates from its own floor (27.3 ms against 10.7 ms), because only Python does
  the period search at interpreter speed.
- **Day 5 is two puzzles of different size in one day.** Part 1 is 2 µs in Rust
  and 30 µs in Python; part 2 walks 9 220 values and presses 83 000 buttons, which
  is 238 µs in Rust and 10.9 ms in Python. So Rust and C are still inside their own
  start-up noise on day 5 while Go (3 918 µs against 2 583), Bun (12 223 against
  4 030) and Python (26 974 against 10 608) are clearly not. That the *same file*
  is under the line on part 1 and over it on part 2 is the cleanest illustration of
  what the line means.
- Rows for one day only, so `day` in the CSV means what it says. Earlier runs
  recorded `aoc2026 all` as day 1; those rows are left as they were, and every row
  from 2026-12-02 on is one day per process.

Note that `make compare` has no averaging across days: five processes, per day.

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

Best of 200, the puzzle alone. Day 1 each part does its own parse; day 2 is one
pass over the bytes.

| Language | Day 1 part 1 | Day 1 part 2 | Day 2 part 1 | Day 2 part 2 | Day 3 part 1 | Day 3 part 2 | Day 4 part 1 | Day 4 part 2 | Day 5 part 1 | Day 5 part 2 | Day 6 part 1 | Day 6 part 2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| C | 4.0 µs | 4.0 µs | 0.34 µs | 3.45 µs | 705 µs | 3.43 ms | 113.7 µs | 94.0 µs | 3.3 µs | 250.6 µs | 60.5 µs | 51.9 µ |
| Rust | 18.3 µs | 17.5 µs | 0.50 µs | 3.46 µs | 742 µs | 3.22 ms | 122.6 µs | 121.0 µs | 2.2 µs | 238.3 µs | 69.7 µs | 67.0 µ |
| Go | 55.2 µs | 35.7 µs | 0.75 µs | 5.50 µs | 851 µs | 3.17 ms | 146.7 µs | 328.6 µs | 4.4 µs | 1.19 ms | 85.0 µs | 84.9 µ |
| TypeScript (Bun) | 95.1 µs | 89.9 µs | 13.2 µs | 16.7 µs | 3.0 ms | 7.8 ms | 0.45 ms | 0.40 ms | 26.0 µs | 1.81 ms | 752 µs | 717 µ |
| Python | 148.7 µs | 153.4 µs | 42.5 µs | 145.1 µs | 39.3 ms | 114.5 ms | 7.2 ms | 8.6 ms | 30.1 µs | 10.9 ms | 2.04 ms | 2.00 m |

Day 3's, day 4's, day 5's and day 6's Python and Bun rows are **best of 20**: a
solve is tens of milliseconds and 200 of them is a minute of waiting for the same
answer. The other rows are best of 200. Day 6's whole row was measured with the machine
at load average 5 to 8; see [Noise](#noise).

**Only day 1's C row uses a different algorithm** — a counting array instead of a
sort — and it is the fastest row because of it. Rust, Go, Python and TypeScript all
sort on day 1. So that C number is not a language result, and it is the standing
reminder that the cheapest optimisation is the data structure, not the compiler.

Day 2 is the same two walks in all five, so those columns are a fairer comparison,
and they say something different: **C is 1.5× Rust on part 1 (0.36 against
0.54 µs), and Go is within 50 % of Rust at 0.79 µs.** 947 bytes, two table loads
each, no parsing to speak of. The gap between C and Rust is 180 ns of codegen that
was not chased down; a `& 7` mask on the table indices to let LLVM drop the bounds
checks changed nothing when it was measured (541 ns against 500 ns, both inside the
noise). It is recorded as an observation, not an explanation — and at half a
microsecond, it cannot matter to a one-second budget either way.

**Part 2 costs about six times part 1 in every compiled language** (3.45 µs in C
against 0.36) and Rust at 3.71 µs is again within noise of C. The work is
different: a counting pass, then 947 hops of a *data-dependent* backwards scan over
six counters. A branch that depends on the input data is what a CPU cannot predict,
and both parts of that show up here rather than in the size of the loop.

**The day 2 part 1 numbers moved slightly when the bench grew a part 2**: 0.54 µs
against 0.50 before, 0.36 against 0.34, Go 0.79 against 0.54. The bench now calls
its subject through a function pointer so one loop can time both parts, which stops
each function being inlined into the timing loop. Same measurement shape as day 1's
C `--bench` has always had, and it is why Go's part 1 shifted most: an indirect
call per solve is a bigger share of 0.5 µs than of 4 µs.

### Day 3: the first day big enough to see the languages

The map is 141 × 141, so part 1 tests about 934 000 corner sets and part 2 tries
every pair of its 1 340 trees — 897 000 pairs — as a side of a square.

| In process | Part 1 | Part 2 | Part 2 ÷ Part 1 |
|---|---:|---:|---:|
| C | 705 µs | 3.43 ms | 4.9× |
| Rust | 742 µs | 3.22 ms | 4.3× |
| Go | 851 µs | 3.17 ms | 3.7× |
| TypeScript (Bun) | 3.0 ms | 7.8 ms | 2.6× |
| Python | 39.3 ms | 114.5 ms | 2.9× |

Two things worth saying out loud, because they are not the usual shape:

- **Part 2 puts the three compiled languages within 8 % of each other** — Go
  3.17 ms, Rust 3.22 ms, C 3.43 ms — while part 1 spreads them from 705 µs to
  851 µs. Part 2 touches four corners per pair, in an order that jumps around a
  141 × 141 grid: the cost is cache misses and unpredictable branches, and no
  compiler removes those. Part 1 is a linear index walk, which is where codegen
  shows up.
- **Bun is 4× Rust on part 1 and only 2.4× on part 2.** A JIT'd integer loop with
  a `Set` lookup per corner is exactly what JavaScriptCore is good at; the random
  access pattern of part 2 is what C is not much better at than it. Python is 53×
  and 36× — a fixed, high per-operation cost, which is why its part 2 is only
  2.9× its part 1 while C's is 4.9×.

**All five use the same algorithm, and day 3's only structural difference is what
"is there a tree here" costs:** a byte compare in C, Rust and Go, a
`Set<number>` of `y * width + x` in Bun, and a `set` of `(x, y)` tuples in Python.
No language gets a different search here, unlike day 1's C.

The other trade-off is in the algorithm itself. Part 2 counts every square four
times — once per side — and divides by four at the end, instead of deduplicating
into a set. Four cheap tests beat one allocation per square, and it keeps the
corner ordering out of the code entirely. That is a measured choice, not a law:
for a map with millions of squares, a discarding set might win.

### Day 4: two searches in one day, and a switch worth 85 µs

The printer repeats its instruction list, so a list of length `L` prints
`barcode[i] = instructions[i % L]`. That makes `L` possible exactly when the known
colors in each of the `L` residue classes agree, and `?` agrees with anything — so
the puzzle is a search for the smallest `L`, and everything here is a way of
testing `L` cheaply.

Part 1 is 4 006 barcodes of two to eight bytes, so the direct test is the whole
story: walk the bytes, count one bit per color into a mask per residue class, and
reject `L` the moment a class holds two different bits. Part 2 has other plans. The
document is one 20 000-byte barcode with a miscommunication on top. The direct test
is `O(n)` per period and the answer is 1 738, so that way is 35 million byte
compares to find it — and 400 million, the full `n²`, for any input whose answer is
its own length.

The escape is that two positions share a residue class exactly when their distance
is a multiple of `L`. So `L` is impossible as soon as *any* pair of known,
different colors sits a multiple of `L` apart, and the search can ask "does
distance `d` conflict?" for the specific `d`s each period needs. A period is
usually killed by its own distance or its first multiple, so most questions are
answered within a few bytes and the interesting ones are memoised. Same answer,
`n log n` questions instead of `n²` comparisons.

| In process | Part 1 | Part 2 | Part 2 ÷ Part 1 |
|---|---:|---:|---:|
| C | 113.7 µs | 94.0 µs | 0.8× |
| Rust | 122.6 µs | 121.0 µs | 1.0× |
| Go | 146.7 µs | 328.6 µs | 2.2× |
| TypeScript (Bun) | 0.45 ms | 0.40 ms | 0.9× |
| Python | 7.2 ms | 8.6 ms | 1.2× |

Part 2 is *not* the bigger half of the day in four of the five languages, which is
the first time that has happened: doubling the input and changing the algorithm
cost about as much as part 1 cost in the first place. The exception is Go, at 2.2×.

**The switch was the most expensive line in the day.** The first version mapped a
color byte with a six-arm `switch` in C, Go and Rust (Python used a `dict`, Bun an
array, from the start). Four C variants, same input, same clock, best of 200:

| C part 1 | Time |
|---|---:|
| six-arm `switch` (as first written) | 199.1 µs |
| `memset` replaced by a clearing loop | 202.3 µs |
| masks in a static buffer, no `calloc` | 212.4 µs |
| a 256-byte table indexed by the byte | 114.9 µs |

The first three are one number: neither the allocator nor `memset` was the cost,
and the `switch` — a chain of compares on a byte the CPU has not seen yet, which it
cannot predict — was. The same change took Rust from 152.5 µs to 120.0 µs and Go
from 248.2 µs to 145.6 µs. The table is 256 bytes of `.rodata` for 30–100 µs a
solve, and it now exists in all five implementations.

**Go's part 2 is 3.5× C's, and the obvious explanation is wrong.** The inner loop
reads `bar[i]` and `bar[i + distance]`, two bounds checks; rewriting it as two
slice views with `range` measured 324, 328 and 331 µs before and 317, 319 and 327
after — one number, not two. So the gap is not the second bounds check, and it was
left as an observation rather than a guess. This is the first day since day 2 where
two compiled languages differ by more than 2× on the same algorithm.

**Bun is 4.0× C on part 1 and 4.3× on part 2 — the same gap as day 3's 4.3×**,
which is the useful thing to notice: four milliseconds of runtime and a JIT do not
care whether the work is a grid search or a byte mask. **Python is 63× C on part 1
and 91× on part 2**, its widest gap yet (day 3 was 55×), because 20 000 bytes of
small integers in a `for` loop is the shape Python is worst at and there is nothing
in this puzzle for it to hand to C.

What does help Python is the idiom: part 2's conflict test is
`any(a and b and a != b for a, b in zip(bar, bar[distance:]))` — `zip` pairs the
barcode with itself shifted, `any` stops at the first disagreement — which is why
Python's part 2 is only 1.2× its part 1 while Go's is 2.2×. The whole rule stays in
one expression, and the per-element cost inside `zip` is still a Python call, which
is the 91×.

### Day 5: two library habits, priced

Day 5 is two searches of very different size. Part 1 is three rounds of
breadth-first search: 9 buttons name at most 9 values after one press, 81 after
two, 729 after three, and each round sorts and dedupes its own list before the next
round walks it. Rust writes that as two `Vec`s and a `sort_unstable`, and it costs
2.2 µs. C has to decide how to spell the same thing, and two decisions were
measured:

| C, part 1 | best of 200 |
|---|---:|
| `calloc` three buffers per solve, `qsort` | 7 435 ns |
| static buffers, `qsort` | 4 465 ns |
| static buffers, written-out insertion sort | 3 040 ns |

Both are the same algorithm. The allocator is a third of the time because it is
three 50 KB `calloc`s per solve to hold at most 820 values; the static arrays are
in BSS and cost nothing. `qsort` is another third because its comparator is behind
a function pointer: `compare_u64` is a real call per comparison, on arrays of a few
hundred. Rust's `sort_unstable` is a monomorphised insertion sort at this size and
has neither problem, which is the whole of why the Rust row beats the C row here
and does not on any other day: **C was not made slow, it was made to write out what
Rust gets from the compiler.**

Go lands at 4.4 µs for the same reason day 4's Go did: `slices.Sort` on `uint64`
is generic, and the generic sort is 2.6× Rust's. Python's 30.1 µs and Bun's 26.0 µs
are one set comprehension and one `Set` fill — at 30 µs, the per-element cost of a
Python call is already the whole measurement, and it is still 300× under the
budget.

#### Part 2: 83 000 presses, and one language choice that shows

Part 2 presses until nothing new turns up. The screen holds at most four digits, so
the graph has 10 000 nodes and the input reaches 9 220 of them; 9 buttons over 9 220
values is 83 000 presses, and each press is the same six functions part 1 uses. Rust
does it in 238 µs with one flag per value, and C in 251 µs with the same shape — the
first day where a part is big enough that two compiled languages agree to 5 % and it
is worth asking why anyone else differs:

| Day 5 part 2 | best | × Rust |
|---|---:|---:|
| Rust, arithmetic digits, `[bool; 10 000]` | 238 µs | 1.0× |
| C, arithmetic digits, static flag array | 251 µs | 1.1× |
| Go, `strings.ReplaceAll` + `FormatUint(v, 8)` | 1 193 µs | 5.0× |
| Go, the same file with arithmetic digits | 647 µs | 2.7× |
| TypeScript (Bun), `split`/`join` + `toString(8)` | 1 811 µs | 7.6× |
| Python, `str.replace` + `format(v, "o")` | 10 882 µs | 46× |

**The Go row is a measurement of `strconv`, not of Go.** Rewriting digits by
converting to text and back — `strconv.FormatUint(v, 10)`, `strings.ReplaceAll`,
`strconv.ParseUint` — costs 546 µs of the 1 193, which is 1.8× the whole solve. The
committed file keeps the text version because that is how the language reads, and
because a yardstick whose job is to be compared should show the idiom it is written
in; the arithmetic version is ten lines and the number above. What is *not* the
strings is the remaining 647 µs against C's 251: a `[]uint64` queue that grows by
`append`, a closure call per press, and `make([]bool, 10000)` per solve.

Bun's 1.81 ms is the same text handling without a `strconv` in sight: 83 000
`String`/`split`/`join` allocations, which is the shape JavaScript is slowest at and
still 550× under the one-second budget. Python's 10.9 ms is 83 000 dict-free set
lookups and 83 000 string allocations, and it is within 3 ms of *four* days of
Python start-up — the reason a Python yardstick was never going to be judged on the
process clock.

### Day 6: the first answer that is not a number

Day 6 is the first day whose answer is a position, `33,51`, and that is the only
structural thing about it. Every day up to day 5 could return a `u64`; this one
cannot, so `rust/src/days/mod.rs` grew

```rust
pub enum Answer {
    Number(u64),
    Coords(i64, i64),
}
```

and the registry's `fn(&[u8]) -> u64` became `fn(&[u8]) -> Answer`. `AGENTS.md`
asked for exactly that: change the day signature deliberately once, rather than
let `String` or a packed number leak into every day and every yardstick. Printing
did not change — `Answer` implements `Display`, so `main.rs` still writes one
`{}` — and days 1 to 5 only wrap their final expression in `Answer::Number`.

The algorithm is the same in all five: the wiring is an undirected graph that is a
square grid, only its four corners touch exactly two lights, so two breadth-first
searches from a corner give every light a `(row, column)` — distance from one
corner is `row + column`, distance from the corner beside it is
`row + (m - column)`. Part 2 then tries the eight ways to turn a square (four
rotations, four reflections) plus a shift, and exactly one of them puts lights 1,
2 and 3 on the coordinates the puzzle pins. There is no drawing anywhere, and the
whole 41×41 board is 1 681 lights and 3 280 wires.

The part that is a language result:

| | part 1 | part 2 |
|---|---:|---:|
| C | 60 450 ns | 51 850 ns |
| Rust | 69 710 ns | 66 960 ns |
| Go | 84 959 ns | 84 917 ns |

C is ahead of Rust by about 15 µs, and unlike day 1 that is **not** a data
structure — both use the same counting-sort adjacency list and the same two
searches. It is the allocator. A Rust solve builds roughly 110 KB of `Vec`s per
call (wire pairs, offsets, cursor, edges, two distance maps, the queue, the
coordinates) and every one is allocated and zeroed; C's buffers are `static` BSS,
handed over already zeroed by the OS, and cost nothing per solve. Day 5's C notes
priced the same effect from the other side: three `calloc`s per solve cost 3 µs
where static buffers cost nothing.

That gap was **left alone on purpose**. 2 × 70 µs is 0.14 ms of the 1 000 ms
budget, so nothing is short; and the machine was at load average 5 to 8 when this
was measured, which cannot resolve 15 µs anyway. If it ever needs chasing, the
first move is to parse the wire pairs straight into the adjacency arrays (two
passes over 21 KB) and skip the 26 KB intermediate.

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

### The C bench measures a batch, and the reason is the clock

`clock_gettime(CLOCK_MONOTONIC)` on this macOS ticks in **whole microseconds**:
100 000 back-to-back pairs read a min non-zero delta of 1 000 ns and 96 676 zeros.
Day 2 is one solve per 340 ns, so timing a single solve reads 0 ns more often than
not, and the first version of `c/day02.c --bench` reported `best 0 ns per solve` —
the best of two hundred measurements, all of them the clock refusing to see the
work. It now times a batch of 200 solves per measurement and divides.

Rust's `Instant` and Go's `time.Now` read the same `mach_absolute_time` without the
rounding, so their numbers need no batching to be meaningful at this size. That is
why the C row is a batch and the others are not — different resolution, not a
different measurement.

## Runtime study: Node, Bun, and the price of `.ts`

Measured 2026-12-01, after the question "would plain JavaScript be faster, and
what about Bun?" was asked. Same clock, same rule, same algorithm.

**Outcome: the repository now runs TypeScript on Bun.** Node and the `.js` twin
were removed on 2026-12-02, so `ts` rows dated 2026-12-01 are Node and everything
after is Bun. The twin still exists in git history (`git log -- ts/day01.js`) for
anyone who wants to re-run the Node comparison. This section is kept as the record
of why the switch happened.

| What runs | Whole process | Runtime floor | Loading the program |
|---|---:|---:|---:|
| `node ts/day01.ts` | 57 690 µs | 30 776 µs | ~26 900 µs |
| `node ts/day01.js` | 33 617 µs | 30 776 µs | ~2 800 µs |
| `bun ts/day01.ts` (1.4.2, Rust) | 8 035 µs | 3 976 µs | ~4 100 µs |
| `bun ts/day01.js` (1.4.2, Rust) | 8 023 µs | 3 976 µs | ~4 000 µs |
| `bun ts/day01.ts` (1.3.14, **Zig**) | 17 742 µs | 4 192 µs | ~13 500 µs |

`Runtime floor` is `node -e ''` / `bun -e ''`: the runtime starting and exiting with
no modules at all.

### Plain JavaScript on Node: yes, 24 ms faster

Deleting the type annotations takes Node from 57.7 ms to 33.6 ms. The reason is not
your code: a two-line probe module measures `tiny.ts` at 54.3 ms and `tiny.js` at
33.3 ms. **Node pays a flat ~21 ms to load its TypeScript transformer**, on every
run, whatever the file contains. TypeScript on Node is a runtime feature with a
start-up tax, and the tax is the whole difference.

In process, the same two programs are identical — 182.0 µs and 182.6 µs per part.
Which is the point: types are erased. They cost nothing to *run*, and ~21 ms to
*load*.

### Bun: 8 ms, which beats Node's empty start-up

Bun runs the `.ts` file directly in 8.0 ms. Node needs 30.8 ms to start and do
nothing at all. Bun's transpiler is inside the binary, so TypeScript costs it
nothing measurable: 8 035 µs for the `.ts` file against 8 023 µs for the `.js` one.

### Zig-era Bun against Rust-era Bun

Bun 1.4.0 (2026-08-20) was the first release rewritten in Rust; 1.3.14 was the last
Zig one. Both were measured on this machine, the old binary fetched from
`github.com/oven-sh/bun/releases/download/bun-v1.3.14/bun-darwin-aarch64.zip` into
`/tmp` and never installed.

| | 1.3.14 (Zig) | 1.4.2 (Rust) |
|---|---:|---:|
| Runtime floor (`-e ''`) | 4 192 µs | 3 976 µs |
| Whole process, `.ts` | 17 742 µs | 8 035 µs |
| Loading the `.ts` module | ~13 500 µs | ~4 100 µs |
| In process, per part | 114.5 µs | 92.0 µs |

Read this as version-to-version, not as Rust beating Zig. **JavaScriptCore — the
engine that runs the JavaScript — is C++ in both releases and was not touched.**
The start-up floor is the same within noise; what changed by 3.3× is loading a
TypeScript module, plus a ~20 % change in the puzzle loop that is not explained
here and was not chased down. Bun's own account attributes the wins to hot-path
work in the transpiler, cross-language LTO and the port generally — and discloses
19 known semantic regressions introduced by a mechanical 535 496-line port.

The honest summary: the runtime's implementation language changed, your
JavaScript's speed mostly did not, and the code *around* the engine got a lot
faster at getting out of bed.

## uv, and what a Python *build* is worth

Asked on 2026-12-02: would using `uv` for Python make it any faster? Two separate
questions, and they answer in opposite directions. Measured on the same clock as
everything else (whole process: `tools/wall.py`, best of 20; in process: the
script's own `--bench`, best of 200).

**uv as a launcher: no, by a wide margin.** `uv run` is a resolver, a syncer and a
wrapper around the same interpreter:

| Command | Whole process |
|---|---:|
| `python3 -c pass` (Miniforge, direct) | 10 381 µs |
| `uv run --no-project --no-sync -p python3 -- python -c pass` | 43 256 µs |
| `uv --version` (uv's own floor) | 6 164 µs |

`uv run python python/day02.py` takes **44 399 µs** against **11 218 µs** for
`python3 python/day02.py`. Four times slower, and most of the 33 ms is uv itself
resolving and setting up an environment that this repository does not need.

**The interpreter uv *ships* is another matter: 1.4× to 1.8× faster in process.**
uv's managed CPythons are python-build-standalone builds, and the build flags
differ from Miniforge's:

| | Miniforge 3.13.13 | uv-managed 3.13.12 |
|---|---|---|
| optimisation | `-O2` | `-O3` |
| PGO | **no** (`--enable-optimizations` absent) | **yes** (`PROFILE_TASK=-m test --pgo`) |
| LTO | `--with-lto=full` | `--with-lto` |
| allocator | system | `--with-mimalloc` |
| linking | `--disable-shared` | `--enable-shared` |

What that is worth on this machine:

| | Miniforge 3.13.13 | uv-managed 3.13.12 |
|---|---:|---:|
| start-up floor (`-c pass`) | 11.4–12.6 ms | 12.8–13.9 ms |
| whole day 2 | 12.5–13.2 ms | 14.1–14.7 ms |
| day 1 part 1, in process | 166.1 µs | 143.4 µs |
| day 2 part 1, in process | 45.2 µs | 24.5 µs |
| day 2 part 2, in process | 152.0 µs | 97.2 µs |

And on benchmarks that are not this repository, same two binaries: an empty loop
of 10 000 000 iterations 146.8 → 105.9 ms, a million dict lookups 44.7 → 25.8 ms,
`sum(i for i in range(10**6))` 31.3 → 21.5 ms. Three independent shapes, same
direction, so it is the interpreter build and not our code.

**Which is why the two answers disagree.** In process, the PGO build is roughly
1.8× the speed of what this repository measures with. Whole process, it is 1.5 ms
*slower*, because it is a shared-library build and the 0.2 ms of puzzle is not what
a Python process is made of. The one-second rule cares only about the second
number, so **the repository keeps `python3` on the PATH** — Miniforge — and this
section exists so the in-process Python row can be read as "Miniforge's `-O2`
build", not "Python".

The honest consequence: day 2 part 1 at 45.2 µs would be 24.5 µs on a PGO build,
which puts Python within 2× of TypeScript on that puzzle instead of 3×. The table
says Miniforge because that is what `make python` runs, and changing it would mean
the yardstick depends on a downloaded interpreter rather than the one the machine
has. `uv python uninstall 3.13` removes the comparison build.

### Day 10: an assignment, then a shortest common word

Part 1 is the assignment problem: every robot needs its own shelter, instructions
move one robot one step, and moving them one at a time means a robot-to-shelter
pair costs its plain BFS distance. The only choice is the pairing, and a subset DP
over shelters (`best[mask]` = cheapest way to fill `mask` with the first
`popcount(mask)` robots) solves each region exactly. On this input it is 23.6 µs
in C, 40.6 µs in Rust, 196 µs in Go and Bun, and 2.89 ms in Python.

Part 2 is broadcast mode: one direction for every robot, and a blocked robot
waits. The crystals split each region into components, each with exactly one robot
and one shelter, so a component is a deterministic automaton over that robot's
cell. The answer is the shortest word that leaves every automaton on its shelter:
A* through their product, with the largest remaining one-robot distance as the
heuristic. The second region's product is 17^12 = 5.8·10^14 states; the heuristic
turns it into 59 799 popped nodes and the answer 28. The remaining regions pop
4 259 (27), 18 528 (35), 22 355 (72) and 132 413 (469).

That makes day 10 the heaviest day of the month so far, and the first where a
whole process is tens of milliseconds in the compiled languages:

| Language | Part 1 (in process) | Part 2 (in process) | Whole process | Start-up |
|---|---:|---:|---:|---:|
| C | 23.6 µs | 45 174.0 µs | 51 462.9 µs | 1 912.2 µs |
| Rust | 40.6 µs | 48 830.0 µs | 52 756.9 µs | 2 308.3 µs |
| Go | 196 µs | 87 238.9 µs | 89 571.2 µs | 2 727.0 µs |
| TypeScript (Bun) | 196 µs | 412 316.7 µs | 437 112.5 µs | 4 030.9 µs |
| Python | 2 890.0 µs | 1 192 809.2 µs | 1 213 675.3 µs | 10 564.7 µs |

Rust is behind C on part 2 for a reason worth naming: its visited table is
`HashMap<u64, u32>` with SipHash, while C uses open addressing with a mix, so at
135 000 states the hash cost is visible. It was not chased, because the whole
year is 61 ms against the one-second budget. Python's part 2 is the interpreter
doing the same 135 000-state search one bytecode at a time; Bun's is the same
algorithm with `bigint` keys, which is why it is closer to Python than to Go here
even though its part 1 beats Go's.

The answer was verified independently of the program that produced it: every A*
word was replayed against the original grids and finished with all robots on an
`S`; the four smaller regions were re-solved by uninformed BFS (9.4 s of Python
for the five-maze region, same answer); and an iterative-deepening search proved
that the twelve-maze region has no word of length 27 and found one of length 28.

### Day 11: inverting a program costs a thousand times running it

Part 1 is 187 lines of straight-line code with no jumps, so solving it is one
pass over an array of instructions: 5.2 µs in Rust and 3.9 µs in C, nearly all of
it the parse, because the run itself is about 0.2 µs. Part 2 asks for *every*
location ID that runs through the software to item 2026 — 155 439 761 028 580 of
them, spread over ±10^14, so the inversion is done backwards over intervals of values — one instruction turns an
interval into at most two, and merging touching intervals after each step keeps
the set at 123 392 spans instead of 2^84.

| In process | Part 1 | Part 2 | Part 2 ÷ Part 1 |
|---|---:|---:|---:|
| Rust | 5.2 µs | 6.95 ms | 1 337× |
| C | 3.9 µs | 12.29 ms | 3 151× |
| Go | 17.9 µs | 22.48 ms | 1 256× |
| TypeScript (Bun) | 48.6 µs | 36.16 ms | 744× |
| Python | 108.4 µs | 242.90 ms | 2 241× |

- **The part-to-part ratio, not the language, is the story.** From a run to an
  inversion is three orders of magnitude in every language, and the ratios differ
  by 4× across five languages whose part 1 differs by 28×. Nothing about this day
  says which language is fast; it says which *problem* is expensive.
- **C is slower than Rust, and it is `qsort`.** Both implementations sort about
  250 000 intervals per instruction. Rust's `sort_unstable` is monomorphised and
  inlines its comparator; `qsort` calls one through a function pointer, and that
  is most of the 12.29 ms against 6.95 ms. The sort is avoidable — the list coming
  in is already ordered and each step only inverts or splits — but it has not been
  done: 12 ms is 1.2 % of the one-second budget, and an optimisation without a
  measured need is how a repo grows code it cannot explain.
- **Bun and Python are in their element here for once, relatively.** 36 ms and
  243 ms are large numbers, but both are 744× and 2 241× their own part 1, i.e.
  less relatively worse than C. The work is `sort()` on lists and integer
  arithmetic, which both runtimes do in their own C++, not in a loop they
  interpret. Python's process number — 255 221 µs — is the first in this file that
  a *solve* sets rather than interpreter start-up.

**Where the day sits in the whole-process table.** Rust 11 285.6 µs, C 15 182.1 µs,
Go 26 404.3 µs, TypeScript 52 010.4 µs and Python 255 221.4 µs, best of 20, against
a Rust start-up of 2 234.7 µs. Rust and C swap places here: C's part 1 is faster
and its inversion is not, which is the reminder that a process number is the sum of
the two parts and of arriving.

Every number above is best of N with N chosen per language: 200 for part 1
(microseconds), and for part 2 — 7 ms to 243 ms — 10 in Go, 5 in TypeScript, 3 in
Python, and one run per measurement in C, whose `--bench` batches solves only when
one solve is under the clock's grain.

**How the number was checked.** The interval inversion was written twice, in Rust
and in a throwaway Python file, and neither shares a line with the other. The
Python one was fuzzed against brute force on 300 random small programs (2 to 9
instructions, constants in ±40), where every answer is inside a window a loop can
walk, and every one agreed. On the real input, all 123 392 spans were then probed
four times: the two endpoints must land on 2026, and the points just outside must
not. 493 568 probes, no disagreements. The worked example is the other check: the
inversion returns exactly the 40 location IDs the puzzle lists, 412 to 507.

### Day 12: a map 6.1 × 10^12 pixels wide, answered without building it

Eight recursive expansions of a 19×19 grid of room names, then every room deployed
mundanely, is a map 19^10 = 6 131 066 257 801 pixels on a side. The schematic is
27 862 bytes and the answer is 835 352 787 954 866 steps; the two numbers say
nothing about each other, and no implementation allocates anything proportional to
either.

The map is self-similar. Each room has exactly one doorway, at the middle of each
side, so every doorway in the map sits on a row or column that is ≡ 9 (mod 19) — and
a block of any size is one of the same 36 name grids laid out as 19×19 blocks one
level down. A room type is therefore summarised by the distances between its four
doorways: level 1 is four breadth-first searches over the 19×19 floor, and level k+1
is a shortest-path search over that type's 19×19 blocks with the level-k matrices as
the weights of the edges inside them. 36 room types, nine compositions, four
searches of 1 444 nodes each.

| In process | Part 1 |
|---|---:|
| C | 12.61 ms |
| Rust | 15.98 ms |
| TypeScript (Bun) | 36.34 ms |
| Go | 41.48 ms |
| Python | 503.5 ms |

- **Only the middle doorway is kept, and that is a proof rather than a shortcut.**
  A block's left side has 19^k doorways, and keeping them all would be exponential
  in the number of levels. The middle one stays the middle one at every scale — the
  middle doorway of the middle block of the middle row — so a summary written in
  terms of it composes with itself. Three independent checks say it is exact: the
  relaxed model, where a path may use any doorway and the rows on either side of a
  boundary need not line up (a true lower bound, since every real path maps to one
  of its paths), gives the same number at every level; brute-force BFS on the whole
  deployed map agrees at 361 and at 6 859 pixels; and the puzzle's own worked
  example reproduces at both of its stated answers, 40 steps at level 2 and
  19 472 200 at level 10. A wrong middle doorway would have shown up as a lower
  bound below the answer long before the site rejected it.
- **Go is 3.3× C here, and it is `container/heap`.** Every push boxes an entry into
  an `any` and every pop type-asserts it back out; Rust's `BinaryHeap` stores the
  pair inline and C's queue is two parallel arrays of key and value. The same file
  with a plain two-array heap measured 22 323 µs against 41 477 µs. The idiomatic
  version is what is committed and the price is written down here, not paid off: it
  is a yardstick, and "Go as Go is written" is the thing being measured.
- **Bun wins in process and loses the whole-process column.** 36.34 ms of solve
  against Go's 41.48 ms, but 60 557.8 µs of wall clock against 45 697.2 µs. The
  reason is warm-up, not start-up: one run of the search in a fresh process costs
  Bun 79.6 ms, the second 48.3 ms, and the fifth 36.0 ms. A process number is the
  first run, before the JIT has seen the loop twice; `--bench` is the fifth.
- **Python's 503 ms is the first row in this file where a solve, not interpreter
  start-up, is the whole number** — 515 903 µs of process against 10 607.7 µs of
  starting an empty one, 48×. The work is 648 Dijkstras over 1 444 nodes, all in
  `heapq` and dict lookups, which is C doing the looping.
- **Nothing here is tuned.** 16 ms against a one-second budget for all 23
  answers is 1.6 % of it, and the day's shape is a fixed number of very small
  searches. The one honest speed-up available — two searches instead of four,
  mirroring by the symmetry of an undirected graph, worth about half — would hide
  the four-doorway structure that is the whole explanation of the code, so it has
  not been taken.

**There is no part 2.** Day 12's second page is the epilogue — the Elves short on
thunder, petrichor, magic smoke and pixie dust, and the one thing the receiving
department has plenty of — with no question in it. So the day's work is one solve,
`part2` stays `None` in the registry for good, and every implementation prints an em
dash where the other eleven days print a second number.

**Where the day sits in the whole-process table.** Rust 18 949.5 µs, C 14 969.9 µs,
Go 45 697.2 µs, TypeScript 60 557.8 µs and Python 515 903.2 µs, best of 20, against
a Rust start-up of 2 234.3 µs. Day 12 is the second slowest day of the month in
every language, behind day 10, and the first whose time does not move with the size
of anything in the input.

## The month in total

Twelve days, one whole-process run per day, best of 20, added up. `make tally`
prints exactly this from `timings.csv`, which is where every number below comes
from; the run behind them is 2026-12-12, load average 3.7.

| Language | Whole month | Per day | Start-up ×12 | Solving | Share |
|---|---:|---:|---:|---:|---:|
| C | 115.9 ms | 9.7 ms | 24.1 ms | 91.8 ms | 3.1 % |
| Rust | 115.9 ms | 9.7 ms | 28.3 ms | 87.6 ms | 3.1 % |
| Go | 204.4 ms | 17.0 ms | 32.6 ms | 171.8 ms | 5.5 % |
| TypeScript (Bun) | 698.3 ms | 58.2 ms | 48.1 ms | 650.1 ms | 18.7 % |
| Python | 2 592.0 ms | 216.0 ms | 127.2 ms | 2 464.8 ms | 69.6 % |
| **all five** | **3 726.5 ms** | — | — | — | **100 %** |

- **It is twelve runs, not one, and that is why C and Rust tie.** 115 925.3 µs
  against 115 885.3 µs is a 40 µs difference on two sums of twelve best-of-20
  whole-process measurements taken on different days at load averages between 0
  and 8: the sums cannot resolve it, and no ordering should be read into it. The
  rule itself is one process doing all twelve days — `make wall`, best of 20 —
  which is **87 362.7 µs**. The 28.5 ms between the two figures is eleven arrivals
  that the sum pays and the single process does not.
- **Start-up is a fifth to a quarter of the compiled rows and 5 % of Python's.**
  24.1 of C's 115.9 ms (20.8 %), 28.3 of Rust's (24.4 %), 32.6 of Go's (16.0 %),
  48.1 of Bun's (6.9 %) — and 127.2 of Python's 2 592.0 ms (4.9 %). The longer a language takes to solve, the less of its total is
  arriving; that is arithmetic, but it is the reason this table must not be read as
  "what one program doing the month costs" in any language.
- **One day sets every row.** Day 10 is 49.8 % of C's month (57.8 ms), 47.3 % of
  Rust's (54.8 ms), 45.4 % of Go's (92.8 ms), 63.9 % of Bun's (446.2 ms) and 47.2 %
  of Python's (1 223.7 ms). Without it the eleven other days come to 58.1 ms in C,
  61.1 ms in Rust, 111.6 ms in Go, 252.1 ms in Bun and 1 368.3 ms in Python.
- **The month fits the budget 11 times over in the compiled two.** 87.4 ms for the
  whole event in one process against a one-second rule, with day 10 — the day whose
  part 2 is a shortest common word — taking 55 of those milliseconds. The budget was
  never in danger after day 10 was solved; what the five-language table bought is
  the size of the margin, not the passing of it.

## What the numbers say

- **Start-up is the whole story at this puzzle size.** Until a day's work reaches
  milliseconds, a whole-process number measures the runtime, not the code. Five
  days in, the whole process is still 2.0–2.4 ms for the compiled languages, and
  day 5 — 2 µs of search — is not distinguishable from `--help` in any of them.
- **The same trick beats a better language.** On day 1 C wins by not sorting. That
  is what a speed budget is for.
- **A tool is not a runtime.** uv is 4× slower than `python3` as a launcher and
  ships an interpreter that is 1.8× faster in process; the language did not
  change, the build did. Ask which one the number is about before believing it.
- **A clock coarser than the puzzle is worse than no clock.** Day 2 is 360 ns in
  C and the C bench reported 0 ns until it timed a batch: `CLOCK_MONOTONIC` here
  ticks in whole microseconds. A benchmark that can round your work to nothing is
  a benchmark that will.
- **Python's floor is 12 ms and Bun's is 4 ms.** Each gets one process for all 25
  days, so the floor is paid once — the budget is 1 000 ms, so neither is
  disqualified. They simply start 4 to 13 ms behind.
- **Go's floor is close to C's and Rust's** (2.7 ms against 2.0 and 2.4), which is
  the least intuitive result in the table: a garbage-collected runtime with a
  scheduler starts as fast as a C binary.

## Noise

Repeated runs of the *same* binary on the same input drifted by 7 % to 15 %
depending on the moment — a laptop, not a benchmark rig. So:

- Differences under ~10 % are not a result. Do not report them as one.
- **Day 6 was recorded on a loaded machine.** `uptime` said load average 5.2 to
  8.8 while day 6's rows went into `timings.csv`, with `BTLEServer` holding a core
  at 99 %. Those rows are real measurements of a real run, so they stay in the log
  and in the tables above — but they are roughly 30 % pessimistic against days 1
  to 5, which were recorded on a quiet machine, and the day 6 section says so at
  the number. Re-record day 6 with `tools/record.sh 06` when the laptop is idle and
  the log will read the difference.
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
