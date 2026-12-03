// Day 3 in TypeScript, run by Bun.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day03.txt from the repository root, printing the same line as they do.
// Same algorithm as the Rust version — part 1 names a square by its side, top
// row and left column; part 2 names it by one of its sides, which is two trees —
// so the diff against rust/src/days/day03.rs is the two languages.
//
// What is worth knowing here, and differs from the other four:
//
//   - `readFileSync(path)` with no encoding is a `Buffer`, a `Uint8Array`
//     subclass, so `for (const byte of raw)` walks integers and no string is
//     ever built. That is the JavaScript version of Rust's `&[u8]`.
//   - The map is a `Set<number>` of `y * width + x` keys. A `Set` of strings
//     ("4,7") would build a string per corner test — 897 thousand pairs times
//     four corners is a lot of garbage — while an integer key is one number and
//     hash straight to the same slot.
//   - Coordinates are `Int32Array`s, not `number[]`: one buffer, no boxed
//     values, and the JIT knows the element type before the loop starts.
//   - A `for (let j = i + 1; j < count; j++)` loop rather than `.slice(i + 1)`,
//     which would allocate 1340 arrays for no reason.
//
// The bench is best of 20, not best of 200: at tens of milliseconds a solve, 200
// runs would be seconds of waiting for the same answer. Python's day 3 does the
// same, and says why in its own file.
//
// Run: bun ts/day03.ts      (or: make ts N=3)

import { readFileSync } from "node:fs";

const INPUT = "inputs/day03.txt";
const TREE = "#".charCodeAt(0);

type Shape = { width: number; height: number; stride: number };

// The grid's width, height, and the distance from the start of one row to the
// start of the next (the newline included).
function shape(raw: Uint8Array): Shape {
  const newline = raw.indexOf(0x0a);
  const stride = newline === -1 ? raw.length : newline + 1;

  // The newline, and a CR from a Windows copy, are not columns.
  let width = stride;
  while (width > 0 && (raw[width - 1] === 0x0a || raw[width - 1] === 0x0d)) {
    width -= 1;
  }

  let newlines = 0;
  for (const byte of raw) {
    if (byte === 0x0a) {
      newlines += 1;
    }
  }
  const height = raw.length === 0 || raw[raw.length - 1] === 0x0a ? newlines : newlines + 1;

  return { width, height, stride };
}

// The trees as integer keys (`y * width + x`) plus their coordinates in two
// typed arrays, so the pair loop never has to divide to get a coordinate back.
function trees(raw: Uint8Array, { width, height, stride }: Shape) {
  const cells = new Set<number>();
  const xs: number[] = [];
  const ys: number[] = [];

  for (let row = 0; row < height; row++) {
    for (let col = 0; col < width; col++) {
      if (raw[row * stride + col] === TREE) {
        cells.add(row * width + col);
        xs.push(col);
        ys.push(row);
      }
    }
  }

  return { cells, xs: Int32Array.from(xs), ys: Int32Array.from(ys) };
}

// Every grid-aligned square: the side, the top row, the left column. A square of
// side s needs s + 1 rows and s + 1 columns, so the side stops one short of the
// smaller dimension.
function part1(raw: Uint8Array): number {
  const grid = shape(raw);
  const { width, height } = grid;
  const { cells } = trees(raw, grid);

  let squares = 0;

  for (let side = 1; side < Math.min(width, height); side++) {
    for (let row = 0; row + side < height; row++) {
      for (let col = 0; col + side < width; col++) {
        if (
          cells.has(row * width + col) &&
          cells.has(row * width + col + side) &&
          cells.has((row + side) * width + col) &&
          cells.has((row + side) * width + col + side)
        ) {
          squares += 1;
        }
      }
    }
  }

  return squares;
}

// Every square at any rotation. A square is named by one of its sides, and a side
// is two trees: turn the side a quarter turn, (dx, dy) to (-dy, dx), and the
// other two corners fall out. A side can carry a square on either hand, so both
// turns are tried, and the total is divided by four because every square has
// four sides.
function part2(raw: Uint8Array): number {
  const grid = shape(raw);
  const { width, height } = grid;
  const { cells, xs, ys } = trees(raw, grid);
  const count = xs.length;

  // A corner off the map is not a tree; the key would otherwise be a different
  // tree's key.
  const isTree = (x: number, y: number): boolean =>
    x >= 0 && y >= 0 && x < width && y < height && cells.has(y * width + x);

  let corners = 0;

  for (let i = 0; i < count; i++) {
    const x1 = xs[i];
    const y1 = ys[i];

    for (let j = i + 1; j < count; j++) {
      const dx = xs[j] - x1;
      const dy = ys[j] - y1;

      if (isTree(x1 - dy, y1 + dx) && isTree(xs[j] - dy, ys[j] + dx)) {
        corners += 1;
      }
      if (isTree(x1 + dy, y1 - dx) && isTree(xs[j] + dy, ys[j] - dx)) {
        corners += 1;
      }
    }
  }

  return corners / 4;
}

function report(raw: Uint8Array): void {
  console.log(`day 03  part 1: ${part1(raw)}  part 2: ${part2(raw)}`);
}

// Every worked example from the puzzle text, both parts: the grid-aligned
// squares of part 1, then the rotated ones from part 2.
const EXAMPLES: ReadonlyArray<[string, number, number]> = [
  ["#...#\n.....\n.....\n.....\n#...#\n", 1, 1],
  [".#..#\n.....\n.....\n.#..#\n.....\n", 1, 1],
  [".....\n.....\n.##..\n.##..\n.....\n", 1, 1],
  ["#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 1, 5],
  ["#..#\n.##.\n.##.\n#..#\n", 2, 2],
  ["#...#\n.....\n..#.#\n.....\n#.#.#\n", 2, 2],
  ["#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n", 2, 4],
  [".##..\n.##.#\n.....\n#.##.\n..##.\n", 2, 3],
  ["#.#.#\n.....\n#.#.#\n.....\n#.#.#\n", 5, 6],
  ["#####\n#####\n#####\n#####\n#####\n", 30, 50],
  [".#...\n....#\n.....\n#....\n...#.\n", 0, 1],
  ["..#..\n.....\n#...#\n.....\n..#..\n", 0, 1],
  ["....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n", 0, 1],
  ["#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n", 5, 6],
  ["..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n", 0, 6],
  ["#######\n#######\n#######\n#######\n#######\n#######\n#######\n", 91, 196],
];

function check(): number {
  const problems = EXAMPLES.flatMap(([text, wantAligned, wantAny]) => {
    const map = Buffer.from(text, "ascii");
    const aligned = part1(map);
    const any = part2(map);

    return aligned === wantAligned && any === wantAny
      ? []
      : [`${text.split("\n")[0]}... -> ${aligned}/${any} (want ${wantAligned}/${wantAny})`];
  });

  console.log(problems.length ? problems.join("\n") : "ok");
  return problems.length ? 1 : 0;
}

function bench(raw: Uint8Array): void {
  for (const [name, solve] of [
    ["part 1", part1],
    ["part 2", part2],
  ] as const) {
    let best = Number.POSITIVE_INFINITY;

    for (let run = 0; run < 20; run++) {
      const started = process.hrtime.bigint();
      solve(raw);
      const elapsed = Number(process.hrtime.bigint() - started);
      best = Math.min(best, elapsed);
    }

    console.log(`best ${(best / 1e6).toFixed(1)} ms per solve (${name})`);
  }
}

function main(argv: string[]): number {
  if (argv.includes("--help")) {
    console.log("usage: day03.ts [--check | --bench]");
    return 0;
  }

  if (argv.includes("--check")) {
    return check();
  }

  const raw = readFileSync(INPUT);

  if (argv.includes("--bench")) {
    bench(raw);
    return 0;
  }

  report(raw);
  return 0;
}

process.exit(main(process.argv.slice(2)));
