// Day 9 in Go.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day09.txt from the repository root, printing the same line as they do.
// Same algorithms as the Rust version — one local rule for part 1, then a search
// for the single closed loop of part 2 — so diffing this file against
// rust/src/days/day09.rs shows the two languages.
//
// Things that are Go here, and not Rust with different punctuation:
//
//   - A tile is a `byte` index into the four tables below, `damaged` and
//     `obstruction` included, so "what does this neighbour allow" is an array
//     index rather than a match arm. The tables are built once in `init`.
//   - The solver is a struct with methods and a `[]uint32` worklist, and the
//     search recurses. Go's recursion on slices is cheap enough that the code
//     can say what it means instead of managing an explicit stack.
//   - The undo log is two slices of small structs. Go has no generics worth
//     spending here, so `changes` and `links` are the two concrete types.
//   - `bits.OnesCount8` is the "how many candidates are left" test and
//     `x & -x` picks the lowest set bit — the two idioms the search is built out
//     of, exactly as in the Python version.
//
// Part 2 costs about 5 ms here against 1.3 ms in Rust, with the same algorithm
// and the same 909 search nodes.
//
// Build: go build -o target/go/day09 ./day09
package main

import (
	"fmt"
	"math/bits"
	"os"
	"time"
)

const input = "inputs/day09.txt"

// Directions as bits, so a shape is a 4-bit mask with exactly two bits set.
const (
	up = 1 << iota
	right
	down
	left
)

// Tile values. The first six are shapes; the last two are not traces at all.
const (
	damaged     = 6
	obstruction = 7
)

// The shapes, as masks. `masks[i]` is tile value `i`, and `masks[damaged]` and
// `masks[obstruction]` are both zero — nothing is certain about a burnt tile, and
// nothing at all can leave an obstruction.
var (
	masks  = [8]byte{up | down, left | right, down | right, down | left, up | right, up | left, 0, 0}
	glyphs = [8]byte{'|', '-', 'F', '7', 'L', 'J', '.', '#'}
	base   = [6]uint64{2, 3, 5, 7, 11, 13}

	// maybe[d] is every direction a candidate in domain d might use; must[d] is
	// the directions they all use. An empty domain requires nothing, which is why
	// must[0] is zero rather than the all-ones an intersection over no sets gives.
	maybe [64]byte
	must  [64]byte

	// fits[(need<<4)|ban] is the set of shapes that use all of need and none of
	// ban — part 1's rule, tabulated for all 256 pairs at once.
	fits [256]byte
)

func init() {
	for domain := 0; domain < 64; domain++ {
		certain := byte(0b1111)
		any := false
		for shape := 0; shape < 6; shape++ {
			if domain>>shape&1 == 0 {
				continue
			}
			any = true
			maybe[domain] |= masks[shape]
			certain &= masks[shape]
		}
		if any {
			must[domain] = certain
		}
	}

	for need := 0; need < 16; need++ {
		for ban := 0; ban < 16; ban++ {
			var domain byte
			for shape := 0; shape < 6; shape++ {
				if masks[shape]&byte(need) == byte(need) && masks[shape]&byte(ban) == 0 {
					domain |= 1 << shape
				}
			}
			fits[need<<4|ban] = domain
		}
	}
}

// A board with a one-cell border of obstructions all the way round, so that the
// edge of the board says exactly what a '#' says and no step ever leaves the grid.
type board struct {
	tile   []byte
	stride int
}

func parse(raw []byte) *board {
	text := string(raw)
	var rows []string
	for _, line := range splitLines(text) {
		if line != "" {
			rows = append(rows, line)
		}
	}

	width := len(rows[0])
	stride := width + 2
	tile := make([]byte, stride*(len(rows)+2))
	for i := range tile {
		tile[i] = obstruction
	}

	for row, line := range rows {
		for column := 0; column < len(line) && column < width; column++ {
			tile[(row+1)*stride+column+1] = value(line[column])
		}
	}

	return &board{tile: tile, stride: stride}
}

func splitLines(text string) []string {
	var lines []string
	start := 0
	for i := 0; i < len(text); i++ {
		if text[i] == '\n' {
			line := text[start:i]
			if len(line) > 0 && line[len(line)-1] == '\r' {
				line = line[:len(line)-1]
			}
			lines = append(lines, line)
			start = i + 1
		}
	}
	if start < len(text) {
		lines = append(lines, text[start:])
	}
	return lines
}

func value(glyph byte) byte {
	switch glyph {
	case '|':
		return 0
	case '-':
		return 1
	case 'F':
		return 2
	case '7':
		return 3
	case 'L':
		return 4
	case 'J':
		return 5
	case '.':
		return damaged
	default:
		return obstruction
	}
}

func (b *board) width() int  { return b.stride - 2 }
func (b *board) height() int { return len(b.tile)/b.stride - 2 }

// repair is part 1's local rule, run to a fixpoint: a damaged tile is repairable
// when its neighbours leave exactly one shape. The directions a neighbour already
// reaches back along are required; the ones an obstruction, the edge, or a finished
// neighbour rules out are impossible.
func (b *board) repair() {
	tile, stride := b.tile, b.stride
	var queue []uint32
	for cell := range tile {
		if tile[cell] == damaged {
			queue = append(queue, uint32(cell))
		}
	}

	for len(queue) > 0 {
		cell := int(queue[len(queue)-1])
		queue = queue[:len(queue)-1]
		if tile[cell] != damaged {
			continue
		}

		var need, ban byte
		for _, way := range [...]struct {
			step int
			bit  byte
			back byte
		}{
			{-stride, up, down},
			{1, right, left},
			{stride, down, up},
			{-1, left, right},
		} {
			there := tile[cell+way.step]
			switch {
			case there == obstruction:
				ban |= way.bit
			case there == damaged:
				// says nothing yet
			case masks[there]&way.back != 0:
				need |= way.bit
			default:
				ban |= way.bit
			}
		}

		domain := fits[need<<4|ban]
		if bits.OnesCount8(domain) != 1 {
			continue
		}
		tile[cell] = byte(bits.TrailingZeros8(domain))
		for _, step := range [...]int{-stride, 1, stride, -1} {
			if tile[cell+step] == damaged {
				queue = append(queue, uint32(cell+step))
			}
		}
	}
}

// printTime is base time times 1 + row + 1000 * column, over every tile whose
// shape is known.
func (b *board) printTime() uint64 {
	var total uint64
	for row := 0; row < b.height(); row++ {
		for column := 0; column < b.width(); column++ {
			tile := b.tile[(row+1)*b.stride+column+1]
			if tile >= damaged {
				continue
			}
			total += base[tile] * (1 + uint64(row) + 1000*uint64(column))
		}
	}
	return total
}

// loop is part 2: finish the board so that every trace is one closed circuit.
//
// The rule part 1 used is necessary and nowhere near enough — on the real board it
// leaves 1705 tiles. What is missing is global: the traces are one circuit, so a
// connection that closes a loop while any tile is still undecided is wrong. That
// single fact prunes the search to a few hundred nodes.
type loop struct {
	board  *board
	dom    []byte
	stride int

	parent []uint32
	weight []uint32
	links  []linkStep

	changes   []changeStep
	open      []uint32
	undecided int
}

type linkStep struct {
	child, was, root, weight uint32
}

type changeStep struct {
	cell uint32
	was  byte
}

func newLoop(b *board) *loop {
	stride := b.stride
	size := len(b.tile)

	dom := make([]byte, size)
	for cell := range dom {
		switch tile := b.tile[cell]; tile {
		case damaged:
			dom[cell] = 0b111111
		case obstruction:
			dom[cell] = 0
		default:
			dom[cell] = 1 << tile
		}
	}

	parent := make([]uint32, size)
	for cell := range parent {
		parent[cell] = uint32(cell)
	}

	s := &loop{
		board:  b,
		dom:    dom,
		stride: stride,
		parent: parent,
		weight: make([]uint32, size),
	}
	for cell := range s.weight {
		s.weight[cell] = 1
	}

	// Only the tiles part 1 could not settle can narrow any further, so they are
	// the only ones the first sweep needs to look at.
	for cell := range dom {
		if bits.OnesCount8(dom[cell]) > 1 {
			s.open = append(s.open, uint32(cell))
		}
	}
	s.undecided = len(s.open)
	return s
}

func (s *loop) find(cell uint32) uint32 {
	for s.parent[cell] != cell {
		cell = s.parent[cell]
	}
	return cell
}

// steps returns the bit a neighbour points back with and the step to it.
func steps(bit byte, stride int) (byte, int) {
	switch bit {
	case up:
		return down, -stride
	case down:
		return up, stride
	case right:
		return left, 1
	default:
		return right, -1
	}
}

// link records an edge both ends are certain of. False means it closed a loop,
// which is only allowed once nothing is left to decide.
func (s *loop) link(cell uint32, bit byte) bool {
	back, step := steps(bit, s.stride)
	neighbour := uint32(int(cell) + step)
	if s.dom[neighbour] == 0 || must[s.dom[neighbour]]&back == 0 {
		return true
	}

	left, right := s.find(cell), s.find(neighbour)
	if left == right {
		return s.undecided == 0
	}
	if s.weight[left] < s.weight[right] {
		left, right = right, left
	}
	s.links = append(s.links, linkStep{right, s.parent[right], left, s.weight[left]})
	s.parent[right] = left
	s.weight[left] += s.weight[right]
	return true
}

// linkAll links what is already certain before the search moves. Only the down and
// right edges are walked, so each edge is seen from exactly one end and this pass
// cannot mistake its own work for a loop.
func (s *loop) linkAll() bool {
	for cell := range s.dom {
		certain := must[s.dom[cell]]
		if certain&down != 0 && !s.link(uint32(cell), down) {
			return false
		}
		if certain&right != 0 && !s.link(uint32(cell), right) {
			return false
		}
	}
	return true
}

func (s *loop) mark() (int, int) {
	return len(s.changes), len(s.links)
}

func (s *loop) undo(changes, links int) {
	for len(s.changes) > changes {
		step := s.changes[len(s.changes)-1]
		s.changes = s.changes[:len(s.changes)-1]
		if bits.OnesCount8(s.dom[step.cell]) == 1 && bits.OnesCount8(step.was) > 1 {
			s.undecided++
		}
		s.dom[step.cell] = step.was
	}
	for len(s.links) > links {
		step := s.links[len(s.links)-1]
		s.links = s.links[:len(s.links)-1]
		s.parent[step.child] = step.was
		s.weight[step.root] = step.weight
	}
}

// narrow cuts a tile's domain down, recording what it takes to undo this.
func (s *loop) narrow(cell uint32, domain byte) bool {
	was := s.dom[cell]
	s.changes = append(s.changes, changeStep{cell, was})
	s.dom[cell] = domain
	if bits.OnesCount8(was) > 1 && bits.OnesCount8(domain) == 1 {
		s.undecided--
	}

	// A direction this tile now must take, where the neighbour must take the
	// opposite one, is an edge decided for good.
	became := must[domain] &^ must[was]
	for bit := byte(1); bit != 0; bit <<= 1 {
		if became&bit != 0 && !s.link(cell, bit) {
			return false
		}
	}
	return true
}

func (s *loop) propagate(queue []uint32) bool {
	for len(queue) > 0 {
		cell := queue[len(queue)-1]
		queue = queue[:len(queue)-1]
		was := s.dom[cell]
		if was == 0 {
			continue
		}

		var need, ban byte
		for _, way := range [...]struct {
			step int
			bit  byte
			back byte
		}{
			{-s.stride, up, down},
			{1, right, left},
			{s.stride, down, up},
			{-1, left, right},
		} {
			there := s.dom[uint32(int(cell)+way.step)]
			if maybe[there]&way.back == 0 {
				ban |= way.bit
			} else if must[there]&way.back != 0 {
				need |= way.bit
			}
		}

		domain := was & fits[need<<4|ban]
		if domain == 0 {
			return false
		}
		if domain == was {
			continue
		}
		if !s.narrow(cell, domain) {
			return false
		}
		for _, step := range [...]int{-s.stride, 1, s.stride, -1} {
			queue = append(queue, uint32(int(cell)+step))
		}
	}
	return true
}

func (s *loop) oneLoop() bool {
	var only uint32
	first := true
	for cell := range s.dom {
		if s.dom[cell] == 0 {
			continue
		}
		root := s.find(uint32(cell))
		if first {
			only, first = root, false
		} else if root != only {
			return false
		}
	}
	return true
}

func (s *loop) branch(queue []uint32) bool {
	changes, links := s.mark()

	if s.propagate(queue) {
		choice := -1
		var fewest int
		for _, cell := range s.open {
			count := bits.OnesCount8(s.dom[cell])
			if count > 1 && (choice < 0 || count < fewest) {
				fewest, choice = count, int(cell)
			}
		}

		if choice < 0 {
			// Every tile has a shape, and the cycle rule has already refused every
			// loop that closed too early. What is left to check is that it is one.
			return s.oneLoop()
		}

		domain := s.dom[choice]
		seed := make([]uint32, 0, 5)
		seed = append(seed, uint32(choice))
		for _, step := range [...]int{-s.stride, 1, s.stride, -1} {
			seed = append(seed, uint32(choice+step))
		}

		for option := byte(1); option != 0; option <<= 1 {
			if domain&option == 0 {
				continue
			}
			triedChanges, triedLinks := s.mark()
			if s.narrow(uint32(choice), option) && s.branch(seed) {
				return true
			}
			s.undo(triedChanges, triedLinks)
		}
	}

	s.undo(changes, links)
	return false
}

// solve fills the board in. On success every trace tile has a shape and the whole
// board is a single closed loop.
func (s *loop) solve() bool {
	// `s.open` is passed a *copy*, and it matters: `propagate` pops from the queue
	// and appends the neighbours it wakes up, so a queue sharing `s.open`'s
	// backing array would overwrite cells of `s.open` that are still being read.
	// Two slices, one array, and the search quietly walking off into cells that
	// are not in its list at all. (This cost an afternoon; it is Go's one sharp
	// edge that Rust and Python do not have in the same place.)
	queue := append([]uint32(nil), s.open...)
	if !s.linkAll() || !s.branch(queue) {
		return false
	}

	for cell := range s.dom {
		domain := s.dom[cell]
		if domain == 0 {
			continue
		}
		if bits.OnesCount8(domain) != 1 {
			return false
		}
		s.board.tile[cell] = byte(bits.TrailingZeros8(domain))
	}
	return true
}

func part1(raw []byte) uint64 {
	b := parse(raw)
	b.repair()
	return b.printTime()
}

func part2(raw []byte) (uint64, error) {
	b := parse(raw)
	b.repair()
	if !newLoop(b).solve() {
		return 0, fmt.Errorf("the mainboard cannot be repaired into a single loop")
	}
	return b.printTime(), nil
}

// The worked examples, with the totals the puzzle prints. Both parts of the tiny
// board come from the puzzle too: it is already one closed loop around its `#`.
var examples = []struct {
	raw           string
	first, second uint64
}{
	{"...#..\n......\nF...F.\nL..7..\n......\n...#..\n", 290521, 662985},
	{"F-7\n|#|\nL-J\n", 50104, 50104},
	{
		"..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n" +
			".....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........\n",
		1853455, 2663193,
	},
}

func check() int {
	problems := 0

	for _, example := range examples {
		if got := part1([]byte(example.raw)); got != example.first {
			fmt.Printf("part 1 example -> %d (want %d)\n", got, example.first)
			problems++
		}
		got, err := part2([]byte(example.raw))
		if err != nil || got != example.second {
			fmt.Printf("part 2 example -> %d, %v (want %d)\n", got, err, example.second)
			problems++
		}
	}

	if problems > 0 {
		fmt.Println("WRONG")
		return 1
	}
	fmt.Println("ok")
	return 0
}

func bench(raw []byte) {
	for _, part := range []struct {
		name  string
		solve func([]byte) uint64
	}{
		{"part 1", part1},
		{"part 2", func(r []byte) uint64 { answer, _ := part2(r); return answer }},
	} {
		best := time.Duration(1<<63 - 1)
		for run := 0; run < 20; run++ {
			started := time.Now()
			part.solve(raw)
			if took := time.Since(started); took < best {
				best = took
			}
		}
		fmt.Printf("best %d ns per solve (%s)\n", best.Nanoseconds(), part.name)
	}
}

func main() {
	if len(os.Args) > 1 {
		switch os.Args[1] {
		case "--help":
			fmt.Println("usage: day09 [--check | --bench]")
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

	first := part1(raw)
	second, err := part2(raw)
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}

	fmt.Printf("day 09  part 1: %d  part 2: %d\n", first, second)
}
