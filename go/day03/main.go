// Day 3 in Go.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day03.txt from the repository root, printing the same line as they do.
// Same algorithm as the Rust version on purpose — part 1 names a square by its
// side, top row and left column; part 2 names it by one of its sides, which is
// two trees — so diffing this file against rust/src/days/day03.rs shows the two
// languages rather than two different solutions.
//
// Things that are Go here, and not Rust with different punctuation:
//
//   - `shape` returns two values (`width, height, stride`), and the caller checks
//     the error-free ones by name. No tuple, no struct, no destructuring.
//   - The trees are a `[]point` with a named struct, allocated by `make` with a
//     capacity guess: Go's slices grow themselves, so the capacity is a hint, not
//     a promise, and there is no `unsafe` anywhere.
//   - `isTree` takes the raw slice and the stride rather than a closure over
//     them: a closure per pair would be an allocation the compiler has to prove
//     away, and Go's inlining is happier with a plain function.
//   - Coordinates are `int`, which is 64-bit on every machine this runs on, so a
//     corner at -1 stays negative instead of wrapping the way a `uint` would.
package main

import (
	"bytes"
	"fmt"
	"os"
	"time"
)

const input = "inputs/day03.txt"

const tree = '#'

// shape is the grid's width, height, and the distance from the start of one row
// to the start of the next (the newline included).
func shape(raw []byte) (width, height, stride int) {
	stride = len(raw)
	if at := bytes.IndexByte(raw, '\n'); at >= 0 {
		stride = at + 1
	}

	// The newline, and a CR from a Windows copy, are not columns.
	width = stride
	for width > 0 && (raw[width-1] == '\n' || raw[width-1] == '\r') {
		width--
	}

	newlines := bytes.Count(raw, []byte{'\n'})
	if len(raw) == 0 || raw[len(raw)-1] == '\n' {
		height = newlines
	} else {
		height = newlines + 1
	}

	return width, height, stride
}

// part1 counts the grid-aligned squares: a square of side s needs s+1 rows and
// s+1 columns, so the side stops one short of the smaller dimension.
func part1(raw []byte) uint64 {
	width, height, stride := shape(raw)

	longest := width
	if height < longest {
		longest = height
	}

	var squares uint64

	for side := 1; side < longest; side++ {
		for row := 0; row+side < height; row++ {
			top := row * stride
			bottom := (row + side) * stride

			for col := 0; col+side < width; col++ {
				if raw[top+col] == tree && raw[top+col+side] == tree &&
					raw[bottom+col] == tree && raw[bottom+col+side] == tree {
					squares++
				}
			}
		}
	}

	return squares
}

type point struct {
	x, y int
}

// isTree reports whether a cell holds a tree. Off the map is not a tree.
func isTree(raw []byte, stride, x, y, width, height int) bool {
	return x >= 0 && y >= 0 && x < width && y < height && raw[y*stride+x] == tree
}

// part2 counts every square at any rotation. A square is named by one of its
// sides, and a side is two trees: turn the side a quarter turn, (dx, dy) to
// (-dy, dx), and the other two corners fall out. A side can carry a square on
// either hand, so both turns are tried, and the total is divided by four because
// every square has four sides.
func part2(raw []byte) uint64 {
	width, height, stride := shape(raw)

	trees := make([]point, 0, width*height/4)
	for row := 0; row < height; row++ {
		for col := 0; col < width; col++ {
			if raw[row*stride+col] == tree {
				trees = append(trees, point{col, row})
			}
		}
	}

	var corners uint64

	for i, a := range trees {
		for _, b := range trees[i+1:] {
			dx, dy := b.x-a.x, b.y-a.y

			if isTree(raw, stride, a.x-dy, a.y+dx, width, height) &&
				isTree(raw, stride, b.x-dy, b.y+dx, width, height) {
				corners++
			}
			if isTree(raw, stride, a.x+dy, a.y-dx, width, height) &&
				isTree(raw, stride, b.x+dy, b.y-dx, width, height) {
				corners++
			}
		}
	}

	return corners / 4
}

func report(raw []byte) {
	fmt.Printf("day 03  part 1: %d  part 2: %d\n", part1(raw), part2(raw))
}

func check() int {
	// Every worked example from the puzzle text, both parts: the grid-aligned
	// squares of part 1, then the rotated ones from part 2.
	examples := []struct {
		map_    string
		aligned uint64
		any     uint64
	}{
		{"#...#\n.....\n.....\n.....\n#...#\n", 1, 1},
		{".#..#\n.....\n.....\n.#..#\n.....\n", 1, 1},
		{".....\n.....\n.##..\n.##..\n.....\n", 1, 1},
		{"#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 1, 5},
		{"#..#\n.##.\n.##.\n#..#\n", 2, 2},
		{"#...#\n.....\n..#.#\n.....\n#.#.#\n", 2, 2},
		{"#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n", 2, 4},
		{".##..\n.##.#\n.....\n#.##.\n..##.\n", 2, 3},
		{"#.#.#\n.....\n#.#.#\n.....\n#.#.#\n", 5, 6},
		{"#####\n#####\n#####\n#####\n#####\n", 30, 50},
		{".#...\n....#\n.....\n#....\n...#.\n", 0, 1},
		{"..#..\n.....\n#...#\n.....\n..#..\n", 0, 1},
		{"....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n", 0, 1},
		{"#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n", 5, 6},
		{"..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n", 0, 6},
		{"#######\n#######\n#######\n#######\n#######\n#######\n#######\n", 91, 196},
	}

	status := "ok"
	for i, example := range examples {
		raw := []byte(example.map_)
		aligned, any := part1(raw), part2(raw)
		if aligned != example.aligned || any != example.any {
			fmt.Printf("example %d -> %d/%d (want %d/%d)\n", i, aligned, any,
				example.aligned, example.any)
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
			fmt.Println("usage: day03 [--check | --bench]")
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
