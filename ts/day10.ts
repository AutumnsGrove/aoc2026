// Day 10 in TypeScript: robots, shelters and one broadcast instruction at a time.
//
// Same rule as the other four implementations — the whole process, reading
// inputs/day10.txt from the repository root, printing the same line — because a
// comparison that quietly excludes file I/O or start-up compares nothing.
//
// Same algorithms as the Rust version: BFS distances plus a subset DP for part 1,
// one automaton per crystal-isolated maze plus A* for part 2. What is TypeScript
// here, and not Rust with different punctuation:
//
//   - A grid is a string[], and a cell is a flat `y * width + x` number. Part 1's
//     distances are `Int32Array`s; part 2's automata use `Int32Array` transitions
//     and an `Int32Array` of distances, which is the closest Bun gives to the
//     Rust slices without reaching for an npm package.
//   - The assignment is a `number[]` indexed by shelter bitmask, with `1 << n`
//     and `mask & -mask`; money is not involved and Number is exact well past the
//     distances here.
//   - Part 2's packed product key is a `bigint`. Twelve robots need 60 bits,
//     which is past Number's 53 exact bits, so `1n << BigInt(shift)` is the tool.
//   - `Map<bigint, number>` is the visited table and a small `MinHeap` class is
//     the A* open list. `container/heap` has no TypeScript equivalent, and a sort
//     per node would turn this into a different, slower algorithm.
//   - The heuristic is the largest remaining robot-to-shelter distance: one
//     broadcast moves each robot at most one step, so the slowest robot sets the
//     floor.
//
// Run by Bun (`bun ts/day10.ts`), as `make ts` does. Node's TypeScript support
// costs a flat ~21 ms before the program starts, which is a different measurement.

import { readFileSync } from "node:fs";

const INPUT = "inputs/day10.txt";
const INF = Number.MAX_SAFE_INTEGER / 4;

// Up, down, left, right — the order every automaton is indexed by.
const STEP_X = [0, 0, -1, 1];
const STEP_Y = [-1, 1, 0, 0];

interface Grid {
  rows: string[];
  width: number;
  height: number;
}

function regions(raw: string): Grid[] {
  const out: Grid[] = [];
  let block: string[] = [];

  for (const line of raw.split(/\r?\n/)) {
    if (line.trim() === "") {
      if (block.length > 0) {
        out.push({ rows: block, width: block[0].length, height: block.length });
        block = [];
      }
    } else {
      block.push(line);
    }
  }

  if (block.length > 0) {
    out.push({ rows: block, width: block[0].length, height: block.length });
  }
  return out;
}

function positions(grid: Grid, wanted: string): number[] {
  const out: number[] = [];
  for (let y = 0; y < grid.height; y++) {
    for (let x = 0; x < grid.width; x++) {
      if (grid.rows[y][x] === wanted) {
        out.push(y * grid.width + x);
      }
    }
  }
  return out;
}

function walkable(grid: Grid, cell: number): boolean {
  return grid.rows[Math.floor(cell / grid.width)][cell % grid.width] !== "#";
}

function neighbours(grid: Grid, cell: number): number[] {
  const x = cell % grid.width;
  const y = Math.floor(cell / grid.width);
  const out: number[] = [];

  for (let direction = 0; direction < 4; direction++) {
    const nx = x + STEP_X[direction];
    const ny = y + STEP_Y[direction];
    if (nx >= 0 && nx < grid.width && ny >= 0 && ny < grid.height) {
      out.push(ny * grid.width + nx);
    }
  }
  return out;
}

// Part 1: shortest walking distance from every robot to every shelter, then the
// cheapest pairing. `unreachable` where packs of crystals separate the two.
function costs(grid: Grid, robots: number[], shelters: number[]): number[][] {
  const cells = grid.width * grid.height;
  const matrix: number[][] = [];

  for (const start of robots) {
    const dist = new Int32Array(cells).fill(-1);
    dist[start] = 0;
    const queue = [start];

    for (let head = 0; head < queue.length; head++) {
      const here = queue[head];
      for (const next of neighbours(grid, here)) {
        if (dist[next] === -1 && walkable(grid, next)) {
          dist[next] = dist[here] + 1;
          queue.push(next);
        }
      }
    }

    matrix.push(shelters.map((shelter) => (dist[shelter] === -1 ? INF : dist[shelter])));
  }

  return matrix;
}

function popcount(mask: number): number {
  let count = 0;
  while (mask !== 0) {
    mask &= mask - 1;
    count++;
  }
  return count;
}

// best[mask] is the least cost of filling the shelters in `mask` with the first
// popcount(mask) robots. Every transition adds a shelter, so one forward pass
// over increasing masks is the whole dynamic program.
function assignment(cost: number[][]): number {
  const n = cost.length;
  const full = 1 << n;
  const best = new Array<number>(full).fill(INF);
  best[0] = 0;

  for (let mask = 0; mask < full; mask++) {
    const robot = popcount(mask);
    if (robot === n || best[mask] === INF) {
      continue;
    }
    for (let shelter = 0; shelter < n; shelter++) {
      if ((mask & (1 << shelter)) !== 0) {
        continue;
      }
      const next = mask | (1 << shelter);
      const total = best[mask] + cost[robot][shelter];
      if (total < best[next]) {
        best[next] = total;
      }
    }
  }

  return best[full - 1];
}

interface Automaton {
  // transitions[state * 4 + direction] is the next state.
  transitions: Int32Array;
  start: number;
  goal: number;
  // Steps from every cell to the shelter, for A*.
  dist: Int32Array;
}

// Every component here holds exactly one robot and one shelter, so a component is
// a deterministic automaton over that robot's cell. A direction into a crystal is
// a self-loop: the robot waits.
function automata(grid: Grid): Automaton[] {
  const cells = grid.width * grid.height;
  const seen = new Uint8Array(cells);
  const out: Automaton[] = [];

  for (let seed = 0; seed < cells; seed++) {
    if (seen[seed] !== 0 || !walkable(grid, seed)) {
      continue;
    }

    const members: number[] = [];
    const stack = [seed];
    seen[seed] = 1;

    while (stack.length > 0) {
      const here = stack.pop()!;
      members.push(here);
      for (const next of neighbours(grid, here)) {
        if (seen[next] === 0 && walkable(grid, next)) {
          seen[next] = 1;
          stack.push(next);
        }
      }
    }
    members.sort((a, b) => a - b);

    const local = new Int32Array(cells).fill(-1);
    members.forEach((cell, index) => {
      local[cell] = index;
    });

    let start = -1;
    let goal = -1;
    for (let index = 0; index < members.length; index++) {
      const cell = members[index];
      const glyph = grid.rows[Math.floor(cell / grid.width)][cell % grid.width];
      if (glyph === "@") {
        start = index;
      } else if (glyph === "S") {
        goal = index;
      }
    }
    if (start < 0 || goal < 0) {
      throw new Error("a component without exactly one robot and one shelter");
    }

    const transitions = new Int32Array(members.length * 4);
    for (let index = 0; index < members.length; index++) {
      const cell = members[index];
      for (let direction = 0; direction < 4; direction++) {
        const nx = (cell % grid.width) + STEP_X[direction];
        const ny = Math.floor(cell / grid.width) + STEP_Y[direction];
        const target =
          nx >= 0 && nx < grid.width && ny >= 0 && ny < grid.height ? ny * grid.width + nx : -1;
        transitions[index * 4 + direction] =
          target >= 0 && walkable(grid, target) ? local[target] : index;
      }
    }

    const dist = new Int32Array(members.length).fill(-1);
    dist[goal] = 0;
    const queue = [goal];
    for (let head = 0; head < queue.length; head++) {
      const state = queue[head];
      for (const next of neighbours(grid, members[state])) {
        if (!walkable(grid, next)) {
          continue;
        }
        const to = local[next];
        if (dist[to] === -1) {
          dist[to] = dist[state] + 1;
          queue.push(to);
        }
      }
    }

    out.push({ transitions, start, goal, dist });
  }

  return out;
}

interface Entry {
  f: number;
  g: number;
  key: bigint;
}

class MinHeap {
  private items: Entry[] = [];

  get size(): number {
    return this.items.length;
  }

  push(entry: Entry): void {
    this.items.push(entry);
    let at = this.items.length - 1;
    while (at > 0) {
      const parent = (at - 1) >> 1;
      if (!this.before(this.items[at], this.items[parent])) {
        break;
      }
      [this.items[at], this.items[parent]] = [this.items[parent], this.items[at]];
      at = parent;
    }
  }

  pop(): Entry {
    const top = this.items[0];
    const last = this.items.pop()!;
    if (this.items.length > 0) {
      this.items[0] = last;
      let at = 0;
      for (;;) {
        const left = at * 2 + 1;
        const right = left + 1;
        let smallest = at;
        if (left < this.items.length && this.before(this.items[left], this.items[smallest])) {
          smallest = left;
        }
        if (right < this.items.length && this.before(this.items[right], this.items[smallest])) {
          smallest = right;
        }
        if (smallest === at) {
          break;
        }
        [this.items[at], this.items[smallest]] = [this.items[smallest], this.items[at]];
        at = smallest;
      }
    }
    return top;
  }

  private before(a: Entry, b: Entry): boolean {
    if (a.f !== b.f) {
      return a.f < b.f;
    }
    if (a.g !== b.g) {
      return a.g < b.g;
    }
    return a.key < b.key;
  }
}

function bitsFor(states: number): number {
  let bits = 0;
  for (let size = states - 1; size > 0; size >>= 1) {
    bits++;
  }
  return bits;
}

// The shortest direction word that parks every robot in its own shelter: A* over
// the product of the automata, keyed by one packed bigint.
function broadcast(comps: Automaton[]): number {
  const shifts: number[] = [];
  const masks: bigint[] = [];
  let shift = 0;

  for (const comp of comps) {
    const bits = bitsFor(comp.dist.length);
    shifts.push(shift);
    masks.push(bits === 0 ? 0n : (1n << BigInt(bits)) - 1n);
    shift += bits;
  }
  if (shift > 64) {
    throw new Error("the product state does not fit in 64 bits");
  }

  const state = (key: bigint, index: number): number =>
    Number((key >> BigInt(shifts[index])) & masks[index]);

  let start = 0n;
  let goal = 0n;
  comps.forEach((comp, index) => {
    start |= BigInt(comp.start) << BigInt(shifts[index]);
    goal |= BigInt(comp.goal) << BigInt(shifts[index]);
  });

  const heuristic = (key: bigint): number => {
    let worst = 0;
    comps.forEach((comp, index) => {
      const distance = comp.dist[state(key, index)];
      if (distance > worst) {
        worst = distance;
      }
    });
    return worst;
  };

  const best = new Map<bigint, number>([[start, 0]]);
  const open = new MinHeap();
  open.push({ f: heuristic(start), g: 0, key: start });

  while (open.size > 0) {
    const here = open.pop();
    if (best.get(here.key) !== here.g) {
      continue;
    }
    if (here.key === goal) {
      return here.g;
    }

    const next = [0n, 0n, 0n, 0n];
    const floor = [0, 0, 0, 0];
    comps.forEach((comp, index) => {
      const from = state(here.key, index) * 4;
      for (let direction = 0; direction < 4; direction++) {
        const to = comp.transitions[from + direction];
        next[direction] |= BigInt(to) << BigInt(shifts[index]);
        if (comp.dist[to] > floor[direction]) {
          floor[direction] = comp.dist[to];
        }
      }
    });

    const spent = here.g + 1;
    for (let direction = 0; direction < 4; direction++) {
      const candidate = next[direction];
      if ((best.get(candidate) ?? INF) <= spent) {
        continue;
      }
      best.set(candidate, spent);
      open.push({ f: spent + floor[direction], g: spent, key: candidate });
    }
  }

  throw new Error("no broadcast word parks every robot");
}

function part1(raw: string): number {
  let product = 1;
  for (const grid of regions(raw)) {
    const robots = positions(grid, "@");
    const shelters = positions(grid, "S");
    product *= assignment(costs(grid, robots, shelters));
  }
  return product;
}

function part2(raw: string): number {
  let product = 1;
  for (const grid of regions(raw)) {
    product *= broadcast(automata(grid));
  }
  return product;
}

function report(raw: string): void {
  console.log(`day 10  part 1: ${part1(raw)}  part 2: ${part2(raw)}`);
}

// The three worked regions, with both parts' totals from the puzzle.
const EXAMPLE = `###################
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
`;

function check(): number {
  const problems: string[] = [];

  const first = part1(EXAMPLE);
  if (first !== 48384) {
    problems.push(`part 1 example -> ${first} (want 48384)`);
  }
  const second = part2(EXAMPLE);
  if (second !== 11424) {
    problems.push(`part 2 example -> ${second} (want 11424)`);
  }

  const want = [
    [28, 21],
    [36, 16],
    [48, 34],
  ];
  regions(EXAMPLE).forEach((grid, index) => {
    const a = assignment(costs(grid, positions(grid, "@"), positions(grid, "S")));
    const b = broadcast(automata(grid));
    if (a !== want[index][0] || b !== want[index][1]) {
      problems.push(
        `region ${index + 1} -> ${a}, ${b} (want ${want[index][0]}, ${want[index][1]})`,
      );
    }
  });

  console.log(problems.length > 0 ? problems.join("\n") : "ok");
  return problems.length > 0 ? 1 : 0;
}

function bench(raw: string): void {
  // Part 1 is microseconds; part 2 is tens of milliseconds, where best-of-5 is
  // already finding the fast run.
  for (const [name, solve, runs] of [
    ["part 1", part1, 200],
    ["part 2", part2, 5],
  ] as const) {
    let best = Number.POSITIVE_INFINITY;
    for (let run = 0; run < runs; run++) {
      const started = process.hrtime.bigint();
      solve(raw);
      best = Math.min(best, Number(process.hrtime.bigint() - started));
    }
    console.log(`best ${(best / 1e3).toFixed(1)} µs per solve (${name})`);
  }
}

function main(argv: string[]): number {
  if (argv.includes("--help")) {
    console.log("usage: day10.ts [--check | --bench]");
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
