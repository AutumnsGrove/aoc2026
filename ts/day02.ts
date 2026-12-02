// Day 2 in TypeScript, run by Bun.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day02.txt from the repository root, printing the same line as they do.
// Same algorithm as the Rust version — a colour table, a distance table, one
// pass — so the diff against rust/src/days/day02.rs is the two languages.
//
// What is worth knowing here, and differs from the other four:
//
//   - `Buffer` is a `Uint8Array` subclass, so `readFileSync(path)` with no
//     encoding gives raw bytes and `for (const byte of buf)` walks integers, not
//     characters. That is the JavaScript version of Rust's `&[u8]`, and the
//     reason this file never builds a string.
//   - `new Uint8Array(256).fill(6)` is 256 zeroed bytes with the fill written
//     once by the engine. A plain array of 256 numbers would be 256 boxed values
//     with holes to police; a typed array is one buffer.
//   - `as const` makes DIST a readonly tuple of readonly tuples. It is the type
//     telling the truth — this table is never written — and it costs nothing at
//     run time, because the types are stripped before the engine sees the code.
//   - `DIST[at][to]` is two array loads and no bounds arithmetic of our own; V8's
//     and JavaScriptCore's typed-array fast paths do the rest.
//
// Run: bun ts/day02.ts      (or: make ts N=2)

import { readFileSync } from "node:fs";

const INPUT = "inputs/day02.txt";

// Everything that is not roygbv — newlines, a stray CR — maps here.
const NOT_A_COLOUR = 6;

const COLOUR = new Uint8Array(256).fill(NOT_A_COLOUR);
for (const [index, letter] of [..."roygbv"].entries()) {
  COLOUR[letter.charCodeAt(0)] = index;
}

// DIST[from][to]: steps forward to the next waypoint of colour `to`, with zero
// steps read as a full lap. Every row is the previous one rotated.
const DIST = [
  [6, 1, 2, 3, 4, 5],
  [5, 6, 1, 2, 3, 4],
  [4, 5, 6, 1, 2, 3],
  [3, 4, 5, 6, 1, 2],
  [2, 3, 4, 5, 6, 1],
  [1, 2, 3, 4, 5, 6],
] as const;

// The four worked examples from the puzzle text.
const EXAMPLES: ReadonlyArray<[string, number]> = [
  ["roygbv", 11],
  ["vbgyor", 30],
  ["vvvvvv", 35],
  ["obbvb", 16],
];

// The robot starts on red, so the colour index starts at 0 and there is no
// absolute position to track: it always stops on the colour it was asked for.
function totalDistance(program: Uint8Array): number {
  let total = 0;
  let at = 0;

  for (const byte of program) {
    const to = COLOUR[byte];
    if (to === NOT_A_COLOUR) {
      continue;
    }
    total += DIST[at][to];
    at = to;
  }

  return total;
}

function report(program: Uint8Array): void {
  console.log(`day 02  part 1: ${totalDistance(program)}  part 2: —`);
}

function check(): number {
  const problems = EXAMPLES.flatMap(([text, want]) => {
    const got = totalDistance(Buffer.from(text, "ascii"));
    return got === want ? [] : [`${text} -> ${got} (want ${want})`];
  });

  console.log(problems.length ? problems.join("\n") : "ok");
  return problems.length ? 1 : 0;
}

function bench(program: Uint8Array): void {
  let best = Number.POSITIVE_INFINITY;

  for (let run = 0; run < 200; run++) {
    const started = process.hrtime.bigint();
    totalDistance(program);
    const elapsed = Number(process.hrtime.bigint() - started);
    best = Math.min(best, elapsed);
  }

  console.log(`best ${best} ns per solve (part 1)`);
}

function main(argv: string[]): number {
  if (argv.includes("--help")) {
    console.log("usage: day02.ts [--check | --bench]");
    return 0;
  }

  if (argv.includes("--check")) {
    return check();
  }

  const program = readFileSync(INPUT);

  if (argv.includes("--bench")) {
    bench(program);
    return 0;
  }

  report(program);
  return 0;
}

process.exit(main(process.argv.slice(2)));
