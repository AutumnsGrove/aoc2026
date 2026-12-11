// Day 11 in Go.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day11.txt from the repository root, printing the same line as they do.
//
// The machine has one register and no jumps, so part 1 is straight-line and the
// "algorithm" is a walk over a slice. The Go worth reading there is the parser:
//
//   - `strings.Fields` splits on any run of whitespace, so a line arrives as
//     `["acc", "=", "acc", "+", "-8"]` or `["acc", "=", "1538", "-", "acc"]` and
//     the difference between the two forms is which word is the number.
//   - `strconv.ParseInt` returns `(value, err)` and Go's answer to "this is
//     definitely a number" is still to check the error. That is the language's
//     bargain, not extra caution: there is no exception to escape from.
//   - `[]instruction` grows from an empty slice with a capacity hint; Go's
//     append is the idiomatic container, and one allocation for 187 items does
//     not need to be out-thought.
//
// Part 2 inverts the program over intervals of values, and there the Go idiom is
// the one worth knowing: `sorted[:0]` reuses the backing array as the destination
// of the merge, so the per-step allocation is the growth of `next` and nothing
// else. Reads always run ahead of writes in that merge, which is what makes
// writing into the same slice safe.
package main

import (
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
	"time"
)

const input = "inputs/day11.txt"

// The item number the puzzle asks to locate: the North Pole hard copy of pi.
const item = 2026

type op uint8

const (
	add op = iota // acc = acc + value
	sub           // acc = value - acc
)

type condition uint8

const (
	always condition = iota
	less             // if acc < limit
	greater          // if acc > limit
)

type instruction struct {
	value int64
	limit int64
	op    op
	cond  condition
}

// run is the whole language: one pass, no jumps.
func run(program []instruction, start int64) int64 {
	acc := start

	for _, insn := range program {
		switch insn.cond {
		case less:
			if acc >= insn.limit {
				continue
			}
		case greater:
			if acc <= insn.limit {
				continue
			}
		}

		if insn.op == add {
			acc += insn.value
		} else {
			acc = insn.value - acc
		}
	}

	return acc
}

// parse turns the backup copy of the software back into instructions. Malformed
// lines are skipped: a stray blank line at the end of a paste is not a reason to
// refuse to run the program.
func parse(raw []byte) []instruction {
	program := make([]instruction, 0, 256)

	for _, line := range strings.Split(string(raw), "\n") {
		fields := strings.Fields(line)
		if len(fields) < 5 || fields[0] != "acc" || fields[1] != "=" {
			continue
		}

		insn := instruction{cond: always}
		var text string

		if fields[2] == "acc" && fields[3] == "+" {
			insn.op = add
			text = fields[4]
		} else if fields[3] == "-" && fields[4] == "acc" {
			insn.op = sub
			text = fields[2]
		} else {
			continue
		}

		value, err := strconv.ParseInt(text, 10, 64)
		if err != nil {
			continue
		}
		insn.value = value

		// `if acc < Y` / `if acc > Y`, when there is one. Both instruction
		// forms put the guard in the same three words, so the operator is at
		// index 7 whichever shape the line had.
		if len(fields) >= 9 && fields[5] == "if" && fields[6] == "acc" {
			limit, err := strconv.ParseInt(fields[8], 10, 64)
			if err != nil {
				continue
			}
			insn.limit = limit
			switch fields[7] {
			case "<":
				insn.cond = less
			case ">":
				insn.cond = greater
			default:
				continue
			}
		}

		program = append(program, insn)
	}

	return program
}

// locate is part 1: the accumulator after the program runs from item 2026.
func locate(raw []byte) int64 {
	return run(parse(raw), item)
}

// unbounded is "no bound in this direction". The constants are about 10^14 and
// there are 187 of them, so a bound can drift by at most about 10^17; 2^60 is
// far enough away that no real bound can reach it.
const unbounded int64 = 1 << 60

// span is an inclusive range of values: lo..=hi.
type span struct {
	lo, hi int64
}

func intersect(a, b span) (span, bool) {
	lo, hi := a.lo, a.hi
	if b.lo > lo {
		lo = b.lo
	}
	if b.hi < hi {
		hi = b.hi
	}
	return span{lo, hi}, lo <= hi
}

// invert undoes one instruction over a whole interval. `acc + X` inverts to
// `acc - X`; `X - acc` inverts to itself with the ends swapped, because
// subtracting from X turns the interval inside out.
func invert(kind op, value int64, s span) span {
	if kind == add {
		return span{s.lo - value, s.hi - value}
	}
	return span{value - s.hi, value - s.lo}
}

// preimageCount is part 2: how many starting values end at target.
//
// The set of values that still reach the target is carried backwards as disjoint
// intervals. One instruction turns an interval into at most two: the values
// where it ran, inverted, and the values where it skipped, which are unchanged
// but only where the guard is false. Merging touching intervals after each step
// is what keeps this at a few hundred thousand spans instead of 2^84.
func preimageCount(program []instruction, target int64) uint64 {
	spans := []span{{target, target}}

	for i := len(program) - 1; i >= 0; i-- {
		insn := program[i]
		next := make([]span, 0, len(spans)*2)

		for _, s := range spans {
			if insn.cond == always {
				next = append(next, invert(insn.op, insn.value, s))
				continue
			}

			var ran, skipped span
			if insn.cond == less {
				if insn.op == add {
					ran = span{-unbounded, insn.limit + insn.value - 1}
				} else {
					ran = span{insn.value - insn.limit + 1, unbounded}
				}
				skipped = span{insn.limit, unbounded}
			} else {
				if insn.op == add {
					ran = span{insn.limit + insn.value + 1, unbounded}
					skipped = span{-unbounded, insn.limit}
				} else {
					ran = span{-unbounded, insn.value - insn.limit - 1}
					skipped = span{-unbounded, insn.limit}
				}
			}

			if hit, ok := intersect(s, ran); ok {
				next = append(next, invert(insn.op, insn.value, hit))
			}
			if hit, ok := intersect(s, skipped); ok {
				next = append(next, hit)
			}
		}

		sort.Slice(next, func(a, b int) bool { return next[a].lo < next[b].lo })

		// Merge in place: `merged` starts at the front of `next` and can never
		// overtake the element being read.
		merged := next[:0]
		for _, s := range next {
			if n := len(merged); n > 0 && s.lo <= merged[n-1].hi+1 {
				if s.hi > merged[n-1].hi {
					merged[n-1].hi = s.hi
				}
				continue
			}
			merged = append(merged, s)
		}
		spans = merged
	}

	var total uint64
	for _, s := range spans {
		if s.lo <= -unbounded || s.hi >= unbounded {
			panic("an unbounded set of starting values would be infinitely many answers")
		}
		total += uint64(s.hi - s.lo + 1)
	}
	return total
}

// locateAll is part 2 on the input bytes: parse, then invert.
func locateAll(raw []byte) uint64 {
	return preimageCount(parse(raw), item)
}

func report(raw []byte) {
	fmt.Printf("day 11  part 1: %d  part 2: %d\n", locate(raw), locateAll(raw))
}

func check() int {
	example := `acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
`

	got := locate([]byte(example))
	locations := locateAll([]byte(example))
	if got != 3545 || locations != 40 {
		fmt.Printf("example -> %d at %d locations (want 3545 and 40)\n", got, locations)
		fmt.Println("WRONG")
		return 1
	}

	fmt.Println("ok")
	return 0
}

func bench(raw []byte) {
	// Part 2 is milliseconds rather than microseconds, so it gets fewer runs:
	// best-of-200 would spend a minute finding nothing more than best-of-10.
	best := time.Duration(0)
	for run := 0; run < 200; run++ {
		started := time.Now()
		locate(raw)
		if elapsed := time.Since(started); best == 0 || elapsed < best {
			best = elapsed
		}
	}
	fmt.Printf("best %d ns per solve (part 1)\n", best.Nanoseconds())

	best = 0
	for run := 0; run < 10; run++ {
		started := time.Now()
		locateAll(raw)
		if elapsed := time.Since(started); best == 0 || elapsed < best {
			best = elapsed
		}
	}
	fmt.Printf("best %d ns per solve (part 2)\n", best.Nanoseconds())
}

func main() {
	if len(os.Args) > 1 {
		switch os.Args[1] {
		case "--help":
			fmt.Println("usage: day11 [--check | --bench]")
			return
		case "--check":
			os.Exit(check())
		}
	}

	raw, err := os.ReadFile(input)
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}

	if len(os.Args) > 1 && os.Args[1] == "--bench" {
		bench(raw)
		return
	}

	report(raw)
}
