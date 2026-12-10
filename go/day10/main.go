// Day 10 in Go: robots, shelters and one broadcast instruction at a time.
//
// Same rule as the other four implementations — the whole process, reading
// inputs/day10.txt from the repository root, printing the same line — because a
// comparison that quietly excludes file I/O or start-up compares nothing.
//
// Same algorithms as the Rust version: BFS distances plus a subset DP for part 1,
// one automaton per crystal-isolated maze plus A* for part 2. What is Go here,
// and not Rust with different punctuation:
//
//   - A region is a []string, and a cell is a small `point{x, y}` struct. The
//     flood fill and BFS keep sets as `map[point]bool`, which is the readable Go
//     way to say "visited" when the grid is a few thousand cells.
//   - Part 1's DP is a []uint64 indexed by shelter bitmask; `bits.OnesCount`
//     says which robot is next, so there is no robot dimension in the state.
//   - Part 2's open list is `container/heap` with a `node` type and a `Less`
//     method. The product key packs every robot's cell into a uint64; the search
//     is exact and the heap is the only custom data structure needed.
//   - The heuristic is the largest remaining robot-to-shelter distance: one
//     broadcast moves each robot at most one step, and the slowest robot sets
//     the floor.
package main

import (
	"container/heap"
	"fmt"
	"os"
	"strings"
	"time"
)

const input = "inputs/day10.txt"

// Up, down, left, right — the order every automaton is indexed by.
var steps = [4]point{{0, -1}, {0, 1}, {-1, 0}, {1, 0}}

const unreachable = uint64(1) << 60

type point struct {
	x, y int
}

// regions groups the input into maps on blank lines.
func regions(raw string) [][]string {
	var out [][]string
	var block []string
	for _, line := range strings.Split(strings.ReplaceAll(raw, "\r\n", "\n"), "\n") {
		if strings.TrimSpace(line) == "" {
			if len(block) > 0 {
				out = append(out, block)
				block = nil
			}
			continue
		}
		block = append(block, line)
	}
	if len(block) > 0 {
		out = append(out, block)
	}
	return out
}

func positions(grid []string, wanted byte) []point {
	var out []point
	for y, line := range grid {
		for x := 0; x < len(line); x++ {
			if line[x] == wanted {
				out = append(out, point{x, y})
			}
		}
	}
	return out
}

// neighbours yields the cells a robot may step onto.
func neighbours(grid []string, at point) []point {
	height, width := len(grid), len(grid[0])
	var out []point
	for _, step := range steps {
		next := point{at.x + step.x, at.y + step.y}
		if next.x >= 0 && next.x < width && next.y >= 0 && next.y < height && grid[next.y][next.x] != '#' {
			out = append(out, next)
		}
	}
	return out
}

// costs is the shortest walking distance from every robot to every shelter, in a
// robots × shelters matrix, with `unreachable` where the crystals separate them.
func costs(grid []string, robots, shelters []point) [][]uint64 {
	height, width := len(grid), len(grid[0])
	matrix := make([][]uint64, len(robots))

	for i, start := range robots {
		dist := make([][]int, height)
		for y := range dist {
			dist[y] = make([]int, width)
			for x := range dist[y] {
				dist[y][x] = -1
			}
		}
		dist[start.y][start.x] = 0
		queue := []point{start}

		for head := 0; head < len(queue); head++ {
			here := queue[head]
			for _, next := range neighbours(grid, here) {
				if dist[next.y][next.x] == -1 {
					dist[next.y][next.x] = dist[here.y][here.x] + 1
					queue = append(queue, next)
				}
			}
		}

		row := make([]uint64, len(shelters))
		for j, shelter := range shelters {
			if dist[shelter.y][shelter.x] == -1 {
				row[j] = unreachable
			} else {
				row[j] = uint64(dist[shelter.y][shelter.x])
			}
		}
		matrix[i] = row
	}

	return matrix
}

// assignment is the cheapest pairing of robots to distinct shelters.
//
// best[mask] is the least cost of filling exactly the shelters in mask with the
// first popcount(mask) robots. Masks are visited in increasing order and every
// transition adds a shelter, so each state is a source before it is a target and
// one forward pass is the whole DP.
func assignment(cost [][]uint64) uint64 {
	n := len(cost)
	full := 1 << n
	best := make([]uint64, full)
	for i := range best {
		best[i] = unreachable
	}
	best[0] = 0

	for mask := 0; mask < full; mask++ {
		robot := popcount(mask)
		if robot == n || best[mask] == unreachable {
			continue
		}
		for shelter := 0; shelter < n; shelter++ {
			if mask&(1<<shelter) != 0 {
				continue
			}
			next := mask | (1 << shelter)
			total := best[mask] + cost[robot][shelter]
			if total < best[next] {
				best[next] = total
			}
		}
	}

	return best[full-1]
}

func popcount(mask int) int {
	count := 0
	for mask != 0 {
		mask &= mask - 1
		count++
	}
	return count
}

// automaton is one isolated robot's maze: four transitions per cell, the start,
// the shelter, and the distance from every cell to the shelter for A*.
type automaton struct {
	trans []int
	start int
	goal  int
	dist  []int
}

// automata splits a region into its crystal-isolated components.
//
// Every component here holds exactly one robot and one shelter, so a component
// is a deterministic automaton over that robot's cell. A direction that hits a
// crystal is a self-loop: the robot waits, which is the whole difference between
// broadcast mode and part 1.
func automata(grid []string) []automaton {
	width, height := len(grid[0]), len(grid)
	walk := make(map[point]bool)
	for y := 0; y < height; y++ {
		for x := 0; x < width; x++ {
			if grid[y][x] != '#' {
				walk[point{x, y}] = true
			}
		}
	}

	seen := make(map[point]bool)
	var out []automaton

	for y := 0; y < height; y++ {
		for x := 0; x < width; x++ {
			seed := point{x, y}
			if !walk[seed] || seen[seed] {
				continue
			}

			var members []point
			stack := []point{seed}
			seen[seed] = true
			for len(stack) > 0 {
				here := stack[len(stack)-1]
				stack = stack[:len(stack)-1]
				members = append(members, here)
				for _, next := range neighbours(grid, here) {
					if !seen[next] {
						seen[next] = true
						stack = append(stack, next)
					}
				}
			}

			local := make(map[point]int, len(members))
			for i, cell := range members {
				local[cell] = i
			}

			start, goal := -1, -1
			for _, cell := range members {
				switch grid[cell.y][cell.x] {
				case '@':
					start = local[cell]
				case 'S':
					goal = local[cell]
				}
			}
			if start < 0 || goal < 0 {
				panic("a component without exactly one robot and one shelter")
			}

			trans := make([]int, 0, len(members)*4)
			for _, here := range members {
				for _, step := range steps {
					next := point{here.x + step.x, here.y + step.y}
					if to, ok := local[next]; ok {
						trans = append(trans, to)
					} else {
						trans = append(trans, local[here])
					}
				}
			}

			dist := make([]int, len(members))
			for i := range dist {
				dist[i] = -1
			}
			dist[goal] = 0
			queue := []int{goal}
			for head := 0; head < len(queue); head++ {
				here := members[queue[head]]
				for _, next := range neighbours(grid, here) {
					to := local[next]
					if dist[to] == -1 {
						dist[to] = dist[queue[head]] + 1
						queue = append(queue, to)
					}
				}
			}

			out = append(out, automaton{trans, start, goal, dist})
		}
	}

	return out
}

type node struct {
	f, g uint32
	key  uint64
}

type openList []node

func (open openList) Len() int { return len(open) }
func (open openList) Less(i, j int) bool {
	if open[i].f != open[j].f {
		return open[i].f < open[j].f
	}
	if open[i].g != open[j].g {
		return open[i].g < open[j].g
	}
	return open[i].key < open[j].key
}
func (open openList) Swap(i, j int) { open[i], open[j] = open[j], open[i] }
func (open *openList) Push(value any) {
	*open = append(*open, value.(node))
}
func (open *openList) Pop() any {
	old := *open
	last := old[len(old)-1]
	*open = old[:len(old)-1]
	return last
}

// broadcast is the shortest direction word that parks every robot in its own
// shelter: A* over the product of the automata, keyed by one packed uint64.
func broadcast(comps []automaton) uint64 {
	shifts := make([]uint, len(comps))
	masks := make([]uint64, len(comps))
	var shift uint
	for i, comp := range comps {
		bits := bitsFor(len(comp.dist))
		shifts[i] = shift
		if bits == 0 {
			masks[i] = 0
		} else {
			masks[i] = (uint64(1) << bits) - 1
		}
		shift += bits
	}
	if shift > 64 {
		panic("the product state does not fit in a uint64")
	}

	state := func(key uint64, index int) int {
		return int((key >> shifts[index]) & masks[index])
	}

	var start, goal uint64
	for i, comp := range comps {
		start |= uint64(comp.start) << shifts[i]
		goal |= uint64(comp.goal) << shifts[i]
	}

	heuristic := func(key uint64) uint32 {
		var worst uint32
		for i, comp := range comps {
			if d := uint32(comp.dist[state(key, i)]); d > worst {
				worst = d
			}
		}
		return worst
	}

	best := map[uint64]uint32{start: 0}
	open := &openList{{heuristic(start), 0, start}}
	heap.Init(open)

	for open.Len() > 0 {
		here := heap.Pop(open).(node)
		if b, ok := best[here.key]; !ok || b != here.g {
			continue
		}
		if here.key == goal {
			return uint64(here.g)
		}

		var next [4]uint64
		var floor [4]uint32
		for i, comp := range comps {
			from := state(here.key, i) * 4
			for direction := 0; direction < 4; direction++ {
				to := comp.trans[from+direction]
				next[direction] |= uint64(to) << shifts[i]
				if d := uint32(comp.dist[to]); d > floor[direction] {
					floor[direction] = d
				}
			}
		}

		spent := here.g + 1
		for direction := 0; direction < 4; direction++ {
			candidate := next[direction]
			if old, ok := best[candidate]; ok && old <= spent {
				continue
			}
			best[candidate] = spent
			heap.Push(open, node{spent + floor[direction], spent, candidate})
		}
	}

	panic("no broadcast word parks every robot")
}

func bitsFor(states int) uint {
	bits := uint(0)
	for size := states - 1; size > 0; size >>= 1 {
		bits++
	}
	return bits
}

func part1(raw string) uint64 {
	product := uint64(1)
	for _, grid := range regions(raw) {
		robots := positions(grid, '@')
		shelters := positions(grid, 'S')
		product *= assignment(costs(grid, robots, shelters))
	}
	return product
}

func part2(raw string) uint64 {
	product := uint64(1)
	for _, grid := range regions(raw) {
		product *= broadcast(automata(grid))
	}
	return product
}

func report(raw string) {
	fmt.Printf("day 10  part 1: %d  part 2: %d\n", part1(raw), part2(raw))
}

// The three worked regions, with both parts' totals from the puzzle.
const example = `###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
`

func check() int {
	problems := []string{}

	if got := part1(example); got != 48384 {
		problems = append(problems, fmt.Sprintf("part 1 example -> %d (want 48384)", got))
	}
	if got := part2(example); got != 11424 {
		problems = append(problems, fmt.Sprintf("part 2 example -> %d (want 11424)", got))
	}

	want := [][2]uint64{{28, 21}, {36, 16}, {48, 34}}
	for number, grid := range regions(example) {
		robots := positions(grid, '@')
		shelters := positions(grid, 'S')
		first := assignment(costs(grid, robots, shelters))
		second := broadcast(automata(grid))
		if first != want[number][0] || second != want[number][1] {
			problems = append(problems,
				fmt.Sprintf("region %d -> %d, %d (want %d, %d)", number+1, first, second, want[number][0], want[number][1]))
		}
	}

	if len(problems) > 0 {
		fmt.Println(strings.Join(problems, "\n"))
		return 1
	}
	fmt.Println("ok")
	return 0
}

func bench(raw string) {
	for _, run := range []struct {
		name  string
		solve func(string) uint64
		runs  int
	}{
		{"part 1", part1, 200},
		{"part 2", part2, 5},
	} {
		best := time.Duration(1 << 62)
		for i := 0; i < run.runs; i++ {
			started := time.Now()
			run.solve(raw)
			if took := time.Since(started); took < best {
				best = took
			}
		}
		fmt.Printf("best %.1f µs per solve (%s)\n", float64(best.Nanoseconds())/1e3, run.name)
	}
}

func main() {
	if len(os.Args) > 1 {
		switch os.Args[1] {
		case "--help":
			fmt.Println("usage: day10 [--check | --bench]")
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

	report(string(raw))
}
