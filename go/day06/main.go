// Day 6 in Go.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day06.txt from the repository root, printing the same line as they do.
// Same algorithm as the Rust version on purpose — the wires are adjacency lists,
// two breadth-first searches from a corner give every light a (row, column), and
// part 2 picks which of the eight ways up the grid the three anchor lights say it
// is — so diffing this file against rust/src/days/day06.rs shows the two
// languages.
//
// Things that are Go here, and not Rust with different punctuation:
//
//   - The grid is a struct with methods: `neighbours` returns a sub-slice of one
//     flat edge array, which is Go's own idea of a zero-copy range — no index
//     and no length passed around by hand.
//   - `for _, byte := range raw` over a `[]byte` already gives a `byte`, so the
//     digit test is `byte >= '0' && byte <= '9'` with not one cast in it. Rust
//     has to say `is_ascii_digit` on a `u8` for the same effect.
//   - A missing light is `^uint32(0)`, and the two coordinate slices are indexed
//     by light ID: no Option, no map, just the array an ID deserves.
//   - The three anchors are `[3][2]int`, an array and not a slice, because the
//     count is part of what the puzzle says and a slice would pretend otherwise.
//   - `part2` returns the pair, and the caller prints it: Go has multiple return
//     values, so an answer that is two numbers needs no new type.
package main

import (
	"fmt"
	"os"
	"time"
)

const input = "inputs/day06.txt"

// A grid is the wiring diagram: `edges[starts[id]:starts[id+1]]` are the
// neighbours of light `id`, in one flat array rather than a slice per light.
type grid struct {
	starts []uint32
	edges  []uint32
}

// unreached is the distance of a light the search has not got to yet. Any value
// no real distance can take will do.
const unreached uint32 = ^uint32(0)

// parse reads every wire into one flat array of ends: `pairs[2k]` and
// `pairs[2k+1]` are the two ends of wire k.
//
// One pass over the bytes, one branch each: a digit extends the number being
// read, a dash means "that number was the light at the start of the line", and
// any other byte ends a number, which makes it a neighbour. The comma and the
// newline are both "any other byte", which is why nothing is trimmed.
func parse(raw []byte) []uint32 {
	pairs := make([]uint32, 0, len(raw)/3)

	number := uint32(0)
	light := uint32(0)

	for _, byte := range raw {
		switch {
		case byte >= '0' && byte <= '9':
			number = number*10 + uint32(byte-'0')
		case byte == '-':
			light = number
			number = 0
		case number != 0:
			pairs = append(pairs, light, number)
			number = 0
		}
	}

	return pairs
}

// newGrid counts the degrees, prefix-sums them into offsets, and places each wire
// twice — once for each end, because a wire has no direction.
func newGrid(raw []byte) *grid {
	pairs := parse(raw)

	size := uint32(0)
	for _, id := range pairs {
		if id > size {
			size = id
		}
	}
	size++

	starts := make([]uint32, size+1)
	for _, id := range pairs {
		starts[id+1]++
	}
	for id := uint32(1); id <= size; id++ {
		starts[id] += starts[id-1]
	}

	cursor := make([]uint32, size)
	copy(cursor, starts)

	edges := make([]uint32, len(pairs))
	for k := 0; k+1 < len(pairs); k += 2 {
		a, b := pairs[k], pairs[k+1]

		edges[cursor[a]] = b
		cursor[a]++
		edges[cursor[b]] = a
		cursor[b]++
	}

	return &grid{starts: starts, edges: edges}
}

// lights is how many IDs the input uses: valid IDs are 0 .. lights-1.
func (g *grid) lights() uint32 {
	return uint32(len(g.starts) - 1)
}

func (g *grid) degree(id uint32) uint32 {
	return g.starts[id+1] - g.starts[id]
}

func (g *grid) neighbours(id uint32) []uint32 {
	return g.edges[g.starts[id]:g.starts[id+1]]
}

// distances is breadth-first from `from` into `dist`, and returns the light that
// came out furthest away. In breadth-first order the last light discovered is
// one of the furthest, so nothing has to be compared.
func (g *grid) distances(from uint32, dist []uint32) uint32 {
	for i := range dist {
		dist[i] = unreached
	}
	dist[from] = 0

	queue := make([]uint32, 0, len(dist))
	queue = append(queue, from)

	furthest := from

	for head := 0; head < len(queue); head++ {
		light := queue[head]
		next := dist[light] + 1

		for _, neighbour := range g.neighbours(light) {
			if dist[neighbour] == unreached {
				dist[neighbour] = next
				furthest = neighbour
				queue = append(queue, neighbour)
			}
		}
	}

	return furthest
}

// A board is the grid with every light given a (row, column), in a frame the
// corners define: one corner is (0,0) and the corner `m` steps along one edge is
// (0,m).
type board struct {
	rows    []int
	columns []int
	// across is corner to opposite corner in steps: 2m when the grid is m+1
	// lights on a side.
	across int
}

func newBoard(raw []byte) *board {
	g := newGrid(raw)
	lights := g.lights()

	distFirst := make([]uint32, lights)
	distBeside := make([]uint32, lights)

	// A light touching exactly two others is a corner of the square.
	corners := make([]uint32, 0, 4)
	for id := uint32(0); id < lights; id++ {
		if g.degree(id) == 2 {
			corners = append(corners, id)
		}
	}
	if len(corners) != 4 {
		fmt.Fprintln(os.Stderr, "the wires do not form a square grid")
		os.Exit(1)
	}

	far := g.distances(corners[0], distFirst)
	across := int(distFirst[far])
	m := across / 2

	beside := corners[0]
	for _, corner := range corners[1:] {
		if int(distFirst[corner]) == m {
			beside = corner
			break
		}
	}
	g.distances(beside, distBeside)

	b := &board{
		rows:    make([]int, lights),
		columns: make([]int, lights),
		across:  across,
	}

	for id := uint32(0); id < lights; id++ {
		if distFirst[id] == unreached {
			b.rows[id], b.columns[id] = -1, -1
			continue
		}

		// `row + column` plus `row + (m - column)` is `2 * row + m`.
		row := (int(distFirst[id]) + int(distBeside[id]) - m) / 2
		b.rows[id] = row
		b.columns[id] = int(distFirst[id]) - row
	}

	return b
}

// symmetries is the eight ways to turn a square over and around: four rotations
// and four reflections, as `{swap the axes, sign of the first, sign of the
// second}`. Nothing else maps a square grid onto itself.
var symmetries = [8][3]int{
	{0, 1, 1}, {0, 1, -1}, {0, -1, 1}, {0, -1, -1},
	{1, 1, 1}, {1, 1, -1}, {1, -1, 1}, {1, -1, -1},
}

func turn(symmetry [3]int, row, column int) (int, int) {
	if symmetry[0] == 1 {
		return symmetry[1] * column, symmetry[2] * row
	}
	return symmetry[1] * row, symmetry[2] * column
}

// orient is where light `wanted` lands once lights 1, 2 and 3 sit on `anchors`.
//
// One anchor fixes where the grid sits, once the turn is chosen; the other two
// are what choose the turn, because only one of the eight puts all three there.
func (b *board) orient(wanted int, anchors [3][2]int) (int, int) {
	for _, symmetry := range symmetries {
		x, y := turn(symmetry, b.rows[1], b.columns[1])
		shiftX := anchors[0][0] - x
		shiftY := anchors[0][1] - y

		placed := func(light int) (int, int) {
			x, y := turn(symmetry, b.rows[light], b.columns[light])
			return x + shiftX, y + shiftY
		}

		if x, y := placed(2); x != anchors[1][0] || y != anchors[1][1] {
			continue
		}
		if x, y := placed(3); x != anchors[2][0] || y != anchors[2][1] {
			continue
		}

		return placed(wanted)
	}

	fmt.Fprintln(os.Stderr, "no orientation puts lights 1, 2 and 3 where the puzzle says")
	os.Exit(1)
	return 0, 0
}

// part1 is the ID of the light in the middle of the grid.
func part1(raw []byte) uint64 {
	b := newBoard(raw)
	middle := b.across / 4

	for id := range b.rows {
		if b.rows[id] == middle && b.columns[id] == middle {
			return uint64(id)
		}
	}

	fmt.Fprintln(os.Stderr, "the grid has no middle light")
	os.Exit(1)
	return 0
}

// Light 1 at 47,30, light 2 at 29,59, light 3 at 56,35.
var anchors = [3][2]int{{47, 30}, {29, 59}, {56, 35}}

// part2 is the coordinates of light 2026 once the grid is the right way up.
func part2(raw []byte) (int, int) {
	return newBoard(raw).orient(2026, anchors)
}

func report(raw []byte) {
	x, y := part2(raw)
	fmt.Printf("day 06  part 1: %d  part 2: %d,%d\n", part1(raw), x, y)
}

// The worked example, and both of its answers: the middle light is 6, and with
// light 1 at 11,20, light 2 at 10,22 and light 3 at 12,20, light 7 is at 12,22.
var example = []byte("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n")

func check() int {
	status := "ok"

	if middle := part1(example); middle != 6 {
		fmt.Printf("part 1 example -> %d (want 6)\n", middle)
		status = "WRONG"
	}

	exampleAnchors := [3][2]int{{11, 20}, {10, 22}, {12, 20}}
	if x, y := newBoard(example).orient(7, exampleAnchors); x != 12 || y != 22 {
		fmt.Printf("part 2 example -> %d,%d (want 12,22)\n", x, y)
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

	best("part 1", part1)
	// Part 2's answer is a pair, so the timing loop packs it into one number to
	// keep the call alive; `report` prints the pair and `--check` proves it.
	best("part 2", func(raw []byte) uint64 {
		x, y := part2(raw)
		return uint64(x)<<32 | uint64(y)
	})
}

func main() {
	if len(os.Args) > 1 {
		switch os.Args[1] {
		case "--help":
			fmt.Println("usage: day06 [--check | --bench]")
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
