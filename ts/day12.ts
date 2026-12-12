// Day 12 in TypeScript, run by Bun.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day12.txt from the repository root, printing the same line as they do.
// Same algorithm as the Rust version — each room type is summarised by the
// distances between its four doorways, composed one level at a time from its
// side×side grid of blocks one level down — so diffing this file against
// rust/src/days/day12.rs is the two languages.
//
// What is worth knowing here, and differs from the other four:
//
//   - A distance is a `number`. The answer is 8.35 × 10^14, and JavaScript
//     integers are exact to 2^53, so no `BigInt` is needed anywhere — and
//     `FAR` is `Number.MAX_SAFE_INTEGER`, still an integer, so comparisons stay
//     the integer ones.
//   - The priority queue is a class over two parallel arrays. JavaScript has no
//     stdlib heap, and `pop()` returning a `[steps, node]` tuple would allocate
//     one array per node, so the popped distance is read off a field instead.
//   - A name grid is a `string` and the room it names is its `charCodeAt`; the
//     name-to-room table is a `Uint8Array(128)` of 255s, which is the same call
//     as Rust's `[u8; 128]` and not a `Map` of 36 entries.
//   - `raw.split("\n")` then filtering the empties is all the parsing there is:
//     the blank lines in the file carry no information, and every remaining run
//     of rows is exactly `side` rows long.
//
// Run: bun ts/day12.ts      (or: make ts N=12)

import { readFileSync } from "node:fs";

const INPUT = "inputs/day12.txt";

/** A distance no path has: room to add a level's worth of steps without wrapping. */
const FAR = Number.MAX_SAFE_INTEGER;

/** The four doorways, in an order that makes the opposite one `side ^ 1`. */
const UP = 0;
const DOWN = 1;
const LEFT = 2;
const RIGHT = 3;

/** Where each doorway is on a grid, as a step. Indexed by doorway. */
const STEP: ReadonlyArray<readonly [number, number]> = [
  [-1, 0],
  [1, 0],
  [0, -1],
  [0, 1],
];

/** The distances between each pair of a block's four doorways. */
type Doors = number[][];

/** A schematic: every room type, and which one the workshop starts from. */
interface Schematic {
  side: number;
  /** Name byte code to room index, 255 for a name the input never uses. */
  index: Uint8Array;
  /** Each room's name grid, row-major, `side * side` characters. */
  layouts: string[];
  /** Each room's wall diagram, same layout, `.` for floor and `#` for wall. */
  floors: string[];
  /** The room the workshop starts from: `T`. */
  start: number;
}

/**
 * Every room. The file is a header, a blank line, the name grid, a blank line,
 * the wall diagram; blank lines are dropped first, so what is left is one run of
 * `side` rows after another, and the first block's first row measures `side`.
 */
function parse(raw: string): Schematic {
  const rows = raw
    .split("\n")
    .map((row) => row.replace(/\r$/, ""))
    .filter((row) => row.length > 0);

  const index = new Uint8Array(128).fill(255);
  const layouts: string[] = [];
  const floors: string[] = [];
  let side = 0;
  let at = 0;

  while (at < rows.length) {
    const head = rows[at];
    at += 1;
    if (!head.startsWith('Room "')) {
      continue;
    }

    const name = head.charCodeAt(6);
    if (side === 0) {
      side = rows[at].length;
    }

    const layout = rows.slice(at, at + side).join("");
    at += side;
    const floor = rows.slice(at, at + side).join("");
    at += side;

    if (index[name] === 255) {
      index[name] = layouts.length;
      layouts.push(layout);
      floors.push(floor);
    }
  }

  return { side, index, layouts, floors, start: index["T".charCodeAt(0)] };
}

/**
 * Distances between one mundane room's four doorways, from four breadth-first
 * searches over its floor. A doorway that cannot reach another stays `FAR`: most
 * rooms connect only two or three of their sides.
 */
function doorwayDistances(floor: string, side: number): Doors {
  const middle = Math.floor(side / 2);
  const doorway: ReadonlyArray<readonly [number, number]> = [
    [0, middle],
    [side - 1, middle],
    [middle, 0],
    [middle, side - 1],
  ];

  const doors: Doors = [
    [FAR, FAR, FAR, FAR],
    [FAR, FAR, FAR, FAR],
    [FAR, FAR, FAR, FAR],
    [FAR, FAR, FAR, FAR],
  ];

  for (let from = 0; from < 4; from++) {
    const first = doorway[from][0] * side + doorway[from][1];
    const distance = new Map<number, number>([[first, 0]]);
    const queue = [first];

    // `queue` grows while it is walked: a plain array is the queue, exactly as in
    // the Python version, and there is no index to step by hand.
    for (let head = 0; head < queue.length; head++) {
      const here = queue[head];
      const hereRow = Math.floor(here / side);
      const hereColumn = here % side;
      const steps = distance.get(here)! + 1;

      for (const [down, across] of STEP) {
        const nextRow = hereRow + down;
        const nextColumn = hereColumn + across;
        if (nextRow < 0 || nextColumn < 0 || nextRow >= side || nextColumn >= side) {
          continue;
        }
        const next = nextRow * side + nextColumn;
        if (floor[next] !== "." || distance.has(next)) {
          continue;
        }
        distance.set(next, steps);
        queue.push(next);
      }
    }

    for (let to = 0; to < 4; to++) {
      const reached = distance.get(doorway[to][0] * side + doorway[to][1]);
      if (reached !== undefined) {
        doors[from][to] = reached;
      }
    }
  }

  return doors;
}

/** A binary min-heap of (distance, node), over two parallel arrays. */
class Waiting {
  private steps: number[] = [];
  private nodes: number[] = [];

  /** The distance of the node the last `pop` returned. */
  popped = 0;

  get size(): number {
    return this.steps.length;
  }

  clear(): void {
    this.steps.length = 0;
    this.nodes.length = 0;
  }

  push(steps: number, node: number): void {
    const keys = this.steps;
    const values = this.nodes;
    let at = keys.length;
    keys.push(steps);
    values.push(node);

    while (at > 0) {
      const parent = (at - 1) >> 1;
      if (keys[parent] <= steps) {
        break;
      }
      keys[at] = keys[parent];
      values[at] = values[parent];
      at = parent;
    }

    keys[at] = steps;
    values[at] = node;
  }

  pop(): number {
    const keys = this.steps;
    const values = this.nodes;
    const node = values[0];
    this.popped = keys[0];

    const last = keys.length - 1;
    const lastSteps = keys[last];
    const lastNode = values[last];
    keys.length = last;
    values.length = last;

    if (last > 0) {
      let at = 0;
      for (;;) {
        let child = 2 * at + 1;
        if (child >= last) {
          break;
        }
        if (child + 1 < last && keys[child + 1] < keys[child]) {
          child += 1;
        }
        if (keys[child] >= lastSteps) {
          break;
        }
        keys[at] = keys[child];
        values[at] = values[child];
        at = child;
      }
      keys[at] = lastSteps;
      values[at] = lastNode;
    }

    return node;
  }
}

/**
 * Every room's summary, one level up: a shortest-path search over the room's
 * side×side grid of blocks, where walking inside a block costs what the level
 * below says and crossing a doorway costs one step. The block's own four
 * doorways are the middle child's, which is the middle of the middle row of the
 * whole block at every level.
 */
function oneLevelUp(below: Doors[], schematic: Schematic): Doors[] {
  const { side, index, layouts } = schematic;
  const nodes = side * side * 4;
  const middle = Math.floor(side / 2);
  const doorway = [
    middle * 4 + UP,
    ((side - 1) * side + middle) * 4 + DOWN,
    (middle * side) * 4 + LEFT,
    (middle * side + side - 1) * 4 + RIGHT,
  ];

  const above: Doors[] = [];
  const distance = new Array<number>(nodes).fill(FAR);
  const waiting = new Waiting();

  for (let kind = 0; kind < below.length; kind++) {
    const layout = layouts[kind];
    const summary: Doors = [
      [FAR, FAR, FAR, FAR],
      [FAR, FAR, FAR, FAR],
      [FAR, FAR, FAR, FAR],
      [FAR, FAR, FAR, FAR],
    ];

    for (let from = 0; from < 4; from++) {
      distance.fill(FAR);
      waiting.clear();

      const source = doorway[from];
      distance[source] = 0;
      waiting.push(0, source);

      while (waiting.size > 0) {
        const node = waiting.pop();
        const steps = waiting.popped;
        if (steps > distance[node]) {
          continue;
        }

        const door = node % 4;
        const cell = (node - door) / 4;
        const row = Math.floor(cell / side);
        const column = cell % side;

        const inside = below[index[layout.charCodeAt(cell)]];
        for (let to = 0; to < 4; to++) {
          const cost = inside[door][to];
          if (cost === FAR) {
            continue;
          }
          const next = cell * 4 + to;
          const reached = steps + cost;
          if (reached < distance[next]) {
            distance[next] = reached;
            waiting.push(reached, next);
          }
        }

        const [down, across] = STEP[door];
        const nextRow = row + down;
        const nextColumn = column + across;
        if (nextRow < 0 || nextColumn < 0 || nextRow >= side || nextColumn >= side) {
          continue;
        }
        // `door ^ 1` is the opposite doorway: up/down differ in the low bit, and
        // so do left/right.
        const next = (nextRow * side + nextColumn) * 4 + (door ^ 1);
        const reached = steps + 1;
        if (reached < distance[next]) {
          distance[next] = reached;
          waiting.push(reached, next);
        }
      }

      for (let to = 0; to < 4; to++) {
        summary[from][to] = distance[doorway[to]];
      }
    }

    above.push(summary);
  }

  return above;
}

/**
 * Fewest steps from the leftmost column to the rightmost, after `expansions`
 * recursive expansions of room T. No expansion at all is already level 2 — T's
 * name grid, deployed — so the number of composition steps is one more.
 */
function across(raw: string, expansions: number): number {
  const schematic = parse(raw);

  let level = schematic.floors.map((floor) => doorwayDistances(floor, schematic.side));
  for (let e = 0; e <= expansions; e++) {
    level = oneLevelUp(level, schematic);
  }

  return level[schematic.start][LEFT][RIGHT];
}

function part1(raw: string): number {
  return across(raw, 8);
}

// The worked example: four 5×5 rooms — T, t, 9 and 2 — wound round each other.
const EXAMPLE = `Room "T":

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
`;

function check(): number {
  const problems: string[] = [];

  if (across(EXAMPLE, 0) !== 40) {
    problems.push(`0 expansions -> ${across(EXAMPLE, 0)} (want 40)`);
  }
  if (across(EXAMPLE, 8) !== 19472200) {
    problems.push(`8 expansions -> ${across(EXAMPLE, 8)} (want 19472200)`);
  }

  const schematic = parse(EXAMPLE);
  if (schematic.side !== 5 || schematic.layouts.length !== 4 || schematic.start !== 0) {
    problems.push(
      `example parsed as side ${schematic.side}, ${schematic.layouts.length} rooms, T at ${schematic.start}`,
    );
  }

  console.log(problems.length === 0 ? "ok" : problems.join("\n"));
  return problems.length === 0 ? 0 : 1;
}

function report(raw: string): void {
  // Day 12 has no part 2: the puzzle's second page is the epilogue, with no
  // question in it, so an em dash goes where the other days print an answer.
  console.log(`day 12  part 1: ${part1(raw)}  part 2: —`);
}

function bench(raw: string): void {
  let best = Infinity;

  // A solve is hundreds of milliseconds, so five runs is plenty and twenty
  // would be most of a minute.
  for (let run = 0; run < 5; run++) {
    const started = performance.now();
    part1(raw);
    best = Math.min(best, (performance.now() - started) * 1e3);
  }

  console.log(`best ${best.toFixed(1)} µs per solve (part 1)`);
}

function main(argv: string[]): number {
  if (argv.includes("--help")) {
    console.log("usage: day12.ts [--check | --bench]");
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
