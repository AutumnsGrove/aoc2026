// Day 7 in Go.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day07.txt from the repository root, printing the same line as they do.
// Same algorithm as the Rust version on purpose — the instructions are three
// kinds of equation between named points, and the answer comes from sweeping all
// of them until a sweep learns nothing new — so diffing this file against
// rust/src/days/day07.rs shows the two languages.
//
// Things that are Go here, and not Rust with different punctuation:
//
//   - A name is a `string` key into a `map[string]int`, and the document is read
//     with `strings.Fields`, which is the standard library doing what Rust's
//     hand-written word scanner does. Go's own idioms are allowed to be short
//     when they are the idiom; the point of the yardstick is to see what
//     ordinary Go costs, not to rebuild Rust in it.
//   - A point is `struct{ x, y int }` with a `known` flag beside it in a slice
//     indexed by the name's row — no `*point` pointer per location, and no
//     `map[string]point` lookup inside the sweep.
//   - The three kinds of rule are one struct with a `kind` field and three
//     `switch` arms, rather than an interface. An interface here would buy
//     nothing and cost a dynamic dispatch per rule per sweep.
//   - The rules are read from the words in order: the third word says which
//     shape the line is, and that shape says how many words follow. That is why
//     there is no per-line splitting at all.
//
// Build: go build -o target/go/day07 ./day07
package main

import (
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
	"time"
)

const input = "inputs/day07.txt"

type point struct {
	x, y int
}

type kind int

const (
	// `NAME is at x,y`
	anchored kind = iota
	// `NAME is dx,dy from base`
	offset
	// `NAME is between first and second`
	midway
)

type rule struct {
	kind kind
	name int
	// The base of an offset, or the first end of a midpoint.
	other int
	// The second end of a midpoint.
	second int
	// The offset of an offset rule, or the coordinates of an anchor.
	dx, dy int
}

// document is the whole instruction sheet: names to rows, and every rule.
type document struct {
	names []string
	rows  map[string]int
	rules []rule
}

// row returns the row of `name`, adding it if the document has not named it.
func (d *document) row(name string) int {
	if row, seen := d.rows[name]; seen {
		return row
	}

	d.rows[name] = len(d.names)
	d.names = append(d.names, name)
	return len(d.names) - 1
}

// pair splits `123,456` or `-2,+8` into its two numbers. `strconv.Atoi`
// understands both signs, so `+17` needs nothing special.
func pair(word string) (int, int) {
	comma := strings.IndexByte(word, ',')
	if comma < 0 {
		fmt.Fprintln(os.Stderr, "an offset with no comma:", word)
		os.Exit(1)
	}

	first, _ := strconv.Atoi(word[:comma])
	second, _ := strconv.Atoi(word[comma+1:])
	return first, second
}

func parse(raw []byte) *document {
	words := strings.Fields(string(raw))
	d := &document{
		names: make([]string, 0, 1024),
		rows:  make(map[string]int, 1024),
		rules: make([]rule, 0, len(words)/4),
	}

	// The third word of a line says which shape it is, and the shape says how
	// many words follow — so the lines are read as one stream of words, with no
	// per-line splitting at all.
	for i := 0; i < len(words); {
		name := d.row(words[i])
		shape := words[i+2]
		i += 3

		switch {
		case shape == "at":
			dx, dy := pair(words[i])
			d.rules = append(d.rules, rule{kind: anchored, name: name, dx: dx, dy: dy})
			i++

		case shape == "between":
			first := d.row(words[i])
			second := d.row(words[i+2])
			d.rules = append(d.rules, rule{kind: midway, name: name, other: first, second: second})
			i += 3

		default:
			// The offset is the third word; `from` and the base follow it.
			dx, dy := pair(shape)
			base := d.row(words[i+1])
			d.rules = append(d.rules, rule{kind: offset, name: name, other: base, dx: dx, dy: dy})
			i += 2
		}
	}

	return d
}

// locate sweeps every rule until a sweep learns nothing, and hands back each
// location that got pinned down, plus which ones did. An undetermined location
// is the example's `H`: `G is +0,-0 from H` says nothing about where either one
// is, and the puzzle's warning about "extra unrelated instructions" means
// exactly this.
//
// Each rule is read in both directions: the chain from an anchor to the shovel
// runs both ways.
func (d *document) locate() ([]point, []bool) {
	known := make([]bool, len(d.names))
	at := make([]point, len(d.names))

	for learned := true; learned; {
		learned = false

		for _, r := range d.rules {
			switch r.kind {
			case anchored:
				if !known[r.name] {
					at[r.name] = point{r.dx, r.dy}
					known[r.name] = true
					learned = true
				}

			case offset:
				if !known[r.name] && known[r.other] {
					at[r.name] = point{at[r.other].x + r.dx, at[r.other].y + r.dy}
					known[r.name] = true
					learned = true
				} else if known[r.name] && !known[r.other] {
					at[r.other] = point{at[r.name].x - r.dx, at[r.name].y - r.dy}
					known[r.other] = true
					learned = true
				}

			case midway:
				switch {
				case !known[r.name] && known[r.other] && known[r.second]:
					at[r.name] = point{
						(at[r.other].x + at[r.second].x) / 2,
						(at[r.other].y + at[r.second].y) / 2,
					}
					known[r.name] = true
					learned = true
				case known[r.name] && known[r.other] && !known[r.second]:
					at[r.second] = point{
						2*at[r.name].x - at[r.other].x,
						2*at[r.name].y - at[r.other].y,
					}
					known[r.second] = true
					learned = true
				case known[r.name] && !known[r.other] && known[r.second]:
					at[r.other] = point{
						2*at[r.name].x - at[r.second].x,
						2*at[r.name].y - at[r.second].y,
					}
					known[r.other] = true
					learned = true
				}
			}
		}
	}

	return at, known
}

// where is the position the instructions give `name`.
func (d *document) where(name string) point {
	at, known := d.locate()

	row, named := d.rows[name]
	if !named {
		fmt.Fprintln(os.Stderr, "the instructions never mention", name)
		os.Exit(1)
	}
	if !known[row] {
		fmt.Fprintln(os.Stderr, "the instructions do not pin down", name)
		os.Exit(1)
	}

	return at[row]
}

// part1 is the coordinates of SHOVEL.
func part1(raw []byte) (int, int) {
	found := parse(raw).where("SHOVEL")
	return found.x, found.y
}

// part2 is the coordinates of the X, out of the linear system the rules make.
//
// The sweep in part 1 cannot get there: every rule around X has two unknowns, so
// no rule can be turned around on its own. Together they are still equations, so
// the document becomes `A x = b` and Gauss-Jordan solves it. Only the locations
// the rules connect to X belong in the matrix — the document is 92 separate
// graphs, and the rest is the "extra unrelated instructions" — and both
// coordinates share one elimination, because the coefficients are the same and
// only the answers differ.
//
// Two guards keep `float64` honest: X's row must have no free column left in it
// (that is what "the instructions determine this location" means), and the answer
// must land on a whole number.
func part2(raw []byte) (int, int) {
	d := parse(raw)

	// Which locations the rules connect: union-find over name rows, because
	// "connected" is exactly the test for belonging to this system.
	parent := make([]int, len(d.names))
	for i := range parent {
		parent[i] = i
	}
	var find func(int) int
	find = func(name int) int {
		for parent[name] != name {
			parent[name] = parent[parent[name]]
			name = parent[name]
		}
		return name
	}
	join := func(a, b int) {
		a, b = find(a), find(b)
		if a != b {
			parent[a] = b
		}
	}

	for _, r := range d.rules {
		switch r.kind {
		case offset:
			join(r.name, r.other)
		case midway:
			join(r.name, r.other)
			join(r.name, r.second)
		}
	}

	wanted, named := d.rows["X"]
	if !named {
		fmt.Fprintln(os.Stderr, "the instructions never mention X")
		os.Exit(1)
	}

	root := find(wanted)
	column := make([]int, len(d.names))
	for i := range column {
		column[i] = -1
	}
	width := 0
	for name := range d.names {
		if find(name) == root {
			column[name] = width
			width++
		}
	}

	matrix := make([][]float64, 0, len(d.rules))
	for _, r := range d.rules {
		here := column[r.name]
		if here < 0 {
			continue // another component: not this system
		}

		row := make([]float64, width+2)

		switch r.kind {
		case anchored:
			row[here] = 1
			row[width] = float64(r.dx)
			row[width+1] = float64(r.dy)
		case offset:
			row[here] = 1
			row[column[r.other]] = -1
			row[width] = float64(r.dx)
			row[width+1] = float64(r.dy)
		case midway:
			row[here] = 2
			row[column[r.other]] = -1
			row[column[r.second]] = -1
		}

		matrix = append(matrix, row)
	}

	// Gauss-Jordan with column pivoting. The rows are dense but almost entirely
	// zeros, so the `if` inside the row loop skips nearly all the work: that
	// sparsity, not the size, is what makes this milliseconds instead of seconds.
	pivotRow := make([]int, width)
	for i := range pivotRow {
		pivotRow[i] = -1
	}
	pivots := 0

	for col := 0; col < width; col++ {
		found := -1
		for k := pivots; k < len(matrix); k++ {
			if cell := matrix[k][col]; cell > 1e-9 || cell < -1e-9 {
				found = k
				break
			}
		}
		if found < 0 {
			continue // a free column: no rule decides this location
		}

		matrix[pivots], matrix[found] = matrix[found], matrix[pivots]

		pivot := matrix[pivots][col]
		for j := col; j < width+2; j++ {
			matrix[pivots][j] /= pivot
		}

		for k := range matrix {
			factor := matrix[k][col]
			if k == pivots || (factor < 1e-12 && factor > -1e-12) {
				continue
			}
			for j := col; j < width+2; j++ {
				matrix[k][j] -= factor * matrix[pivots][j]
			}
		}

		pivotRow[col] = pivots
		pivots++
	}

	// A row of zeros with a non-zero answer is a document that contradicts itself.
	for k := pivots; k < len(matrix); k++ {
		empty := true
		for col := 0; col < width; col++ {
			if cell := matrix[k][col]; cell > 1e-9 || cell < -1e-9 {
				empty = false
			}
		}
		if empty && matrix[k][width] != 0 {
			fmt.Fprintln(os.Stderr, "the instructions contradict each other")
			os.Exit(1)
		}
	}

	if pivotRow[column[wanted]] < 0 {
		fmt.Fprintln(os.Stderr, "the instructions do not pin down the X")
		os.Exit(1)
	}

	answer := matrix[pivotRow[column[wanted]]]
	for col := 0; col < width; col++ {
		if pivotRow[col] < 0 && (answer[col] > 1e-9 || answer[col] < -1e-9) {
			fmt.Fprintln(os.Stderr, "the X is not determined: its row still leans on a free column")
			os.Exit(1)
		}
	}

	x, y := math.Round(answer[width]), math.Round(answer[width+1])
	if math.Abs(answer[width]-x) > 1e-6 || math.Abs(answer[width+1]-y) > 1e-6 {
		fmt.Fprintln(os.Stderr, "the answer is not a whole number")
		os.Exit(1)
	}

	return int(x), int(y)
}

// The worked example, and its answer: 10185,13797.
var example = []byte("A is at 10606,13707\n" +
	"B is +17,-161 from A\n" +
	"C is -91,+60 from D\n" +
	"E is at 10379,13888\n" +
	"G is +0,-0 from H\n" +
	"SHOVEL is between F and C\n" +
	"F is at 9960,13817\n" +
	"D is between E and B\n")

func check() int {
	status := "ok"

	if x, y := part1(example); x != 10185 || y != 13797 {
		fmt.Printf("part 1 example -> %d,%d (want 10185,13797)\n", x, y)
		status = "WRONG"
	}

	// The unrelated instructions must stay unknown rather than default to 0,0.
	d := parse(example)
	_, known := d.locate()
	if row, seen := d.rows["H"]; seen && known[row] {
		fmt.Println("H was invented out of nothing")
		status = "WRONG"
	}

	// Part 2's example: every rule around the X has two unknowns, so the sweep
	// gives up there and only the algebra answers. 3X = 2P + R = 12,6 puts the X
	// at 4,2.
	knot := []byte("P is at 0,0\n" +
		"R is at 12,6\n" +
		"Q is between R and X\n" +
		"X is between P and Q\n")
	if x, y := part2(knot); x != 4 || y != 2 {
		fmt.Printf("part 2 example -> %d,%d (want 4,2)\n", x, y)
		status = "WRONG"
	}

	fmt.Println(status)
	if status == "ok" {
		return 0
	}
	return 1
}

func bench(raw []byte) {
	best := func(name string, solve func([]byte) uint64) {
		var best time.Duration

		for run := 0; run < 200; run++ {
			started := time.Now()
			solve(raw)
			elapsed := time.Since(started)

			if best == 0 || elapsed < best {
				best = elapsed
			}
		}

		fmt.Printf("best %d ns per solve (%s)\n", best.Nanoseconds(), name)
	}

	// Both answers are pairs, so the timing loop packs them into one number to
	// keep the call alive; `report` prints the pairs and `--check` proves them.
	best("part 1", func(raw []byte) uint64 {
		x, y := part1(raw)
		return uint64(x)<<32 | uint64(y)
	})
	best("part 2", func(raw []byte) uint64 {
		x, y := part2(raw)
		return uint64(x)<<32 | uint64(y)
	})
}

func main() {
	if len(os.Args) > 1 {
		switch os.Args[1] {
		case "--help":
			fmt.Println("usage: day07 [--check | --bench]")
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

	x, y := part1(raw)
	first, second := part2(raw)
	fmt.Printf("day 07  part 1: %d,%d  part 2: %d,%d\n", x, y, first, second)
}
