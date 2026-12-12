// Day 12 in Go.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day12.txt from the repository root, printing the same line as they do.
// Same algorithm as the Rust version on purpose — each room type is summarised by
// the distances between its four doorways, composed one level at a time from its
// side×side grid of blocks one level down — so diffing this file against
// rust/src/days/day12.rs shows the two languages.
//
// Things that are Go here, and not Rust with different punctuation:
//
//   - The priority queue is `container/heap`. Rust reaches for `BinaryHeap` with a
//     `Reverse` wrapper; Go wants a small slice type with five methods, which is
//     more words but keeps the comparison in one readable place.
//   - Parsing walks the bytes with a `for at < len(raw)` cursor and returns
//     `(line []byte, ok bool)`; Rust borrows a slice out of the input, Go's slice
//     is a three-word view of the same array and needs no lifetime.
//   - A room's name index is `[128]uint8` with 0xFF for "never seen", because a
//     room name is one ASCII byte and a map here would be slower and no clearer.
//   - `doors` is a named array type, so `[4][4]uint64` is spelled once and the
//     function signatures stay readable.
//   - The four doorways are a `[4]int` rather than four constants, and the level
//     matrices are a `[]doors` indexed by room.
package main

import (
	"container/heap"
	"fmt"
	"os"
	"time"
)

const input = "inputs/day12.txt"

// far is a distance no path has: room to add a level's worth of steps to it
// without wrapping.
const far uint64 = ^uint64(0) / 4

// The four doorways, in an order that makes the opposite one `side ^ 1`.
const (
	up = iota
	down
	left
	right
)

// step[d] is where doorway d is on a grid, as a step.
var step = [4][2]int{{-1, 0}, {1, 0}, {0, -1}, {0, 1}}

// doors is the distance between each pair of a block's four doorways.
type doors [4][4]uint64

// schematic is the whole puzzle input: every room type, and which one the
// workshop starts from.
type schematic struct {
	side    int
	index   [128]uint8
	layouts [][]byte // room index -> side*side name bytes, row-major
	floors  [][]byte // room index -> side*side `.`/`#` bytes, row-major
	start   int      // the room index of "T"
}

// nextLine is the next line of raw from at, without its newline or a trailing
// carriage return, and false at the end of the input. A blank line is a line of
// length zero, which is why the end needs its own value.
func nextLine(raw []byte, at *int) ([]byte, bool) {
	if *at >= len(raw) {
		return nil, false
	}

	begin := *at
	end := begin
	for end < len(raw) && raw[end] != '\n' {
		end++
	}
	if end < len(raw) {
		*at = end + 1
	} else {
		*at = end
	}

	line := raw[begin:end]
	if n := len(line); n > 0 && line[n-1] == '\r' {
		line = line[:n-1]
	}
	return line, true
}

// nextNonEmpty skips the blank lines between two diagrams.
func nextNonEmpty(raw []byte, at *int) []byte {
	for {
		line, ok := nextLine(raw, at)
		if !ok {
			panic("the schematic ends in the middle of a room")
		}
		if len(line) > 0 {
			return line
		}
	}
}

// parse reads every room: a header, a blank line, the name grid, a blank line,
// the wall diagram. The first block is what measures the side length.
func parse(raw []byte) *schematic {
	rooms := &schematic{}
	for i := range rooms.index {
		rooms.index[i] = ^uint8(0)
	}

	at := 0
	for {
		head, ok := nextLine(raw, &at)
		if !ok {
			break
		}
		if len(head) < 7 || string(head[:6]) != `Room "` {
			continue
		}
		name := head[6]

		var layout, floor []byte
		for layout == nil || len(layout) < rooms.side*rooms.side {
			row := nextNonEmpty(raw, &at)
			if rooms.side == 0 {
				rooms.side = len(row)
			}
			layout = append(layout, row...)
		}
		for floor == nil || len(floor) < rooms.side*rooms.side {
			floor = append(floor, nextNonEmpty(raw, &at)...)
		}

		if rooms.index[name] == ^uint8(0) {
			rooms.index[name] = uint8(len(rooms.layouts))
			rooms.layouts = append(rooms.layouts, layout)
			rooms.floors = append(rooms.floors, floor)
		}
	}

	rooms.start = int(rooms.index['T'])
	return rooms
}

// doorwayDistances is the distances between one mundane room's four doorways,
// from four breadth-first searches over its floor. A doorway that cannot reach
// another stays `far`: most rooms connect only two or three of their sides.
func (rooms *schematic) doorwayDistances(floor []byte) doors {
	side := rooms.side
	middle := side / 2
	doorway := [4][2]int{{0, middle}, {side - 1, middle}, {middle, 0}, {middle, side - 1}}

	var distances doors
	distance := make([]uint32, side*side)
	queue := make([]uint32, 0, side*side)

	for from := 0; from < 4; from++ {
		for i := range distance {
			distance[i] = ^uint32(0)
		}
		queue = queue[:0]

		first := uint32(doorway[from][0]*side + doorway[from][1])
		distance[first] = 0
		queue = append(queue, first)

		for head := 0; head < len(queue); head++ {
			here := int(queue[head])
			hereRow, hereColumn := here/side, here%side
			next := distance[here] + 1

			for d := 0; d < 4; d++ {
				nextRow := hereRow + step[d][0]
				nextColumn := hereColumn + step[d][1]
				if nextRow < 0 || nextColumn < 0 || nextRow >= side || nextColumn >= side {
					continue
				}
				at := nextRow*side + nextColumn
				if floor[at] != '.' || distance[at] != ^uint32(0) {
					continue
				}
				distance[at] = next
				queue = append(queue, uint32(at))
			}
		}

		for to := 0; to < 4; to++ {
			reached := distance[doorway[to][0]*side+doorway[to][1]]
			if reached != ^uint32(0) {
				distances[from][to] = uint64(reached)
			} else {
				distances[from][to] = far
			}
		}
	}

	return distances
}

// entry is one node of the search, waiting at a known distance.
type entry struct {
	steps uint64
	node  int
}

type queue []entry

func (q queue) Len() int           { return len(q) }
func (q queue) Less(i, j int) bool { return q[i].steps < q[j].steps }
func (q queue) Swap(i, j int)      { q[i], q[j] = q[j], q[i] }
func (q *queue) Push(x any)        { *q = append(*q, x.(entry)) }
func (q *queue) Pop() any {
	old := *q
	last := old[len(old)-1]
	*q = old[:len(old)-1]
	return last
}

// oneLevelUp takes every room's summary one level up: a shortest-path search over
// its side×side grid of blocks, where walking inside a block costs what the level
// below says and crossing a doorway costs one step. The block's own four doorways
// are the middle child's, which is the middle of the middle row of the whole
// block at every level.
func (rooms *schematic) oneLevelUp(below []doors) []doors {
	side := rooms.side
	nodes := side * side * 4
	middle := side / 2

	doorway := [4]int{
		middle * 4,                      // up
		((side-1)*side+middle)*4 + down, // down
		(middle*side)*4 + left,          // left
		(middle*side+side-1)*4 + right,  // right
	}

	above := make([]doors, len(below))
	distance := make([]uint64, nodes)
	waiting := &queue{}

	for kind := range below {
		layout := rooms.layouts[kind]

		for from := 0; from < 4; from++ {
			for i := range distance {
				distance[i] = far
			}
			*waiting = (*waiting)[:0]
			heap.Init(waiting)

			source := doorway[from]
			distance[source] = 0
			heap.Push(waiting, entry{0, source})

			for waiting.Len() > 0 {
				here := heap.Pop(waiting).(entry)
				if here.steps > distance[here.node] {
					continue
				}

				door := here.node % 4
				cell := here.node / 4
				row, column := cell/side, cell%side
				inside := below[rooms.index[layout[cell]]]

				for to := 0; to < 4; to++ {
					cost := inside[door][to]
					if cost == far {
						continue
					}
					next := cell*4 + to
					reached := here.steps + cost
					if reached < distance[next] {
						distance[next] = reached
						heap.Push(waiting, entry{reached, next})
					}
				}

				nextRow := row + step[door][0]
				nextColumn := column + step[door][1]
				if nextRow < 0 || nextColumn < 0 || nextRow >= side || nextColumn >= side {
					continue
				}
				next := (nextRow*side+nextColumn)*4 + door ^ 1
				reached := here.steps + 1
				if reached < distance[next] {
					distance[next] = reached
					heap.Push(waiting, entry{reached, next})
				}
			}

			for to := 0; to < 4; to++ {
				above[kind][from][to] = distance[doorway[to]]
			}
		}
	}

	return above
}

// across is the fewest steps from the leftmost column to the rightmost, after
// `expansions` recursive expansions of room T. No expansion at all is already
// level 2 — T's name grid, deployed — so the number of composition steps is one
// more than the expansions.
func across(raw []byte, expansions int) uint64 {
	rooms := parse(raw)

	level := make([]doors, len(rooms.layouts))
	for kind, floor := range rooms.floors {
		level[kind] = rooms.doorwayDistances(floor)
	}

	for e := 0; e <= expansions; e++ {
		level = rooms.oneLevelUp(level)
	}

	return level[rooms.start][left][right]
}

func part1(raw []byte) uint64 {
	return across(raw, 8)
}

// example is the worked example: four 5×5 rooms — T, t, 9 and 2 — wound round
// each other. Its two stated answers are 40 steps before any expansion and
// 19 472 200 after eight.
const example = `Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##

Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##

Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##

Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
`

func check() int {
	status := "ok"

	if steps := across([]byte(example), 0); steps != 40 {
		fmt.Printf("0 expansions -> %d (want 40)\n", steps)
		status = "WRONG"
	}
	if steps := across([]byte(example), 8); steps != 19472200 {
		fmt.Printf("8 expansions -> %d (want 19472200)\n", steps)
		status = "WRONG"
	}

	rooms := parse([]byte(example))
	if rooms.side != 5 || len(rooms.layouts) != 4 {
		fmt.Printf("example parsed as side %d, %d rooms (want 5, 4)\n", rooms.side, len(rooms.layouts))
		status = "WRONG"
	}

	fmt.Println(status)
	if status == "ok" {
		return 0
	}
	return 1
}

func report(raw []byte) {
	// Day 12 has no part 2: the puzzle's second page is the epilogue, with no
	// question in it, so an em dash goes where the other days print an answer.
	fmt.Printf("day 12  part 1: %d  part 2: —\n", part1(raw))
}

func bench(raw []byte) {
	var best time.Duration

	// A solve is milliseconds, so 20 runs is 300 ms of wall clock rather than a
	// minute, and `time.Now` is not rounded the way C's clock is.
	for run := 0; run < 20; run++ {
		started := time.Now()
		part1(raw)
		if elapsed := time.Since(started); best == 0 || elapsed < best {
			best = elapsed
		}
	}

	fmt.Printf("best %.1f µs per solve (part 1)\n", float64(best.Nanoseconds())/1e3)
}

func main() {
	if len(os.Args) > 1 {
		switch os.Args[1] {
		case "--help":
			fmt.Println("usage: day12 [--check | --bench]")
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
