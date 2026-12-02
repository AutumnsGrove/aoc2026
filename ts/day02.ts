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

// The worked examples from the puzzle text: program, distance as given, distance
// after rearranging.
const EXAMPLES: ReadonlyArray<[string, number, number]> = [
  ["roygbv", 11, 31],
  ["vbgyor", 30, 31],
  ["vvvvvv", 35, 35],
  ["obbvb", 16, 25],
  ["rybryb", 16, 32],
  ["vrvbvg", 21, 33],
  ["groovyyoyo", 37, 55],
  ["roygbvroygbvroygbv", 23, 103],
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

// How many of each colour the program contains.
function countColours(program: Uint8Array): Uint32Array {
  const counts = new Uint32Array(6);

  for (const byte of program) {
    const colour = COLOUR[byte];
    if (colour !== NOT_A_COLOUR) {
      counts[colour] += 1;
    }
  }

  return counts;
}

// Spend every letter, always taking the colour that moves furthest: from colour
// `at` that is `at` itself (6), then `at-1` (5), then `at-2` (4), so the search
// walks backwards over six counters and stops at the first that is not zero.
function rearrangedDistance(program: Uint8Array): number {
  const counts = countColours(program);
  // The number of letters, not the number of bytes: the file ends with a newline
  // that is not a colour, and a hop too many would spin forever looking for one.
  const letters = counts.reduce((sum, count) => sum + count, 0);
  let at = 0;
  let total = 0;

  for (let hop = 0; hop < letters; hop++) {
    for (let step = 0; ; step++) {
      const to = (at - step + 6) % 6;
      if (counts[to] > 0) {
        counts[to] -= 1;
        total += DIST[at][to];
        at = to;
        break;
      }
    }
  }

  return total;
}

function report(program: Uint8Array): void {
  console.log(
    `day 02  part 1: ${totalDistance(program)}  part 2: ${rearrangedDistance(program)}`,
  );
}

function check(): number {
  const problems = EXAMPLES.flatMap(([text, wantGiven, wantRearranged]) => {
    const program = Buffer.from(text, "ascii");
    const given = totalDistance(program);
    const rearranged = rearrangedDistance(program);

    return given === wantGiven && rearranged === wantRearranged
      ? []
      : [`${text} -> ${given}/${rearranged} (want ${wantGiven}/${wantRearranged})`];
  });

  console.log(problems.length ? problems.join("\n") : "ok");
  return problems.length ? 1 : 0;
}

function bench(program: Uint8Array): void {
  for (const [name, solve] of [
    ["part 1", totalDistance],
    ["part 2", rearrangedDistance],
  ] as const) {
    let best = Number.POSITIVE_INFINITY;

    for (let run = 0; run < 200; run++) {
      const started = process.hrtime.bigint();
      solve(program);
      const elapsed = Number(process.hrtime.bigint() - started);
      best = Math.min(best, elapsed);
    }

    console.log(`best ${best} ns per solve (${name})`);
  }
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
