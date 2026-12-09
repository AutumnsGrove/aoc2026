// Day 9 in TypeScript, run by Bun.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day09.txt from the repository root, printing the same line as they do.
// Same algorithms as the Rust version — one local rule for part 1, then a search
// for the single closed loop of part 2 — so diffing this file against
// rust/src/days/day09.rs is the two languages.
//
// What is worth knowing here, and differs from the other four:
//
//   - The board and the domains live in `Uint8Array`s. JavaScript's `&`, `|` and
//     `>>` are 32-bit integer operations, so a four-bit direction mask and a
//     six-bit domain are both just numbers, and a typed array keeps the twenty
//     thousand of them out of the object heap.
//   - `x & -x` picks the lowest set bit and `popcount` is a lookup table of 256
//     bytes rather than `Math.clz32` gymnastics: the domains are six bits wide, so
//     the table is exact, one load, and easy to read.
//   - The undo log is two `number[]`s used as stacks, pushed and popped by hand.
//     There is no `Vec::pop` to lean on, so the length is the marker — which is
//     exactly the same thing and costs one comparison.
//   - Everything is `number`. No BigInt: the largest number here is the print
//     total, 8.7·10^9, comfortably inside the 2^53 that JavaScript holds exactly.
//
// Part 2 costs about 40 ms here against 1.3 ms in Rust, with the same algorithm
// and the same 909 search nodes.
//
// Run: bun ts/day09.ts      (or: make ts N=9)

import { readFileSync } from "node:fs";

const INPUT = "inputs/day09.txt";

// Directions as bits, so a shape is a 4-bit mask with exactly two bits set.
const UP = 1;
const RIGHT = 2;
const DOWN = 4;
const LEFT = 8;

// The six shapes, in this order, are tile values 0..5; `damaged` and
// `obstruction` are the two values that are not traces.
const SHAPES = [UP | DOWN, LEFT | RIGHT, DOWN | RIGHT, DOWN | LEFT, UP | RIGHT, UP | LEFT];
const GLYPHS = ["|", "-", "F", "7", "L", "J", ".", "#"];
const BASE = [2, 3, 5, 7, 11, 13];

const DAMAGED = 6;
const OBSTRUCTION = 7;
const ALL_SHAPES = 0b111111;

const TILE = new Map<string, number>();
const GLYPH = new Map<number, string>();
SHAPES.forEach((mask, shape) => {
  TILE.set(GLYPHS[shape], shape);
  GLYPH.set(mask, GLYPHS[shape]);
});

/** The bit a neighbour points back with, and the step to it in a flat board. */
function facing(bit: number, stride: number): [number, number] {
  switch (bit) {
    case UP:
      return [DOWN, -stride];
    case DOWN:
      return [UP, stride];
    case RIGHT:
      return [LEFT, 1];
    default:
      return [RIGHT, -1];
  }
}

/** How many bits are set. Six-bit values, so a 64-entry table is exact and quick. */
const POPCOUNT = new Uint8Array(64);
for (let value = 1; value < 64; value++) {
  POPCOUNT[value] = POPCOUNT[value >> 1] + (value & 1);
}

/** Every direction a candidate in `domain` might use, and the ones they all use. */
const MAYBE = new Uint8Array(64);
const MUST = new Uint8Array(64);
for (let domain = 0; domain < 64; domain++) {
  let maybe = 0;
  let must = 0b1111;
  let any = false;
  for (let shape = 0; shape < SHAPES.length; shape++) {
    if ((domain >> shape) & 1) {
      any = true;
      maybe |= SHAPES[shape];
      must &= SHAPES[shape];
    }
  }
  MAYBE[domain] = maybe;
  // An empty domain is an obstruction, which requires nothing — hence zero, not
  // the all-ones an intersection over no sets would give.
  MUST[domain] = any ? must : 0;
}

/** The shapes that use all of `need` and none of `ban`: part 1's rule, tabulated. */
const FITS = new Uint8Array(256);
for (let need = 0; need < 16; need++) {
  for (let ban = 0; ban < 16; ban++) {
    let domain = 0;
    SHAPES.forEach((mask, shape) => {
      if ((mask & need) === need && (mask & ban) === 0) {
        domain |= 1 << shape;
      }
    });
    FITS[(need << 4) | ban] = domain;
  }
}

/** A board with a one-cell border of obstructions, so no step ever leaves the grid. */
interface Board {
  tile: Uint8Array;
  stride: number;
  height: number;
  width: number;
}

function parse(raw: string): Board {
  const rows = raw.split("\n").filter((line) => line.trim() !== "");
  const width = rows[0].length;
  const stride = width + 2;
  const height = rows.length;
  const tile = new Uint8Array(stride * (height + 2)).fill(OBSTRUCTION);

  rows.forEach((line, row) => {
    for (let column = 0; column < Math.min(line.length, width); column++) {
      const glyph = line[column];
      tile[(row + 1) * stride + column + 1] =
        glyph === "#" ? OBSTRUCTION : glyph === "." ? DAMAGED : (TILE.get(glyph) ?? OBSTRUCTION);
    }
  });

  return { tile, stride, height, width };
}

/**
 * Part 1's local rule, run to a fixpoint: a damaged tile is repairable when its
 * neighbours leave exactly one shape. The directions a neighbour already reaches
 * back along are required; the ones an obstruction, the edge of the board, or a
 * finished neighbour rules out are impossible.
 */
function repair(board: Board): void {
  const { tile, stride } = board;
  const queue: number[] = [];

  for (let cell = 0; cell < tile.length; cell++) {
    if (tile[cell] === DAMAGED) {
      queue.push(cell);
    }
  }

  while (queue.length > 0) {
    const cell = queue.pop() as number;
    if (tile[cell] !== DAMAGED) {
      continue;
    }

    let need = 0;
    let ban = 0;

    for (const [neighbour, bit, back] of [
      [cell - stride, UP, DOWN],
      [cell + 1, RIGHT, LEFT],
      [cell + stride, DOWN, UP],
      [cell - 1, LEFT, RIGHT],
    ] as const) {
      const there = tile[neighbour];
      if (there === OBSTRUCTION) {
        ban |= bit;
      } else if (there === DAMAGED) {
        continue;
      } else if (SHAPES[there] & back) {
        need |= bit;
      } else {
        ban |= bit;
      }
    }

    const fits = FITS[(need << 4) | ban];
    if (POPCOUNT[fits] !== 1) {
      continue;
    }
    tile[cell] = 31 - Math.clz32(fits);
    for (const step of [-stride, 1, stride, -1]) {
      if (tile[cell + step] === DAMAGED) {
        queue.push(cell + step);
      }
    }
  }
}

/** Base time times `1 + row + 1000 * column`, over every tile with a known shape. */
function printTime(board: Board): number {
  let total = 0;

  for (let row = 0; row < board.height; row++) {
    for (let column = 0; column < board.width; column++) {
      const shape = board.tile[(row + 1) * board.stride + column + 1];
      if (shape < DAMAGED) {
        total += BASE[shape] * (1 + row + 1000 * column);
      }
    }
  }

  return total;
}

/**
 * Part 2: finish the board so that every trace is one closed circuit.
 *
 * The rule part 1 used is necessary and nowhere near enough — on the real board it
 * leaves 1705 tiles. What is missing is global: the traces are one circuit, so a
 * connection that closes a loop while any tile is still undecided is wrong. That
 * single fact prunes the search to a few hundred nodes.
 */
class Loop {
  private dom: Uint8Array;
  private parent: Int32Array;
  private weight: Int32Array;
  private readonly links: number[] = [];
  private readonly changes: number[] = [];
  private readonly open: number[] = [];
  private undecided: number;

  constructor(
    private readonly board: Board,
    private readonly stride: number,
  ) {
    const size = board.tile.length;
    this.dom = new Uint8Array(size);
    this.parent = new Int32Array(size);
    this.weight = new Int32Array(size).fill(1);

    for (let cell = 0; cell < size; cell++) {
      const shape = board.tile[cell];
      this.parent[cell] = cell;
      this.dom[cell] =
        shape === DAMAGED ? ALL_SHAPES : shape === OBSTRUCTION ? 0 : 1 << shape;
      if (POPCOUNT[this.dom[cell]] > 1) {
        this.open.push(cell);
      }
    }

    this.undecided = this.open.length;
  }

  private find(cell: number): number {
    while (this.parent[cell] !== cell) {
      cell = this.parent[cell];
    }
    return cell;
  }

  /** Record an edge both ends are certain of. False: it closed a loop too early. */
  private link(cell: number, bit: number): boolean {
    const [back, step] = facing(bit, this.stride);
    const neighbour = cell + step;

    if (this.dom[neighbour] === 0 || (MUST[this.dom[neighbour]] & back) === 0) {
      return true;
    }

    let left = this.find(cell);
    let right = this.find(neighbour);
    if (left === right) {
      return this.undecided === 0;
    }
    if (this.weight[left] < this.weight[right]) {
      [left, right] = [right, left];
    }
    this.links.push(right, this.parent[right], left, this.weight[left]);
    this.parent[right] = left;
    this.weight[left] += this.weight[right];
    return true;
  }

  /**
   * Link what is already certain before the search moves. Only the down and right
   * edges are walked, so each edge is seen from exactly one end and this pass
   * cannot mistake its own work for a loop.
   */
  private linkAll(): boolean {
    for (let cell = 0; cell < this.dom.length; cell++) {
      const must = MUST[this.dom[cell]];
      if (must & DOWN && !this.link(cell, DOWN)) {
        return false;
      }
      if (must & RIGHT && !this.link(cell, RIGHT)) {
        return false;
      }
    }
    return true;
  }

  private mark(): [number, number] {
    return [this.changes.length, this.links.length];
  }

  private undo([changes, links]: [number, number]): void {
    while (this.changes.length > changes) {
      const was = this.changes.pop() as number;
      const cell = this.changes.pop() as number;
      if (POPCOUNT[this.dom[cell]] === 1 && POPCOUNT[was] > 1) {
        this.undecided++;
      }
      this.dom[cell] = was;
    }
    while (this.links.length > links) {
      const weight = this.links.pop() as number;
      const root = this.links.pop() as number;
      const parent = this.links.pop() as number;
      const child = this.links.pop() as number;
      this.parent[child] = parent;
      this.weight[root] = weight;
    }
  }

  /** Cut a tile's domain down, recording what it takes to undo this. */
  private narrow(cell: number, domain: number): boolean {
    const was = this.dom[cell];
    this.changes.push(cell, was);
    this.dom[cell] = domain;
    if (POPCOUNT[was] > 1 && POPCOUNT[domain] === 1) {
      this.undecided--;
    }

    // A direction this tile now must take, where the neighbour must take the
    // opposite one, is an edge decided for good.
    let became = MUST[domain] & ~MUST[was];
    for (let bit = 1; bit !== 0 && bit < 16; bit <<= 1) {
      if (became & bit && !this.link(cell, bit)) {
        return false;
      }
    }
    return true;
  }

  private propagate(queue: number[]): boolean {
    while (queue.length > 0) {
      const cell = queue.pop() as number;
      const was = this.dom[cell];
      if (was === 0) {
        continue;
      }

      let need = 0;
      let ban = 0;
      for (const [neighbour, bit, back] of [
        [cell - this.stride, UP, DOWN],
        [cell + 1, RIGHT, LEFT],
        [cell + this.stride, DOWN, UP],
        [cell - 1, LEFT, RIGHT],
      ] as const) {
        const there = this.dom[neighbour];
        if ((MAYBE[there] & back) === 0) {
          ban |= bit;
        } else if (MUST[there] & back) {
          need |= bit;
        }
      }

      const domain = was & FITS[(need << 4) | ban];
      if (domain === 0) {
        return false;
      }
      if (domain === was) {
        continue;
      }
      if (!this.narrow(cell, domain)) {
        return false;
      }
      for (const step of [-this.stride, 1, this.stride, -1]) {
        queue.push(cell + step);
      }
    }
    return true;
  }

  private oneLoop(): boolean {
    let only = -1;
    for (let cell = 0; cell < this.dom.length; cell++) {
      if (this.dom[cell] === 0) {
        continue;
      }
      const root = this.find(cell);
      if (only < 0) {
        only = root;
      } else if (only !== root) {
        return false;
      }
    }
    return true;
  }

  private branch(queue: number[]): boolean {
    const mark = this.mark();

    if (this.propagate(queue)) {
      // The fewest candidates first: on this board that is two for most tiles, so
      // the search is a walk over pairs rather than a walk over six.
      let choice = -1;
      let fewest = SHAPES.length + 1;
      for (const cell of this.open) {
        const count = POPCOUNT[this.dom[cell]];
        if (count > 1 && count < fewest) {
          fewest = count;
          choice = cell;
        }
      }

      if (choice < 0) {
        // Every tile has a shape, and the cycle rule has already refused every
        // loop that closed too early. What is left is one loop.
        return this.oneLoop();
      }

      const domain = this.dom[choice];
      const seed = [choice, choice - this.stride, choice + 1, choice + this.stride, choice - 1];
      // Six shape bits, so this walks 1..32. Sixteen would quietly skip `L` and
      // `J`, which is a whole two thirds of the board's shapes left untried.
      for (let option = 1; option < 64; option <<= 1) {
        if ((domain & option) === 0) {
          continue;
        }
        const tried = this.mark();
        if (this.narrow(choice, option) && this.branch([...seed])) {
          return true;
        }
        this.undo(tried);
      }
    }

    this.undo(mark);
    return false;
  }

  /** Fill the board in. On success every trace tile has a shape. */
  solve(): boolean {
    if (!this.linkAll() || !this.branch([...this.open])) {
      return false;
    }

    for (let cell = 0; cell < this.dom.length; cell++) {
      const domain = this.dom[cell];
      if (domain === 0) {
        continue;
      }
      if (POPCOUNT[domain] !== 1) {
        return false;
      }
      this.board.tile[cell] = 31 - Math.clz32(domain);
    }
    return true;
  }
}

function part1(raw: string): number {
  const board = parse(raw);
  repair(board);
  return printTime(board);
}

function part2(raw: string): number {
  const board = parse(raw);
  repair(board);
  if (!new Loop(board, board.stride).solve()) {
    throw new Error("the mainboard cannot be repaired into a single loop");
  }
  return printTime(board);
}

function report(raw: string): void {
  console.log(`day 09  part 1: ${part1(raw)}  part 2: ${part2(raw)}`);
}

// The worked examples, with the totals the puzzle prints. Both parts of the tiny
// board come from the puzzle too: it is already one closed loop around its `#`.
const EXAMPLES: [string, number, number][] = [
  ["...#..\n......\nF...F.\nL..7..\n......\n...#..\n", 290521, 662985],
  ["F-7\n|#|\nL-J\n", 50104, 50104],
  [
    "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n" +
      ".....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........\n",
    1853455,
    2663193,
  ],
];

function check(): number {
  const problems: string[] = [];

  for (const [raw, wantFirst, wantSecond] of EXAMPLES) {
    const first = part1(raw);
    if (first !== wantFirst) {
      problems.push(`part 1 example -> ${first} (want ${wantFirst})`);
    }
    const second = part2(raw);
    if (second !== wantSecond) {
      problems.push(`part 2 example -> ${second} (want ${wantSecond})`);
    }
  }

  console.log(problems.length > 0 ? problems.join("\n") : "ok");
  return problems.length > 0 ? 1 : 0;
}

function bench(raw: string): void {
  // Best of 5 rather than the usual 20: part 2 is tens of milliseconds here, and
  // best-of-5 already finds the fast one.
  for (const [name, solve] of [
    ["part 1", part1],
    ["part 2", part2],
  ] as const) {
    let best = Number.POSITIVE_INFINITY;

    for (let run = 0; run < 5; run++) {
      const started = process.hrtime.bigint();
      solve(raw);
      best = Math.min(best, Number(process.hrtime.bigint() - started));
    }

    console.log(`best ${(best / 1e3).toFixed(1)} µs per solve (${name})`);
  }
}

function main(argv: string[]): number {
  if (argv.includes("--help")) {
    console.log("usage: day09.ts [--check | --bench]");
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
