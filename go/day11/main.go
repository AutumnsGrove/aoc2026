// Day 11 in Go.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day11.txt from the repository root, printing the same line as they do.
//
// The machine has one register and no jumps, so the program is straight-line and
// the "algorithm" is a walk over a slice. The Go worth reading is the parser:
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
package main

import (
	"fmt"
	"os"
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

func report(raw []byte) {
	fmt.Printf("day 11  part 1: %d  part 2: —\n", locate(raw))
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
	if got != 3545 {
		fmt.Printf("example -> %d (want 3545)\n", got)
		fmt.Println("WRONG")
		return 1
	}

	fmt.Println("ok")
	return 0
}

func bench(raw []byte) {
	parts := []struct {
		name  string
		solve func([]byte) int64
	}{{"part 1", locate}}

	for _, part := range parts {
		best := time.Duration(0)
		for run := 0; run < 200; run++ {
			started := time.Now()
			part.solve(raw)
			elapsed := time.Since(started)
			if best == 0 || elapsed < best {
				best = elapsed
			}
		}
		fmt.Printf("best %d ns per solve (%s)\n", best.Nanoseconds(), part.name)
	}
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
