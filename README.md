# aoc2026

Advent of Code 2026 in Rust. Every star the month had, and **the entire process —
reading all twelve inputs, solving all 23 parts, printing every answer — in under
one second.** It takes 87 ms.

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
make tally     # the month in total, every language, added up
make test      # cargo test + every language's self-check, every day
make agree     # the five implementations print the same line, every day
```

## Why

Plenty of people will solve December by pasting each puzzle into an assistant and
taking the answer. The interesting part is not the answer; it is what happens when
the answer has to arrive in a microsecond. So the constraint here is a budget, not
a leaderboard: 23 answers under 1 s of wall clock, on a laptop, with the inputs
read from disk. December 2026 ran twelve days, and its last page is an epilogue
rather than a thirteenth puzzle.

That makes the whole month a Rust course with daily homework. Everything is
measured (`make bench`), everything is committed, and the slow days get explained.

## Five languages

Rust is the project. C, Go, Python and TypeScript exist as yardsticks, one per
day, in all four languages: the same puzzle, the same rule, the same clock, to see
what the budget actually buys. Each one is written the way that language would
write it, so reading them side by side is the point.

Every day, whole process, best of 20 runs (Apple M2, 2026-12-05, day 6 on
2026-12-06, day 7 on 2026-12-07, day 8 on 2026-12-08, day 9 on 2026-12-09, day 10 on
2026-12-10, day 11 on 2026-12-11 and day 12 on 2026-12-12 — see the note about
the load average below):

| Language | Day 1 | Day 2 | Day 3 | Day 4 | Day 5 | Day 6 | Day 7 | Day 8 | Day 9 | Day 10 | Day 11 | Day 12 | Start-up |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| C | 1 858.9 µs | 1 882.9 µs | 6 306.8 µs | 2 299.9 µs | 2 284.7 µs | 2 056.4 µs | 3 468.3 µs | 1 866.6 µs | 4 688.2 µs | 51 462.9 µs | 15 182.1 µs | 14 969.9 µs | 1 910.5 µs |
| Rust | 2 535.2 µs | 2 284.7 µs | 6 591.7 µs | 2 524.8 µs | 2 450.5 µs | 2 497.6 µs | 4 356.4 µs | 2 264.5 µs | 4 609.4 µs | 52 756.9 µs | 11 285.6 µs | 18 949.5 µs | 2 234.3 µs |
| Go | 2 844.5 µs | 2 583.6 µs | 6 992.9 µs | 3 227.2 µs | 3 918.2 µs | 2 962.5 µs | 4 554.3 µs | 2 865.8 µs | 6 682.0 µs | 89 571.2 µs | 26 404.3 µs | 45 697.2 µs | 2 583.0 µs |
| TypeScript (Bun) | 8 221.9 µs | 8 105.8 µs | 25 188.3 µs | 10 258.5 µs | 12 223.1 µs | 12 162.6 µs | 16 308.4 µs | 8 873.6 µs | 42 646.3 µs | 437 112.5 µs | 52 010.4 µs | 60 557.8 µs | 4 029.7 µs |
| Python | 12 748.9 µs | 11 428.2 µs | 166 597.2 µs | 26 535.9 µs | 26 974.1 µs | 18 146.3 µs | 145 525.6 µs | 12 571.9 µs | 159 463.2 µs | 1 213 675.3 µs | 255 221.4 µs | 515 903.2 µs | 10 607.7 µs |

Read that table for the runtimes, not the puzzles. Days 1, 2 and 4 spend more
milliseconds arriving than solving, and their columns disagree by less than the
machine's noise — a process number cannot tell those puzzles apart. Day 3 is
big enough to see: every language but Python spends more time solving than
starting. Day 5 is the one day where the *two halves* of the puzzle disagree by a
factor of a hundred: 2 µs for three presses, 238 µs for pressing until nothing new
turns up, which is small enough that Rust and C are still inside their start-up
noise while Go, Bun and Python now stand clear of theirs. Start-up is `--help`,
the same program doing nothing.

Day 11 is the exception to the whole table: its part 2 asks for every starting
value that reaches 2026 — 155 439 761 028 580 of them, spread over ±10^14 — which
is solved backwards over intervals of values rather than forwards, and costs
7.0 ms in Rust against 5.2 µs for part 1. That is the largest gap between two
halves of one puzzle here, and it is why Rust and C now lead the table instead of
being inside their start-up noise: the inversion is most of the 11 to 15 ms.

Day 12 is the second heaviest day of the month and the first whose cost has nothing
to do with the input's size. Eight recursive expansions of a 19×19 grid of room
names, then every room deployed mundanely, is a map 19^10 = 6 131 066 257 801
pixels on a side; the schematic is 27 862 bytes and the answer is
835 352 787 954 866 steps, and neither number says anything about the other. The map
is still never built. Every room has one doorway at the middle of each side, so a
room type is summarised by the distances between four doorways, and a level up is a
shortest-path search over that type's 19×19 blocks: 36 room types, nine
compositions, four searches of 1 444 nodes each. C 12.6 ms in process, Rust 16.0 ms,
Bun 36.3 ms, Go 41.5 ms, Python 503.5 ms — the same work whether the map is 361
pixels or 6 × 10^12, and Python's whole-process 515 903 µs is the first column in
this table where a solve, and not interpreter start-up, is the number. Bun's
in-process row beats Go's here and its whole-process row does not, because a single
cold run of the search costs Bun 79.6 ms and its fifth costs 36.0 ms: a process
number is one run, before the JIT has seen the loop twice.

Day 8 is the same story as days 1 and 2, one column further along: 0.6 to 1.1 µs
of solving against 1.9 to 12.6 ms of arriving, so every cell in that column is
start-up plus noise and the row order says nothing about the puzzle. It was
recorded on 2026-12-08 at load average 3 to 4, halfway through a busy morning, so
treat the whole column as pessimistic and read the in-process table below for what
day 8 actually costs.

Day 6's column was measured while the machine was busy — load average between 5
and 8, with a system daemon holding a core at 99 % — so treat it as roughly 30 %
pessimistic and re-record it when the laptop is quiet. It was not moved by hand:
a number in this table is what a command printed, load average and all.

The whole month, then, in one table. Twelve days, one whole-process run per day,
best of 20, added up — `make tally` prints exactly this from
[`results/timings.csv`](results/timings.csv):

| Language | Whole month | Per day | Start-up ×12 | Solving | Share |
|---|---:|---:|---:|---:|---:|
| C | 115.9 ms | 9.7 ms | 24.1 ms | 91.8 ms | 3.1 % |
| Rust | 115.9 ms | 9.7 ms | 28.3 ms | 87.6 ms | 3.1 % |
| Go | 204.4 ms | 17.0 ms | 32.6 ms | 171.8 ms | 5.5 % |
| TypeScript (Bun) | 698.3 ms | 58.2 ms | 48.1 ms | 650.1 ms | 18.7 % |
| Python | 2 592.0 ms | 216.0 ms | 127.2 ms | 2 464.8 ms | 69.6 % |
| **all five** | **3 726.5 ms** | — | — | — | **100 %** |

Read it with two things in mind. **It is twelve runs, not one**, so each language
pays its start-up twelve times — 24 to 48 ms of the compiled rows, and the whole
reason C and Rust tie at 115.9 ms to three decimal places: the difference between
them is 40 µs, which is less than the noise of adding twelve recordings. The rule
itself is one process doing all twelve days, and that is **87.4 ms** (`make wall`,
best of 20) — the same puzzles, one arrival instead of twelve. **Python is 22× the
compiled two, and 95 % of its total is solving**, not start-up: 2.46 s of work
against 0.13 s of interpreter, where C spends a fifth of its total and Rust a
quarter before the first puzzle starts. That is the whole month's lesson in one
column: a second of budget buys the compiled languages the entire event eleven
times over, and buys Python one of them.

In process, input already in memory, best of 200:

| Language | Day 1 part 1 | Day 2 part 1 | Day 2 part 2 | Day 3 part 1 | Day 3 part 2 | Day 4 part 1 | Day 4 part 2 | Day 5 part 1 | Day 5 part 2 | Day 6 part 1 | Day 6 part 2 | Day 7 part 1 | Day 7 part 2 | Day 8 part 1 | Day 8 part 2 | Day 9 part 1 | Day 9 part 2 | Day 10 part 1 | Day 10 part 2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| C | 4.0 µs | 0.34 µs | 3.45 µs | 0.71 ms | 3.43 ms | 114 µs | 94 µs | 3.3 µs | 251 µs | 60.5 µs | 51.9 µs | 66.3 µs | 0.91 ms | 0.79 µs | 1.01 µs | 438 µs | 1.79 ms | 23.6 µs | 45.17 ms |
| Rust | 18.3 µs | 0.50 µs | 3.46 µs | 0.74 ms | 3.22 ms | 123 µs | 121 µs | 2.2 µs | 238 µs | 69.7 µs | 67.0 µs | 116 µs | 1.56 ms | 1.08 µs | 0.63 µs | 310 µs | 1.32 ms | 40.6 µs | 48.83 ms |
| Go | 55.2 µs | 0.75 µs | 5.50 µs | 0.85 ms | 3.17 ms | 147 µs | 329 µs | 4.4 µs | 1.19 ms | 85.0 µs | 84.9 µs | 94.4 µs | 1.33 ms | 1.13 µs | 0.83 µs | 693 µs | 2.77 ms | 196 µs | 87.24 ms |
| TypeScript (Bun) | 95.1 µs | 13.2 µs | 16.7 µs | 3.0 ms | 7.8 ms | 0.45 ms | 0.40 ms | 26.0 µs | 1.81 ms | 752 µs | 717 µs | 467 µs | 2.65 ms | 14.0 µs | 9.0 µs | 1.95 ms | 8.35 ms | 196 µs | 412.3 ms |
| Python | 148.7 µs | 42.5 µs | 145.1 µs | 39.3 ms | 114.5 ms | 7.2 ms | 8.6 ms | 30.1 µs | 10.9 ms | 2.04 ms | 2.00 ms | 989 µs | 131 ms | 13.6 µs | 61.7 µs | 22.0 ms | 121 ms | 2.89 ms | 1.19 s |

Day 3's, day 4's, day 5's, day 6's, day 7's, day 8's and day 9's Python and Bun
rows are best of 20 or fewer, not 200: a solve is milliseconds to tens of them, and 200 of them would
be a minute of waiting for the same answer. Day 7's part 2 is best of five, there
and in Rust and C too: one solve is 1–130 ms, so five runs already say everything a
hundred would. Day 6's whole row was measured on a busy machine, for the reason in
the note above. Day 8's C row is batched — 1 000 solves per measurement, divided —
because both of its parts are under a microsecond and `CLOCK_MONOTONIC` here ticks
in whole microseconds. Day 9's Python and Bun rows are best of five and C's part 2
best of three, because a part there is tens of milliseconds rather than tens of
microseconds. Day 10's Python and Bun part 2 are best of five for the same reason,
C's part 1 is a batch of 20 solves divided by 20, and its part 2 uses a volatile
sink so clang cannot hoist the solve out of the timing loop. Day 11 and day 12 are
not columns in this table: day 12 has no part 2 at all, and both days' numbers and
stories are in [`results/README.md`](results/README.md).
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

Day 5 is the same walk in all five, and it is the first day where two different
*kinds* of number sit in one row. Part 1 is 2–30 µs everywhere, so nothing about it
is a language result. Part 2 is 83 000 button presses, and there the one choice a
language made for itself shows: rewriting digits is arithmetic in C and Rust (`% 10`
and `place`) and string work in the other three (`strings.ReplaceAll`,
`str.replace`, `split(...).join(...)`), because that is what those languages make
easy. That is worth 1.8× on Go — the arithmetic version of the same file measured
647 µs against 1.19 ms — so read Go's part 2 row as "Go with Go's text handling",
not as what Go costs. The same text handling in Bun and Python gives 1.8 ms and
10.9 ms. C's part 1 row is also slower than Rust's for the reasons in
[`results/README.md`](results/README.md): a static buffer and a written-out
insertion sort, which Rust gets from `Vec` and `sort_unstable`.

Day 10 is the first day where the two parts are different **problems**, not two
views of one: part 1 is an assignment, part 2 is a shortest common word.

Part 1: every robot walks to its own shelter, and instructions move one robot one
step. Because the robots can be moved one at a time, the cost of pairing robot `i`
with shelter `j` is just the BFS distance between them; the only real choice is
the pairing, which makes each region an assignment problem. The answer is the
product of one exact subset DP per region — `best[mask]` is the cheapest way to
fill the shelters in `mask` with the first `popcount(mask)` robots, so 2^12
states cover a twelve-robot region in a few microseconds. On this input part 1 is
23.6 µs in C and 40.6 µs in Rust.

Part 2: one instruction goes to every robot, and a robot that cannot move waits.
The crystals split each region into connected components, and on this lake every
component holds exactly one robot and exactly one shelter — so robots never block
each other, and a component is a deterministic automaton over the robot's cell: a
direction either moves along an edge or is a self-loop. The task becomes the
shortest word over four letters that leaves every automaton in its shelter, which
is A* through the product of the automata.

The product is the trap: the second region has twelve 17-cell mazes, 17^12 is
5.8·10^14 states, and an uninformed search is not an option. The heuristic that
saves it is the largest remaining single-robot distance to its shelter. One
broadcast moves each robot at most one step, so the slowest robot is a lower bound
on what is left, and the bound is consistent — a step changes it by at most one.
That turns the same region into **59 799 popped nodes**, and finds 28. The other
regions pop 4 259 (27), 18 528 (35), 22 355 (72) and 132 413 (469) nodes.

That difference in work is the difference in the table: part 2 is 45.2 ms in C,
48.8 ms in Rust, 87.2 ms in Go, 412 ms in Bun and 1.19 s in Python. Rust is behind
C here for a reason worth knowing rather than hiding: the visited table is
`std::collections::HashMap<u64, u32>`, whose default hasher is SipHash, while C's
is thirty lines of open addressing with a splitmix-style mix. At 135 000 states
that is 3.6 ms of Rust. It is left alone because the whole year is still 61 ms
against the one-second budget — the simplest version first, and this one is not
short of budget.

The answer was checked three ways before it was believed. Every A* result was
replayed as an actual instruction word against the original grids and finished
with every robot on an `S`. The four smaller regions were solved again by plain
uninformed BFS, which is 9.4 s of Python for region 2 and the same answer. The
twelve-maze region cannot be solved that way, so an iterative-deepening search
proved there is no word of length 27 and found one of length 28. The product of
the five regions is 893 501 280.

Day 9 is the first day that needs a **search**. Part 1 is a local rule: a trace
tile connects in exactly two directions, six shapes and six pairs of four
directions are the same set, so a burnt `.` is deducible by counting directions
rather than by guessing glyphs — the directions a finished neighbour reaches back
along are *required*, and the ones an obstruction, the edge, or a neighbour that
connects elsewhere rules out are impossible. That leaves 1 705 tiles on this input
and answers part 1 in 310 µs of Rust.

Part 2 is the same board plus one global fact — every trace is a single closed
circuit — and that fact is worth eight million nodes. Every tile still has exactly
two connections, so the finished board is 2-regular: a set of disjoint loops that
must be exactly one loop. So a connection that closes a loop while any tile is
undecided is wrong. Depth-first over the tiles the local rule could not settle,
fewest candidates first, and that rule alone turns 2^1705 into **909 nodes** —
which is why part 2 is 1.32 ms of Rust rather than a timeout. Python's 121 ms is
the same code with the same 909 nodes, and the multiplier is the interpreter doing
twenty thousand domain lookups per node instead of a table load.

Two bugs are worth keeping, because each showed up in exactly one of the five and
neither would have been found by re-reading the Rust:

- **Go's search walked off its own list.** `s.open` was passed as the propagation
  queue, and `propagate` pops from the queue and appends the neighbours it wakes
  up — into the same backing array, overwriting entries of `s.open` that the search
  was still scanning. Two slices, one array. It made the search explore 64 million
  nodes and find 20 736 complete boards that were not loops. Rust and Python have
  no such edge in that place: a `&[u32]` cannot be appended to, and a Python list
  copy is a copy.
- **TypeScript's option loop stopped at bit 15.** The six shapes are `1 << shape`,
  so `L` and `J` are bits 16 and 32, and `option < 16` quietly never tried them.
  It passed the two small examples anyway. Direction masks are four bits; shape
  masks are six, and the two widths sitting next to each other in one file is the
  whole trap.

The numbers also say something about part 2 as a *kind* of work: Rust 1.32 ms, C
1.79 ms, Go 2.77 ms, Bun 8.35 ms, Python 121 ms. That is the widest spread of the
month and the least surprising one — a search with an undo log and a union-find is
pointer-chasing and table lookups, which is what the compiled four are for, and
Python is doing it one interpreted bytecode at a time.

Day 8 is the first day whose two halves disagree about which language is fastest,
and it is worth reading because the disagreement is the same code measured twice.
Part 1 builds the string — 1 661 letters for this input, 57 steps of copying a
window of the string backwards onto its end — and slices sixteen letters out of it.
Part 2 moves the start a hundred trillion letters out, so the string it wants is a
hundred trillion bytes and nothing on this machine is going to build it. After k
steps the length is a triangle number, so *which* step's block holds a letter is a
square root and not a search; inside that block the letter is the window's letter
from one step back (`2k-2-offset`), so the index walks backwards. The step count
divides down 14 000 000 → 7 500 → 175 → 26 → 10 → 6 → 4 → 2 → 1: nine rounds, per
letter, sixteen letters. That is 0.63 µs of Rust against 1.08 µs for the string it
refuses to build.

Rust's part 2 is faster than C's (0.63 against 1.01 µs) for a reason that is one
line: it estimates the square root with the machine's `sqrt` instruction, while C's
is Newton's method from the bit length, five divisions per root, because `sqrt` in
C is libm and a `-lm` this Makefile does not have. The obvious Rust version,
`u64::isqrt`, measured 1.25 µs — twice the hardware root — so the guess is a float
and the two loops after it make the answer exact. C's part 1 is faster than Rust's
(0.79 against 1.08 µs) for the reason day 6 found: the string is a `static` buffer
and a `memcpy`, where Rust grows a `Vec` with a bounds check on every byte. Python
is the mirror image of both: a slice and a reverse make part 1 13.6 µs, and
`math.isqrt` inside a Python loop sixteen times makes part 2 61.7 µs.

The example is what makes the jump trustworthy, and it is the same fixture in all
five languages: the puzzle gives both passwords (`dceacbed`, and `edebcaac` once
the start moves), and every implementation also places *every* letter of a 60-step
string against the string itself — 1 835 comparisons, at block boundaries and
inside blocks — so `--check` fails if the index mapping is wrong anywhere, not
only at the sixteen letters day 8 happens to want.

Day 8 is also the second day whose **answer is not a number**: the password is a
word. `Answer` grew a third variant, `Text(String)`, which is the signature change
`AGENTS.md` asks for — and it cost the enum its `Copy`, since a `String` is a heap
allocation. Nothing wanted the copy; `main.rs` still formats every answer with one
`{}`.

Day 7 is the first day where the two parts need **different algorithms**. Part 1
is a sweep to a fixed point: walk every rule, fill in whatever the known points now
determine, repeat until a sweep learns nothing. That gets `SHOVEL` in three or four
passes, because its chain runs backwards from an anchor and every rule can be read
either way. It gets the part 2 answer nowhere at all: `X` sits in a knot of
midpoints where every rule has two unknowns at once. The same 781 lines are also
one sparse linear system, so part 2 contracts nothing and sweeps nothing — it runs
Gauss-Jordan over the 725 locations in X's component, both coordinates in one
elimination, with two guards that make an `f64` result trustworthy (X's row must
have no free column left, and the answer must land on a whole number). That is
1.56 ms of Rust against 0.12 ms for part 1, and it is the only day whose solve is
milliseconds by nature rather than by accident: 96 directions of that system are
free, and the rules still decide X.

Day 7 also taught the parser a lesson worth writing down: **the document defines
some locations two or three times, and those repeats are extra equations, not
corrections.** A `dict` keyed by name keeps the last one and drops the rest, which
is enough to cut the graph into 84 pieces instead of 92 connected groups and hide
the path from X to any anchor. All five implementations keep every rule in a list.
Part 1 would have survived the mistake — `SHOVEL`'s chain happens not to need a
duplicated line — which is exactly why part 2 was worth writing before believing
part 1.

Part 2 also produced the best measurement of the month so far, because three
languages disagreed about it for a day. Go first came out ahead of C (1.35 ms
against 1.47 ms), which nobody expects from a compiled-C row; the reason was not Go
being fast but **the pivot swap**. Elimination exchanges two rows once per column,
and a row here is 727 doubles: C was copying them element by element, while Go
swapped two slice headers — one word each. Rust, whose matrix was one flat `Vec`,
copied inside it too. Keeping a pointer per row in C and an index per row in Rust
turned the same algorithm into 0.91 ms and 1.56 ms, and put the order back to C,
Go, Rust. The lesson is worth keeping: a swap you cannot do by reference is a
`memcpy` you did not notice, and this one cost 0.5 ms.

Rust is still behind C after that, on bounds checks in the inner loop: C's
`row[j] -= factor * pivotal[j]` becomes two raw loads and a store, and Rust's
version checks each index. Go sits between them with its own checks and a simpler
addressing pattern. None of it is worth an `unsafe` block for four hundred
microseconds out of a one-second budget.

Day 6 is the first day whose **answer is not a number**: part 2 asks for a pair of
coordinates. `AGENTS.md` says to change the day signature deliberately rather than
let `String` creep into the registry, so the registry now holds
`fn(&[u8]) -> Answer` — `Answer::Number(u64)` every day but one, and
`Answer::Coords(i64, i64)` here — and `main.rs` still formats an answer with one
`{}`. All five implementations do the same thing: read the wires into adjacency
lists, run two breadth-first searches from a corner to give every light a
`(row, column)`, then pick which of the eight ways up the grid the three anchored
lights say it is.

C beats Rust here — 51.9 µs against 67.0 µs on part 2 — and unlike day 1 the gap is
not a data structure: it is the allocator. Rust's solve builds about 110 KB of
`Vec`s (the wire pairs, offsets, cursor, edges, two distance maps, the queue, the
coordinates) and all of it is allocated and zeroed per call; C's buffers are
`static` BSS and cost nothing. It was not chased, for two honest reasons: 2 × 70 µs
is 0.14 ms of a 1 000 ms budget, and a machine at load average 5 cannot resolve a
15 µs gap anyway. Start with the simplest version, measure, and optimise only what
the budget is short of.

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
accepted it, `pending` means the number is written down, checked twice and not yet
submitted, and `—` means the puzzle has no such part. Day 12 is that case: its
second page is the epilogue, all rooms and thunder and petrichor, with no question
in it — so `part2: None` in the registry is final, all five implementations print an
em dash there forever, and the month's puzzles are 23 parts over 12 days.

| Day | Puzzle | Part 1 | Part 2 |
|----:|--------|:------:|:------:|
| 1 | Dusty Shed | ✔ | ✔ |
| 2 | Waypoint robot | ✔ | ✔ |
| 3 | Misty forest | ✔ | ✔ |
| 4 | Container barcodes | ✔ | ✔ |
| 5 | Fancy microwave | ✔ | ✔ |
| 6 | Tangled lights | ✔ | ✔ |
| 7 | Emergency backup shovel | ✔ | ✔ |
| 8 | Pass password word | ✔ | ✔ |
| 9 | Mainboard traces | ✔ | ✔ |
| 10 | Icy robot lake | ✔ | ✔ |
| 11 | Warehouse software | ✔ | ✔ |
| 12 | Unfathomable workshop | ✔ | — |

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
