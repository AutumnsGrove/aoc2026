// Day 6 in TypeScript, run by Bun.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day06.txt from the repository root, printing the same line as they do.
// Same algorithm as the Rust version — the wires are adjacency lists, two
// breadth-first searches from a corner give every light a (row, column), and part
// 2 picks which of the eight ways up the grid the three anchor lights say it is —
// so diffing this file against rust/src/days/day06.rs is the two languages.
//
// What is worth knowing here, and differs from the other four:
//
//   - The graph is a `Map<number, number[]>`. Light IDs are 1..2026 but there are
//     only 1 681 of them, so a sparse map beats an array of 2 027 holes — the
//     opposite call from Rust, where an index by ID is free.
//   - A position is `[number, number]`, a tuple type, so `turn` returns one thing
//     and destructuring reads it back. No `{ row, column }` object, no allocation
//     per call from an object literal that TS would widen.
//   - `for (let head = 0; head < queue.length; head++)` is the queue: JavaScript
//     re-reads `.length` every step, so pushing from inside the loop is well
//     defined and no index bookkeeping is needed outside it.
//   - `dist.get(next) ?? 0` never fires — a light is only looked at when it is in
//     the map — but it is what lets `dist.get` return `number` instead of
//     `number | undefined`. `||` would be wrong here: 0 is a real distance.
//
// Run: bun ts/day06.ts      (or: make ts N=6)

import { readFileSync } from "node:fs";

const INPUT = "inputs/day06.txt";

type Position = [number, number];

/** One light to the lights it is wired to, in both directions. */
function wires(raw: string): Map<number, number[]> {
  const adj = new Map<number, number[]>();

  const add = (light: number, neighbour: number) => {
    const near = adj.get(light);
    if (near === undefined) {
      adj.set(light, [neighbour]);
    } else {
      near.push(neighbour);
    }
  };

  for (const line of raw.split(/\s+/)) {
    if (line === "") {
      continue;
    }

    const [light, others] = line.split("-");
    const a = Number(light);

    for (const other of others.split(",")) {
      const b = Number(other);
      add(a, b);
      add(b, a);
    }
  }

  return adj;
}

/**
 * Every light's distance from `start`, and the one that came out furthest.
 *
 * The furthest is the last light discovered: breadth-first order means it is one
 * of the furthest, so nothing has to be compared.
 */
function distances(
  adj: Map<number, number[]>,
  start: number,
): [Map<number, number>, number] {
  const dist = new Map<number, number>([[start, 0]]);
  const queue: number[] = [start];
  let furthest = start;

  for (let head = 0; head < queue.length; head++) {
    const light = queue[head];
    const next = dist.get(light)! + 1;

    for (const neighbour of adj.get(light)!) {
      if (!dist.has(neighbour)) {
        dist.set(neighbour, next);
        furthest = neighbour;
        queue.push(neighbour);
      }
    }
  }

  return [dist, furthest];
}

interface Board {
  /** Light ID to (row, column), in a frame the corners define. */
  cells: Map<number, Position>;
  /** Corner to opposite corner, in steps: `2m` for `m + 1` lights on a side. */
  across: number;
}

/**
 * Every light's position, in a frame where one corner is (0,0) and the corner `m`
 * steps along one edge is (0,m).
 *
 * A light's distance from the first corner is `row + column`; from the second,
 * `row + (m - column)`. Two equations, two unknowns, no drawing.
 */
function board(raw: string): Board {
  const adj = wires(raw);

  // A light touching exactly two others is a corner of the square. `.sort` with
  // a comparator, because the numeric sort would otherwise be lexicographic and
  // put 10 before 2.
  const corners = [...adj]
    .filter(([, near]) => near.length === 2)
    .map(([light]) => light)
    .sort((a, b) => a - b);

  if (corners.length !== 4) {
    throw new Error("the wires do not form a square grid");
  }

  const [fromFirst, far] = distances(adj, corners[0]);
  const across = fromFirst.get(far)!;
  const m = across >> 1;

  const beside = corners.find((corner) => fromFirst.get(corner) === m)!;
  const second = distances(adj, beside)[0];

  const cells = new Map<number, Position>();
  for (const [light, dist] of fromFirst) {
    const row = (dist + second.get(light)! - m) >> 1;
    cells.set(light, [row, dist - row]);
  }

  return { cells, across };
}

/**
 * The eight ways to turn a square over and around: four rotations and four
 * reflections, as `[swap the axes?, sign of the first, sign of the second]`.
 * Nothing else maps a square grid onto itself.
 */
const SYMMETRIES: [boolean, number, number][] = [false, true].flatMap(
  (swap) =>
    [1, -1].flatMap((first) =>
      [1, -1].map((second) => [swap, first, second] as [boolean, number, number]),
    ),
);

function turn(symmetry: [boolean, number, number], at: Position): Position {
  const [swap, first, second] = symmetry;
  const [row, column] = at;

  return swap ? [first * column, second * row] : [first * row, second * column];
}

/**
 * Where light `wanted` lands once lights 1, 2 and 3 sit on `anchors`.
 *
 * One anchor fixes where the grid sits, once the turn is chosen; the other two
 * are what choose the turn, because only one of the eight puts all three there.
 */
function orient(
  board: Board,
  wanted: number,
  anchors: Map<number, Position>,
): Position {
  for (const symmetry of SYMMETRIES) {
    const [x, y] = turn(symmetry, board.cells.get(1)!);
    const [shiftX, shiftY] = [anchors.get(1)![0] - x, anchors.get(1)![1] - y];

    const placed = (light: number): Position => {
      const [row, column] = turn(symmetry, board.cells.get(light)!);
      return [row + shiftX, column + shiftY];
    };

    const fits = [2, 3].every((light) => {
      const [row, column] = placed(light);
      const [wantRow, wantColumn] = anchors.get(light)!;
      return row === wantRow && column === wantColumn;
    });

    if (fits) {
      return placed(wanted);
    }
  }

  throw new Error("no orientation puts lights 1, 2 and 3 where the puzzle says");
}

/** The ID of the light in the middle of the grid. */
function part1(raw: string): number {
  const { cells, across } = board(raw);
  const middle = across >> 2;

  for (const [light, [row, column]] of cells) {
    if (row === middle && column === middle) {
      return light;
    }
  }

  throw new Error("the grid has no middle light");
}

/** Light 1 at 47,30, light 2 at 29,59, light 3 at 56,35. */
const ANCHORS = new Map<number, Position>([
  [1, [47, 30]],
  [2, [29, 59]],
  [3, [56, 35]],
]);

/** The coordinates of light 2026, once the grid is the right way up. */
function part2(raw: string): Position {
  return orient(board(raw), 2026, ANCHORS);
}

function report(raw: string): void {
  const [first, second] = part2(raw);
  console.log(`day 06  part 1: ${part1(raw)}  part 2: ${first},${second}`);
}

// The worked example, and both of its answers: the middle light is 6, and with
// light 1 at 11,20, light 2 at 10,22 and light 3 at 12,20, light 7 is at 12,22.
const EXAMPLE = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";
const EXAMPLE_ANCHORS = new Map<number, Position>([
  [1, [11, 20]],
  [2, [10, 22]],
  [3, [12, 20]],
]);

function check(): number {
  const problems: string[] = [];

  const middle = part1(EXAMPLE);
  if (middle !== 6) {
    problems.push(`part 1 example -> ${middle} (want 6)`);
  }

  const placed = orient(board(EXAMPLE), 7, EXAMPLE_ANCHORS);
  if (placed[0] !== 12 || placed[1] !== 22) {
    problems.push(`part 2 example -> ${placed.join(",")} (want 12,22)`);
  }

  // The frame is whichever corner the input lists first, so this pins the
  // arithmetic rather than one particular choice.
  const { cells, across } = board(EXAMPLE);
  const far = cells.get(3)!;
  const centre = cells.get(6)!;
  if (across !== 4 || far[0] !== 2 || far[1] !== 2 || centre[0] !== 1) {
    problems.push("the corner frame is wrong");
  }

  console.log(problems.length ? problems.join("\n") : "ok");
  return problems.length ? 1 : 0;
}

function bench(raw: string): void {
  // Best of 20, in process: the puzzle without the runtime in the way. Each part
  // gets its own closure, which is how a two-number answer and a one-number
  // answer can both be timed without pretending to be the same shape.
  const measure = (name: string, solve: () => unknown): void => {
    let best = Number.POSITIVE_INFINITY;

    for (let run = 0; run < 20; run++) {
      const started = process.hrtime.bigint();
      solve();
      best = Math.min(best, Number(process.hrtime.bigint() - started));
    }

    console.log(`best ${(best / 1e3).toFixed(1)} µs per solve (${name})`);
  };

  measure("part 1", () => part1(raw));
  measure("part 2", () => part2(raw));
}

function main(argv: string[]): number {
  if (argv.includes("--help")) {
    console.log("usage: day06.ts [--check | --bench]");
    return 0;
  }

  if (argv.includes("--check")) {
    return check();
  }

  const raw = readFileSync(INPUT, "utf8");

  if (argv.includes("--bench")) {
    bench(raw);
    return 0;
  }

  report(raw);
  return 0;
}

process.exit(main(process.argv.slice(2)));
