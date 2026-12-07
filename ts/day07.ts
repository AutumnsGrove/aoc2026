// Day 7 in TypeScript, run by Bun.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day07.txt from the repository root, printing the same line as they do.
// Same algorithm as the Rust version — three kinds of equation between named
// points, swept until a sweep learns nothing new — so diffing this file against
// rust/src/days/day07.rs is the two languages.
//
// What is worth knowing here, and differs from the other four:
//
//   - A rule is a discriminated union: `{ kind: "at" } | { kind: "offset" } |
//     { kind: "midway" }`. A `switch (rule.kind)` then narrows the type in each
//     arm, so `rule.dx` only type-checks where it exists. Rust's enum with a
//     `match` is the same idea with the check at compile time; C's struct with a
//     kind field is the same idea with no check at all.
//   - A location is `[number, number]`, so `known.get(name)` is one call and the
//     pair is read back by destructuring.
//   - `Number("+17")` is 17 and `Number("-17")` is -17, so nothing looks at a
//     sign; the comma split is the only parsing there is.
//   - `raw.split("\n")` then `.split(" ")`: a file read as text, split twice.
//     Bun reads UTF-8 by default and the input is ASCII, so nothing is decoded
//     twice.
//
// Run: bun ts/day07.ts      (or: make ts N=7)

import { readFileSync } from "node:fs";

const INPUT = "inputs/day07.txt";

type Position = [number, number];

type Rule =
  | { kind: "at"; name: number; x: number; y: number }
  | { kind: "offset"; name: number; base: number; dx: number; dy: number }
  | { kind: "midway"; name: number; first: number; second: number };

interface Document {
  /** Names by row, and rows by name: the sweep works in rows, the caller in names. */
  names: string[];
  rows: Map<string, number>;
  rules: Rule[];
}

/** `123,456` or `-2,+8`, as two numbers. */
function pair(word: string): Position {
  const [first, second] = word.split(",");
  return [Number(first), Number(second)];
}

function parse(raw: string): Document {
  const doc: Document = { names: [], rows: new Map(), rules: [] };

  const row = (name: string): number => {
    const seen = doc.rows.get(name);
    if (seen !== undefined) {
      return seen;
    }
    doc.rows.set(name, doc.names.length);
    doc.names.push(name);
    return doc.names.length - 1;
  };

  for (const line of raw.split("\n")) {
    if (line === "") {
      continue;
    }

    const words = line.split(" ");
    const name = row(words[0]);
    const shape = words[2];

    if (shape === "at") {
      const [x, y] = pair(words[3]);
      doc.rules.push({ kind: "at", name, x, y });
    } else if (shape === "between") {
      doc.rules.push({ kind: "midway", name, first: row(words[3]), second: row(words[5]) });
    } else {
      // The third word is the offset itself; `from` and the base follow it.
      const [dx, dy] = pair(shape);
      doc.rules.push({ kind: "offset", name, base: row(words[4]), dx, dy });
    }
  }

  return doc;
}

/**
 * Every location the document pins down, swept to a fixed point. A location that
 * is absent from the map is one the document never determines — the example's
 * `H`: `G is +0,-0 from H` says nothing about where either one is, and the
 * puzzle's warning about "extra unrelated instructions" means exactly this.
 *
 * Each rule is read in both directions, because the chain from an anchor to the
 * shovel runs both ways: a midpoint with both ends known gives the middle, and a
 * midpoint with one end known gives the other end.
 */
function locate(doc: Document): Map<string, Position> {
  const known = new Map<string, Position>();
  const name = (row: number): string => doc.names[row];

  for (let learned = true; learned; ) {
    learned = false;

    for (const rule of doc.rules) {
      switch (rule.kind) {
        case "at": {
          if (!known.has(name(rule.name))) {
            known.set(name(rule.name), [rule.x, rule.y]);
            learned = true;
          }
          break;
        }

        case "offset": {
          const here = known.get(name(rule.name));
          const base = known.get(name(rule.base));

          if (here === undefined && base !== undefined) {
            known.set(name(rule.name), [base[0] + rule.dx, base[1] + rule.dy]);
            learned = true;
          } else if (here !== undefined && base === undefined) {
            known.set(name(rule.base), [here[0] - rule.dx, here[1] - rule.dy]);
            learned = true;
          }
          break;
        }

        case "midway": {
          const here = known.get(name(rule.name));
          const first = known.get(name(rule.first));
          const second = known.get(name(rule.second));

          if (here === undefined && first !== undefined && second !== undefined) {
            known.set(name(rule.name), [(first[0] + second[0]) / 2, (first[1] + second[1]) / 2]);
            learned = true;
          } else if (here !== undefined && first !== undefined && second === undefined) {
            known.set(name(rule.second), [2 * here[0] - first[0], 2 * here[1] - first[1]]);
            learned = true;
          } else if (here !== undefined && second !== undefined && first === undefined) {
            known.set(name(rule.first), [2 * here[0] - second[0], 2 * here[1] - second[1]]);
            learned = true;
          }
          break;
        }
      }
    }
  }

  return known;
}

/**
 * The coordinates of the X, out of the linear system the rules make.
 *
 * The sweep in `locate` cannot get there: every rule around X has two unknowns,
 * so no rule can be turned around on its own. Together they are still equations,
 * so the document becomes `A x = b` and Gauss-Jordan solves it, once for both
 * coordinates — the coefficients are the same, only the answers differ.
 *
 * Only the locations the rules connect to X belong in the matrix: the document is
 * 92 separate graphs and the rest is the "extra unrelated instructions". Rows are
 * `Float64Array`, dense but almost entirely zeros, and the `if` inside the
 * elimination skips those — that sparsity is what makes this fast.
 *
 * Two guards keep floating point honest: X's row must have no free column left in
 * it (that is what "the instructions determine this location" means), and the
 * answer must land on a whole number.
 */
function part2(raw: string): Position {
  const doc = parse(raw);

  // Which locations the rules connect: union-find over rows, because "connected"
  // is exactly the test for belonging to this system.
  const parent = doc.names.map((_, row) => row);
  const find = (row: number): number => {
    while (parent[row] !== row) {
      parent[row] = parent[parent[row]];
      row = parent[row];
    }
    return row;
  };
  const join = (a: number, b: number): void => {
    const rootA = find(a);
    const rootB = find(b);
    if (rootA !== rootB) {
      parent[rootA] = rootB;
    }
  };

  for (const rule of doc.rules) {
    if (rule.kind === "offset") {
      join(rule.name, rule.base);
    } else if (rule.kind === "midway") {
      join(rule.name, rule.first);
      join(rule.name, rule.second);
    }
  }

  const wanted = doc.rows.get("X");
  if (wanted === undefined) {
    throw new Error("the instructions never mention X");
  }

  const root = find(wanted);
  const column = new Int32Array(doc.names.length).fill(-1);
  let width = 0;
  for (let row = 0; row < doc.names.length; row++) {
    if (find(row) === root) {
      column[row] = width++;
    }
  }

  const matrix: Float64Array[] = [];
  for (const rule of doc.rules) {
    const here = column[rule.name];
    if (here < 0) {
      continue; // another component: not this system
    }

    const row = new Float64Array(width + 2);

    switch (rule.kind) {
      case "at":
        row[here] = 1;
        row[width] = rule.x;
        row[width + 1] = rule.y;
        break;
      case "offset":
        row[here] = 1;
        row[column[rule.base]] = -1;
        row[width] = rule.dx;
        row[width + 1] = rule.dy;
        break;
      case "midway":
        row[here] = 2;
        row[column[rule.first]] = -1;
        row[column[rule.second]] = -1;
        break;
    }

    matrix.push(row);
  }

  const pivotRow = new Int32Array(width).fill(-1);
  let pivots = 0;

  for (let col = 0; col < width; col++) {
    let found = -1;
    for (let k = pivots; k < matrix.length; k++) {
      const cell = matrix[k][col];
      if (cell > 1e-9 || cell < -1e-9) {
        found = k;
        break;
      }
    }
    if (found < 0) {
      continue; // a free column: no rule decides this location
    }

    [matrix[pivots], matrix[found]] = [matrix[found], matrix[pivots]];

    const pivot = matrix[pivots][col];
    const row = matrix[pivots];
    for (let j = col; j < width + 2; j++) {
      row[j] /= pivot;
    }

    for (let k = 0; k < matrix.length; k++) {
      if (k === pivots) {
        continue;
      }
      const factor = matrix[k][col];
      if (factor < 1e-12 && factor > -1e-12) {
        continue;
      }
      const other = matrix[k];
      for (let j = col; j < width + 2; j++) {
        other[j] -= factor * row[j];
      }
    }

    pivotRow[col] = pivots++;
  }

  // A row of zeros with a non-zero answer is a document that contradicts itself.
  for (let k = pivots; k < matrix.length; k++) {
    const row = matrix[k];
    let empty = true;
    for (let col = 0; col < width; col++) {
      if (row[col] > 1e-9 || row[col] < -1e-9) {
        empty = false;
        break;
      }
    }
    if (empty && (Math.abs(row[width]) > 1e-6 || Math.abs(row[width + 1]) > 1e-6)) {
      throw new Error("the instructions contradict each other");
    }
  }

  const here = column[wanted];
  if (pivotRow[here] < 0) {
    throw new Error("the instructions do not pin down the X");
  }

  const answer = matrix[pivotRow[here]];
  for (let col = 0; col < width; col++) {
    if (pivotRow[col] < 0 && (answer[col] > 1e-9 || answer[col] < -1e-9)) {
      throw new Error("the X is not determined: its row still leans on a free column");
    }
  }

  const x = Math.round(answer[width]);
  const y = Math.round(answer[width + 1]);
  if (Math.abs(answer[width] - x) > 1e-6 || Math.abs(answer[width + 1] - y) > 1e-6) {
    throw new Error("the answer is not a whole number");
  }

  return [x, y];
}

/** The coordinates of SHOVEL. */
function part1(raw: string): Position {
  const known = locate(parse(raw));
  const found = known.get("SHOVEL");

  if (found === undefined) {
    throw new Error("the instructions do not pin down SHOVEL");
  }
  return found;
}

function report(raw: string): void {
  const [x, y] = part1(raw);
  const [first, second] = part2(raw);
  console.log(`day 07  part 1: ${x},${y}  part 2: ${first},${second}`);
}

// The worked example, and its answer: 10185,13797. The chain has to be read
// backwards (SHOVEL ← C ← D ← B ← A), and G's offset from H never resolves,
// because H is mentioned nowhere else.
const EXAMPLE = `A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
`;

function check(): number {
  const problems: string[] = [];

  const [x, y] = part1(EXAMPLE);
  if (x !== 10185 || y !== 13797) {
    problems.push(`part 1 example -> ${x},${y} (want 10185,13797)`);
  }

  // The whole chain, not only the shovel: a rule read the wrong way round could
  // still land SHOVEL in the right place by luck of the last midpoint.
  const known = locate(parse(EXAMPLE));
  const want = new Map<string, Position>([
    ["A", [10606, 13707]],
    ["B", [10623, 13546]],
    ["D", [10501, 13717]],
    ["C", [10410, 13777]],
    ["F", [9960, 13817]],
    ["E", [10379, 13888]],
  ]);
  for (const [name, place] of want) {
    const got = known.get(name);
    if (got === undefined || got[0] !== place[0] || got[1] !== place[1]) {
      problems.push(`${name} -> ${got?.join(",")} (want ${place.join(",")})`);
    }
  }

  // The unrelated instructions must stay unknown rather than default to 0,0.
  if (known.has("H")) {
    problems.push(`H was invented as ${known.get("H")!.join(",")}`);
  }

  // Part 2's example: every rule around the X has two unknowns, so the sweep
  // gives up there and only the algebra answers. 3X = 2P + R = 12,6 puts the X at
  // 4,2.
  const knot = `P is at 0,0
R is at 12,6
Q is between R and X
X is between P and Q
`;
  const placed = part2(knot);
  if (placed[0] !== 4 || placed[1] !== 2) {
    problems.push(`part 2 example -> ${placed.join(",")} (want 4,2)`);
  }

  console.log(problems.length ? problems.join("\n") : "ok");
  return problems.length ? 1 : 0;
}

function bench(raw: string): void {
  // Best of 20, in process: the puzzle without the runtime in the way. Part 2 is
  // milliseconds, so twenty of it is a second of waiting for a number four
  // significant figures long; five is enough there.
  const measure = (name: string, runs: number, solve: () => unknown): void => {
    let best = Number.POSITIVE_INFINITY;

    for (let run = 0; run < runs; run++) {
      const started = process.hrtime.bigint();
      solve();
      best = Math.min(best, Number(process.hrtime.bigint() - started));
    }

    console.log(`best ${(best / 1e3).toFixed(1)} µs per solve (${name})`);
  };

  measure("part 1", 20, () => part1(raw));
  measure("part 2", 5, () => part2(raw));
}

function main(argv: string[]): number {
  if (argv.includes("--help")) {
    console.log("usage: day07.ts [--check | --bench]");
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
