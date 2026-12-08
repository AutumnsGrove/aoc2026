// Day 8 in Go.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day08.txt from the repository root, printing the same line as they do.
// Same algorithms as the Rust version, part 1 building the string and part 2
// jumping over it, so diffing this file against rust/src/days/day08.rs shows the
// two languages.
//
// Things that are Go here, and not Rust with different punctuation:
//
//   - The input is a key/value file, so it is read with `strings.Cut` and
//     `strconv.ParseUint`: three lines, three keys, and no scanner at all. Rust
//     hand-writes the walk over bytes because it parses inside the one-second
//     budget; Go's yardstick is allowed the standard library, because that is how
//     Go is written.
//   - `math.Sqrt` gives the starting guess for the step count, and two small
//     loops walk it to the exact answer. There is no integer square root in Go's
//     standard library, and a float64 holds 2^53 exactly, which is more than the
//     10^14 this puzzle asks about.
//   - Growing the string is `append(text, make([]byte, step)...)`: the block is
//     reserved zeroed, then filled backwards. Slicing past `cap` on the same line
//     as writing into it would need a second length variable; append says it once.
//   - `uint64` for every position, because the answer sits 10^14 letters in.
//
// Build: go build -o target/go/day08 ./day08
package main

import (
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
	"time"
)

const input = "inputs/day08.txt"

// Part 2's shift: the warden's new protocol adds a hundred trillion.
const later = 100_000_000_000_000

type parameters struct {
	seed   string
	start  uint64
	length uint64
}

func readParameters(raw string) (parameters, error) {
	var p parameters

	for _, line := range strings.Split(raw, "\n") {
		key, value, ok := strings.Cut(line, ":")
		if !ok {
			continue
		}

		value = strings.TrimSpace(value)
		switch strings.TrimSpace(key) {
		case "Seed":
			p.seed = value
		case "Password start":
			start, err := strconv.ParseUint(value, 10, 64)
			if err != nil {
				return p, fmt.Errorf("password start: %w", err)
			}
			p.start = start
		case "Password length":
			length, err := strconv.ParseUint(value, 10, 64)
			if err != nil {
				return p, fmt.Errorf("password length: %w", err)
			}
			p.length = length
		}
	}

	if p.seed == "" || p.start == 0 || p.length == 0 {
		return p, fmt.Errorf("%s is missing a parameter", input)
	}

	return p, nil
}

// The length after `steps` steps: the seed plus the triangle number
// 1+2+…+steps. That closed form is why part 2 never builds the string.
func lengthAfter(seed, steps uint64) uint64 {
	return seed + steps*(steps+1)/2
}

// The fewest steps after which the string holds `needed` letters.
func stepsFor(seed, needed uint64) uint64 {
	if needed <= seed {
		return 0
	}

	steps := uint64(math.Sqrt(float64(2 * (needed - seed))))

	for lengthAfter(seed, steps) < needed {
		steps++
	}
	for steps > 0 && lengthAfter(seed, steps-1) >= needed {
		steps--
	}

	return steps
}

// Part 1: the seed grown until it holds `needed` letters.
//
// Step N copies the N letters at positions N..2N-1 in reverse onto the end. The
// window is entirely behind `made`, so the block can be written where it is read.
func grow(seed string, needed uint64) []byte {
	text := make([]byte, 0, needed)
	text = append(text, seed...)

	for step := uint64(1); uint64(len(text)) < needed; step++ {
		made := uint64(len(text))
		last := 2*step - 2

		text = append(text, make([]byte, step)...)
		for offset := uint64(0); offset < step; offset++ {
			text[made+offset] = text[last-offset]
		}
	}

	return text
}

// The letter at index `at` (from 0) without building the string: find the step
// whose block holds it, map the index through that step's reversal, and ask again
// of the shorter string.
//
// That round trip divides the step count down fast: a letter in the newest block
// lands below index 2k, and 2k letters need only about 2*sqrt(k) steps, so
// 14 000 000 → 7 500 → 175 → 26 → 10 → 6 → 4 → 2 → 1. Nine rounds, not fourteen
// million, and nine rounds is why this is microseconds.
func letterAt(seed string, at uint64) byte {
	steps := stepsFor(uint64(len(seed)), at+1)

	for {
		if steps == 0 {
			return seed[at]
		}

		before := lengthAfter(uint64(len(seed)), steps-1)
		if at < before {
			// Older than this block: jump to the first string that holds it.
			steps = stepsFor(uint64(len(seed)), at+1)
			continue
		}

		at = 2*steps - 2 - (at - before)
		steps--
	}
}

// The password: `length` letters from `start`.
func part1(raw string) (string, error) {
	p, err := readParameters(raw)
	if err != nil {
		return "", err
	}

	last := p.start + p.length - 1
	text := grow(p.seed, last)

	return string(text[p.start-1 : last]), nil
}

// The same password with the start moved a hundred trillion letters out.
func part2(raw string) (string, error) {
	p, err := readParameters(raw)
	if err != nil {
		return "", err
	}

	first := p.start - 1 + later
	letters := make([]byte, p.length)

	for offset := uint64(0); offset < p.length; offset++ {
		letters[offset] = letterAt(p.seed, first+offset)
	}

	return string(letters), nil
}

// The worked example: `dceacbed`, and `edebcaac` once the start moves a hundred
// trillion letters out. Both come from the puzzle, which is what makes them ground
// truth rather than this file checking itself.
const example = "Seed: abcde\n" +
	"Password start: 60\n" +
	"Password length: 8\n"

func check() int {
	status := "ok"

	if got, err := part1(example); err != nil || got != "dceacbed" {
		fmt.Printf("part 1 example -> %q (want \"dceacbed\", err %v)\n", got, err)
		status = "WRONG"
	}

	if got, err := part2(example); err != nil || got != "edebcaac" {
		fmt.Printf("part 2 example -> %q (want \"edebcaac\", err %v)\n", got, err)
		status = "WRONG"
	}

	// The jump against the string it jumps over: 60 steps of the example seed is
	// 1 835 letters, and `letterAt` has to place every one of them.
	p, _ := readParameters(example)
	text := grow(p.seed, lengthAfter(uint64(len(p.seed)), 60))
	for at, want := range text {
		if got := letterAt(p.seed, uint64(at)); got != want {
			fmt.Printf("letter %d -> %q (want %q)\n", at, got, want)
			status = "WRONG"
			break
		}
	}

	fmt.Println(status)
	if status == "ok" {
		return 0
	}
	return 1
}

func bench(raw string) {
	best := func(name string, solve func(string) (string, error)) {
		var best time.Duration

		for run := 0; run < 200; run++ {
			started := time.Now()
			answer, err := solve(raw)
			elapsed := time.Since(started)

			if err != nil {
				fmt.Fprintln(os.Stderr, err)
				return
			}
			if answer == "" {
				fmt.Fprintln(os.Stderr, "no answer")
				return
			}

			if best == 0 || elapsed < best {
				best = elapsed
			}
		}

		fmt.Printf("best %d ns per solve (%s)\n", best.Nanoseconds(), name)
	}

	best("part 1", part1)
	best("part 2", part2)
}

func main() {
	if len(os.Args) > 1 {
		switch os.Args[1] {
		case "--help":
			fmt.Println("usage: day08 [--check | --bench]")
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
		bench(string(raw))
		return
	}

	first, err := part1(string(raw))
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
	second, err := part2(string(raw))
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}

	fmt.Printf("day 08  part 1: %s  part 2: %s\n", first, second)
}
