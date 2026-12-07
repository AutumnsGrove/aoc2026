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
  // Part 2's text is not readable until the site accepts part 1, so there is
  // nothing to print for it yet — the other four print the same em dash.
  console.log(`day 07  part 1: ${x},${y}  part 2: —`);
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

  console.log(problems.length ? problems.join("\n") : "ok");
  return problems.length ? 1 : 0;
}

function bench(raw: string): void {
  // Best of 20, in process: the puzzle without the runtime in the way.
  let best = Number.POSITIVE_INFINITY;

  for (let run = 0; run < 20; run++) {
    const started = process.hrtime.bigint();
    part1(raw);
    best = Math.min(best, Number(process.hrtime.bigint() - started));
  }

  console.log(`best ${(best / 1e3).toFixed(1)} µs per solve (part 1)`);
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
