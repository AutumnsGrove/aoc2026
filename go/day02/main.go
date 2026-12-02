// Day 2 in Go.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day02.txt from the repository root, printing the same line as they do.
// Same algorithm as the Rust version on purpose — a colour table, a distance
// table, one pass — so diffing this file against rust/src/days/day02.rs shows the
// two languages rather than two different solutions.
//
// Things that are Go here, and not Rust with different punctuation:
//
//   - Arrays are values. `var dist = [6][6]int{...}` is a copy of a 36-int
//     literal, laid out inline as 288 bytes; a `[...][...]int` with no length
//     gets its size counted by the compiler, `[6][6]` with a length gets checked.
//   - The letter table is a [256]int filled in a package-level var block: Go
//     cannot compute a constant array in the language the way Rust's `const {}`
//     block does, so this is a one-time cost paid at start-up, and it is honest
//     to say so instead of hiding it in a sync.Once.
//   - `for i := 0; i < len(raw); i++` over bytes, and a `uint64` total, because
//     the sum runs into the thousands and `int` would be wasteful to reason about.
package main

import (
	"fmt"
	"os"
	"time"
)

const input = "inputs/day02.txt"

// notAColour is what every byte that is not roygbv maps to: newlines, a stray
// CR, and anything else the input might grow.
const notAColour = 6

var color = func() [256]int {
	var table [256]int
	for i := range table {
		table[i] = notAColour
	}
	for i, c := range "roygbv" {
		table[c] = i
	}
	return table
}()

// dist[from][to] is the number of steps forward, with zero read as a full lap.
var dist = [6][6]int{
	{6, 1, 2, 3, 4, 5},
	{5, 6, 1, 2, 3, 4},
	{4, 5, 6, 1, 2, 3},
	{3, 4, 5, 6, 1, 2},
	{2, 3, 4, 5, 6, 1},
	{1, 2, 3, 4, 5, 6},
}

// totalDistance walks the program. The robot starts on red (colour 0) and always
// stops on the colour it was asked for, so there is no absolute position to keep.
func totalDistance(raw []byte) uint64 {
	var total uint64
	at := 0

	for i := 0; i < len(raw); i++ {
		to := color[raw[i]]
		if to == notAColour {
			continue
		}
		total += uint64(dist[at][to])
		at = to
	}

	return total
}

// countColours is the multiset of letters in the program, one int per colour.
func countColours(raw []byte) [6]int {
	var counts [6]int

	for i := 0; i < len(raw); i++ {
		if c := color[raw[i]]; c != notAColour {
			counts[c]++
		}
	}

	return counts
}

// greedyDistance spends every letter, always taking the colour that moves
// furthest. From a waypoint of colour `at` that is `at` itself (6 steps), then
// `at-1` (5), then `at-2` (4), so the search is a backwards walk over six
// counters and stops at the first that is not zero.
func greedyDistance(raw []byte) uint64 {
	counts := countColours(raw)
	letters := 0
	for _, c := range counts {
		letters += c
	}

	total := uint64(0)
	at := 0

	for hop := 0; hop < letters; hop++ {
		step := 0
		for counts[(at+6-step)%6] == 0 {
			step++
		}

		to := (at + 6 - step) % 6
		counts[to]--
		total += uint64(dist[at][to])
		at = to
	}

	return total
}

func report(raw []byte) {
	fmt.Printf("day 02  part 1: %d  part 2: %d\n", totalDistance(raw), greedyDistance(raw))
}

func check() int {
	examples := []struct {
		program    string
		given      uint64
		rearranged uint64
	}{
		{"roygbv", 11, 31},
		{"vbgyor", 30, 31},
		{"vvvvvv", 35, 35},
		{"obbvb", 16, 25},
		{"rybryb", 16, 32},
		{"vrvbvg", 21, 33},
		{"groovyyoyo", 37, 55},
		{"roygbvroygbvroygbv", 23, 103},
	}

	status := "ok"
	for _, example := range examples {
		raw := []byte(example.program)
		given, rearranged := totalDistance(raw), greedyDistance(raw)
		if given != example.given || rearranged != example.rearranged {
			fmt.Printf("%s -> %d/%d (want %d/%d)\n", example.program, given,
				rearranged, example.given, example.rearranged)
			status = "WRONG"
		}
	}
	fmt.Println(status)

	if status == "ok" {
		return 0
	}
	return 1
}

func bench(raw []byte) {
	for _, part := range []struct {
		name  string
		solve func([]byte) uint64
	}{{"part 1", totalDistance}, {"part 2", greedyDistance}} {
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
			fmt.Println("usage: day02 [--check | --bench]")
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
