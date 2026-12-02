// Day 1 in Go.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day01.txt from the repository root, printing the same line as they do.
// Same algorithm as the Rust version on purpose — parse, sort, walk the runs —
// so diffing this file against rust/src/days/day01.rs shows the two languages
// rather than two different solutions.
//
// The things that are different here, and why they are different:
//
//   - Errors are values, not a Result type. os.ReadFile hands back (bytes, error)
//     and there is no `?` operator: `if err != nil` is the entire error story.
//     It is more typing than Rust's `?` and it is why Go reads the same at 2am.
//   - No generics gymnastics needed, and no iterator adaptors in the language.
//     Go 1.23 can range over a func, but a plain index loop is still the
//     idiomatic and fastest way to walk a slice.
//   - Slices are a pointer, a length and a capacity. `append` grows them, `make`
//     with a capacity is how you stop them growing.
//   - The zero value is useful: a [3]int is three zeroes with no initialiser,
//     which is why the "highest" case needs no setup and the "lowest" case needs
//     one loop to fill in MaxInt.
package main

import (
	"bytes"
	"fmt"
	"math"
	"os"
	"slices"
	"time"
)

const input = "inputs/day01.txt"

// parseIDs turns the raw file into one int per run of digits.
//
// bytes.Count for the capacity, then a state machine over the bytes, exactly as
// in the other implementations: no strings, no allocation per line, and CRLF,
// blank lines and a missing final newline all fall out for free.
func parseIDs(raw []byte) []int {
	ids := make([]int, 0, bytes.Count(raw, []byte{'\n'})+1)

	value := 0
	inDigits := false

	for _, b := range raw {
		switch {
		case b >= '0' && b <= '9':
			value = value*10 + int(b-'0')
			inDigits = true
		case inDigits:
			ids = append(ids, value)
			value, inDigits = 0, false
		}
	}
	if inDigits {
		ids = append(ids, value)
	}

	return ids
}

// extremes multiplies the ids with the three highest (or lowest) counts.
//
// `lowest bool` is the Go answer to overloading: one function, and the direction
// of every comparison captured in `beats`. Ties keep the smaller id, because the
// walk is over sorted ids and a candidate must strictly beat the worst of three.
func extremes(ids []int, lowest bool) int {
	var pickedID, pickedCount [3]int

	if lowest {
		pickedCount = [3]int{math.MaxInt, math.MaxInt, math.MaxInt}
	}

	beats := func(count, worst int) bool {
		if lowest {
			return count < worst
		}
		return count > worst
	}

	for i := 0; i < len(ids); {
		id := ids[i]
		end := i + 1
		for end < len(ids) && ids[end] == id {
			end++
		}

		count := end - i
		if beats(count, pickedCount[2]) {
			slot := 2
			if beats(count, pickedCount[0]) {
				slot = 0
			} else if beats(count, pickedCount[1]) {
				slot = 1
			}

			for k := 2; k > slot; k-- {
				pickedID[k], pickedCount[k] = pickedID[k-1], pickedCount[k-1]
			}
			pickedID[slot], pickedCount[slot] = id, count
		}

		i = end
	}

	return pickedID[0] * pickedID[1] * pickedID[2]
}

// Each part does its own parse and sort, so that one part's cost means the same
// thing here as it does in C, Rust, Python and TypeScript.
func part1(raw []byte) int {
	ids := parseIDs(raw)
	slices.Sort(ids)
	return extremes(ids, false)
}

func part2(raw []byte) int {
	ids := parseIDs(raw)
	slices.Sort(ids)
	return extremes(ids, true)
}

func report(raw []byte) {
	fmt.Printf("day 01  part 1: %d  part 2: %d\n", part1(raw), part2(raw))
}

func check() int {
	example := []byte("57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n")

	most, least := part1(example), part2(example)
	wantMost, wantLeast := 76*57*43, 45*78*55

	status := "ok"
	if most != wantMost || least != wantLeast {
		status = "WRONG"
	}
	fmt.Println(most, least, status)

	if status == "ok" {
		return 0
	}
	return 1
}

func bench(raw []byte) {
	for _, part := range []struct {
		name  string
		solve func([]byte) int
	}{{"part 1", part1}, {"part 2", part2}} {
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
			fmt.Println("usage: day01 [--check | --bench]")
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
