// Day 4 in Go.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day04.txt from the repository root, printing the same line as they do.
// Same algorithm as the Rust version on purpose — part 1 walks the period of each
// short barcode with a bitmask per residue class; part 2 glues the document into
// one long barcode and rejects a period by the first *distance* that is a
// multiple of it and carries two different known colors — so diffing this file
// against rust/src/days/day04.rs shows the two languages.
//
// Things that are Go here, and not Rust with different punctuation:
//
//   - `shortest` takes the mask slice from the caller and reslices it per period
//     (`masks[:period]`), which is how Go spells "the first period bytes of this
//     buffer". No `&mut` borrow, no lifetime.
//   - `conflicts` takes the barcode and the distance and returns a plain bool;
//     the memo is a `[]uint8` of 0/1/2 rather than an `Option<bool>`, because Go
//     has no cheap way to say "not asked yet" other than zero.
//   - The colors are a `switch` with a default of 0, and every helper returns the
//     value rather than an error: nothing here can fail except the file read.
package main

import (
	"fmt"
	"os"
	"time"
)

const input = "inputs/day04.txt"

// color is one bit per color, and zero for `?` (or anything else unreadable).
//
// A 256-entry array and not a switch: Go compiles a switch on a byte into a
// jump table, and a jump is a branch the CPU has to predict from bytes it has
// not looked at yet. The array is one load, and the value is already the answer.
var colorTable = func() [256]byte {
	var table [256]byte
	table['r'] = 1 << 0
	table['o'] = 1 << 1
	table['y'] = 1 << 2
	table['g'] = 1 << 3
	table['b'] = 1 << 4
	table['v'] = 1 << 5
	return table
}()

func color(c byte) byte {
	return colorTable[c]
}

// shortest is the fewest instructions that print one barcode; `masks` is scratch
// space of at least len(line) bytes, owned by the caller.
func shortest(line []byte, masks []byte) uint64 {
	for period := 1; period <= len(line); period++ {
		classes := masks[:period]
		for i := range classes {
			classes[i] = 0
		}

		residue := 0
		fits := true

		for _, c := range line {
			classes[residue] |= color(c)

			// More than one bit set means two colors claimed the same
			// instruction. `?` set no bit, so it never trips this.
			if classes[residue]&(classes[residue]-1) != 0 {
				fits = false
				break
			}

			residue++
			if residue == period {
				residue = 0
			}
		}

		if fits {
			return uint64(period)
		}
	}

	// Unreachable: period = len(line) always fits.
	return uint64(len(line))
}

func part1(raw []byte) uint64 {
	longest := 0
	for i, run := 0, 0; i < len(raw); i++ {
		if raw[i] == '\n' {
			if run > longest {
				longest = run
			}
			run = 0
		} else {
			run++
		}
	}

	masks := make([]byte, longest)

	var total uint64
	start := 0

	for i := 0; i <= len(raw); i++ {
		if i == len(raw) || raw[i] == '\n' {
			if i > start {
				total += shortest(raw[start:i], masks)
			}
			start = i + 1
		}
	}

	return total
}

// conflicts reports whether a pair of known, different colors sits exactly
// `distance` apart. With the barcode mapped to one bit per color, "known" is
// "not zero".
//
// The two views (`front`, `back`) and `range` instead of `bar[i]` and
// `bar[i+distance]` were measured both ways: part 2 read 324, 328 and 331 us with
// indexes and 317, 319 and 327 with the views. That is one number, not two, so
// this is the version that reads better, not a faster one — and the ~3x over C on
// part 2 is therefore not the second bounds check. It was not chased further.
func conflicts(bar []byte, distance int) bool {
	front := bar[:len(bar)-distance]
	back := bar[distance:]

	for i, a := range front {
		b := back[i]
		if a != 0 && b != 0 && a != b {
			return true
		}
	}

	return false
}

func part2(raw []byte) uint64 {
	bar := make([]byte, 0, len(raw))
	for _, c := range raw {
		if c != '\n' && c != '\r' {
			bar = append(bar, color(c))
		}
	}

	n := len(bar)
	if n == 0 {
		return 0
	}

	// memo[d]: 0 = distance not asked about yet, 1 = clean, 2 = conflicts.
	memo := make([]byte, n+1)

	for period := 1; period <= n; period++ {
		fits := true

		// Two positions share a residue class exactly when their distance is a
		// multiple of the period, so one conflicting multiple rules it out.
		for multiple := period; multiple < n; multiple += period {
			bad := memo[multiple] == 2
			if memo[multiple] == 0 {
				bad = conflicts(bar, multiple)
				if bad {
					memo[multiple] = 2
				} else {
					memo[multiple] = 1
				}
			}

			if bad {
				fits = false
				break
			}
		}

		if fits {
			return uint64(period)
		}
	}

	return uint64(n)
}

func report(raw []byte) {
	fmt.Printf("day 04  part 1: %d  part 2: %d\n", part1(raw), part2(raw))
}

func check() int {
	// Part 1's worked example: the six short barcodes, and the 16 they total.
	part1Example := []byte("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n")

	// Part 2's: the same document rewritten with stray newlines — as one barcode
	// it needs 16 instructions.
	part2Example := []byte("rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n" +
		"?y??v?or\n????r?o\n??\n?????\n?r??v?r\n")

	status := "ok"
	if got := part1(part1Example); got != 16 {
		fmt.Printf("part 1 example -> %d (want 16)\n", got)
		status = "WRONG"
	}
	if got := part2(part2Example); got != 16 {
		fmt.Printf("part 2 example -> %d (want 16)\n", got)
		status = "WRONG"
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
			fmt.Println("usage: day04 [--check | --bench]")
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
