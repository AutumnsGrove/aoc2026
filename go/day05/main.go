// Day 5 in Go.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day05.txt from the repository root, printing the same line as they do.
// Same algorithm as the Rust version on purpose — three rounds of breadth-first
// search from 0 over the values, every button applied to every value in the round
// before, duplicates dropped at the end — so diffing this file against
// rust/src/days/day05.rs shows the two languages.
//
// Things that are Go here, and not Rust with different punctuation:
//
//   - A button is a `button`, which is `func(uint64) uint64`. Go makes a closure
//     per button the obvious way to say "one of six things": the operand is
//     captured where it is parsed, and the search loop is then a call through a
//     slice of functions with no tag to switch on. Rust has to spell the six
//     shapes out in an enum.
//   - Digit rewriting is `strings.ReplaceAll` on the decimal text and
//     `strconv.FormatUint(v, 8)` for octal — the standard library is right there
//     and a convert-to-string-convert-back is a normal thing to write in Go.
//   - `slices.Sort` + `slices.Compact` for "sort and keep one of each"; the
//     sorting is the generic one, which for a few hundred values is fine.
//   - `--check` compares the sorted answer against the example's twenty-two
//     numbers, not only their sum, so a missing value and an extra one cannot
//     cancel out.
package main

import (
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
	"time"
)

const input = "inputs/day05.txt"

// presses is the depth of part 1's search: the puzzle asks for at most three.
const presses = 3

// limit is one past the largest value the screen can show: four digits, so
// 0..9999. A button that would go past it does nothing.
const limit = 10_000

// A button is a function from what the screen shows to what it shows next.
type button func(uint64) uint64

// number reads a run of ASCII digits. `[*11]` really does mean eleven.
func number(digits string) uint64 {
	v, err := strconv.ParseUint(digits, 10, 64)
	if err != nil {
		fmt.Fprintf(os.Stderr, "cannot read %q as a number: %v\n", digits, err)
		os.Exit(1)
	}
	return v
}

// readButton turns the text between a pair of brackets into a button.
//
// The digits are single characters, as the puzzle describes them (`[3]`,
// `[*11]`'s multiplier is the only multi-digit number), so `*` and `/` read
// their operand as a whole number and the arrow form reads one digit a side.
func readButton(body string) button {
	switch {
	case body == "oct":
		// The digits of the octal form, read back as decimal digits.
		return func(v uint64) uint64 {
			digits, err := strconv.ParseUint(strconv.FormatUint(v, 8), 10, 64)
			if err != nil {
				return 0
			}
			return digits
		}

	case body == "bksp":
		// 0 / 10 is 0, so "one digit or none" needs no special case.
		return func(v uint64) uint64 { return v / 10 }

	case strings.HasPrefix(body, "*"):
		factor := number(body[1:])
		return func(v uint64) uint64 { return v * factor }

	case strings.HasPrefix(body, "/"):
		divisor := number(body[1:])
		return func(v uint64) uint64 { return v / divisor }

	case strings.Contains(body, "->"):
		from, to, _ := strings.Cut(body, "->")
		return func(v uint64) uint64 {
			replaced := strings.ReplaceAll(strconv.FormatUint(v, 10), from, to)
			// A leading zero is not a number the screen would show, so the
			// text is read back as a number and "08" becomes 8.
			digits, err := strconv.ParseUint(replaced, 10, 64)
			if err != nil {
				return 0
			}
			return digits
		}

	default:
		digit := number(body)
		// A lone 0 is replaced rather than added to: no leading zeros.
		return func(v uint64) uint64 {
			if v == 0 {
				return digit
			}
			return v*10 + digit
		}
	}
}

// parse reads `[5] [*7] [1->9] [oct] ...`: find a `[`, find its `]`, read what is
// between. Anything outside a bracket — a space, a newline from a wrapped paste,
// a stray CR — is skipped by the same loop, so nothing is ever trimmed.
func parse(raw []byte) []button {
	buttons := make([]button, 0, 8)

	for i := 0; i < len(raw); i++ {
		if raw[i] != '[' {
			continue
		}

		start := i + 1
		end := start
		for end < len(raw) && raw[end] != ']' {
			end++
		}

		buttons = append(buttons, readButton(string(raw[start:end])))
		i = end
	}

	return buttons
}

// reachable is every value the screen can show in at most `presses` presses,
// sorted ascending and without duplicates.
func reachable(raw []byte, presses int) []uint64 {
	buttons := parse(raw)

	all := []uint64{0}
	frontier := []uint64{0}

	for round := 0; round < presses; round++ {
		next := make([]uint64, 0, len(frontier)*len(buttons))

		for _, v := range frontier {
			for _, b := range buttons {
				next = append(next, b(v))
			}
		}

		slices.Sort(next)
		next = slices.Compact(next)

		// Rounds are not filtered against earlier rounds: a value reached in
		// round 1 may be explored again in round 2, which only ever produces
		// values that three presses reach anyway. One dedup at the end is
		// simpler than keeping a sorted set in step by hand.
		all = append(all, next...)
		frontier = next
	}

	slices.Sort(all)
	return slices.Compact(all)
}

func part1(raw []byte) uint64 {
	var total uint64
	for _, v := range reachable(raw, presses) {
		total += v
	}
	return total
}

// part2 is the same walk, pressed until nothing new turns up.
//
// The screen can show 10 000 values, so "any number of presses" is a finite walk
// over 10 000 nodes: a bool per node answers "seen this?" without hashing, and the
// queue is the answer as well as the work, because a value is appended only when
// it is newly seen.
func part2(raw []byte) uint64 {
	buttons := parse(raw)

	seen := make([]bool, limit)
	queue := make([]uint64, 0, limit)
	queue = append(queue, 0)
	seen[0] = true

	var total uint64

	// `len(queue)` is re-read every iteration, which is how a queue grows under a
	// `for` in Go; no index variable to forget to increment.
	for head := 0; head < len(queue); head++ {
		value := queue[head]
		total += value

		for _, b := range buttons {
			next := b(value)
			// A button that would push past four digits does nothing, which is a
			// step back to the value we are standing on and so already seen.
			if next < limit && !seen[next] {
				seen[next] = true
				queue = append(queue, next)
			}
		}
	}

	return total
}

func report(raw []byte) {
	fmt.Printf("day 05  part 1: %d  part 2: %d\n", part1(raw), part2(raw))
}

// exampleValues is what the worked example is said to reach, in order.
var exampleValues = []uint64{
	0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891, 999,
}

func check() int {
	// Part 1's worked example: those buttons, and the 4268 they sum to.
	example := []byte("[9] [*9] [/2] [1->9] [oct] [bksp]")

	status := "ok"

	sum := uint64(0)
	for _, v := range exampleValues {
		sum += v
	}

	got := reachable(example, presses)
	if !slices.Equal(got, exampleValues) {
		fmt.Printf("part 1 example reaches %v (want %v)\n", got, exampleValues)
		status = "WRONG"
	}
	if total := part1(example); total != 4268 {
		fmt.Printf("part 1 example -> %d (want 4268)\n", total)
		status = "WRONG"
	}
	if sum != 4268 {
		fmt.Printf("the example list itself sums to %d, which is not 4268\n", sum)
		status = "WRONG"
	}

	// Part 2's example is the same six buttons searched to exhaustion: the puzzle
	// says those values sum to 35 332 647.
	if all := part2(example); all != 35332647 {
		fmt.Printf("part 2 example -> %d (want 35332647)\n", all)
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
			fmt.Println("usage: day05 [--check | --bench]")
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
