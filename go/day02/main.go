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

func report(raw []byte) {
	fmt.Printf("day 02  part 1: %d  part 2: —\n", totalDistance(raw))
}

func check() int {
	examples := []struct {
		program string
		want    uint64
	}{
		{"roygbv", 11},
		{"vbgyor", 30},
		{"vvvvvv", 35},
		{"obbvb", 16},
	}

	status := "ok"
	for _, example := range examples {
		got := totalDistance([]byte(example.program))
		if got != example.want {
			fmt.Printf("%s -> %d (want %d)\n", example.program, got, example.want)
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
	best := time.Duration(0)
	for run := 0; run < 200; run++ {
		started := time.Now()
		totalDistance(raw)
		elapsed := time.Since(started)
		if best == 0 || elapsed < best {
			best = elapsed
		}
	}
	fmt.Printf("best %d ns per solve (part 1)\n", best.Nanoseconds())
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
