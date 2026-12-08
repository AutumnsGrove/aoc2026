// Day 8 in TypeScript, run by Bun.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day08.txt from the repository root, printing the same line as they do.
// Same algorithms as the Rust version, part 1 building the string and part 2
// jumping over it, so diffing this file against rust/src/days/day08.rs is the two
// languages.
//
// What is worth knowing here, and differs from the other four:
//
//   - A position is a plain `number`, and JavaScript's integers are safe to
//     2^53 ≈ 9·10^15 — two orders of magnitude past the 10^14 this puzzle asks
//     about. `Number.isSafeInteger` is the guard that says so out loud instead of
//     trusting the input to stay small. (BigInt would be honest and slower for a
//     number this size; the check is what keeps it honest.)
//   - The string is built by `text += block`, where the block is a `for` loop of
//     single letters. JS engines keep strings as ropes, so this is not the
//     quadratic trap it would be in C.
//   - `Math.floor(Math.sqrt(n))` is the starting guess for the step count, and two
//     small loops walk it to the exact answer: JS has no integer square root, so
//     the adjustment is how exactness is spelled.
//   - `text[i]` is one UTF-16 code unit. The input is ASCII letters and the
//     algorithm only moves them around, so no code unit ever needs a pair.
//
// Run: bun ts/day08.ts      (or: make ts N=8)

import { readFileSync } from "node:fs";

const INPUT = "inputs/day08.txt";

// Part 2's shift: the warden's new protocol adds a hundred trillion.
const LATER = 100_000_000_000_000;

interface Parameters {
  seed: string;
  start: number;
  length: number;
}

/** The three `key: value` lines, by name. */
function parameters(raw: string): Parameters {
  const found = new Map<string, string>();

  for (const line of raw.split("\n")) {
    const colon = line.indexOf(":");
    if (colon < 0) {
      continue;
    }
    found.set(line.slice(0, colon).trim(), line.slice(colon + 1).trim());
  }

  const seed = found.get("Seed");
  const start = Number(found.get("Password start"));
  const length = Number(found.get("Password length"));

  if (seed === undefined || !Number.isSafeInteger(start) || !Number.isSafeInteger(length)) {
    throw new Error(`${INPUT} does not have the three parameters`);
  }

  return { seed, start, length };
}

/**
 * The length after `steps` steps: the seed plus 1+2+…+steps. That triangle number
 * is why part 2 never builds the string — it says where every block starts
 * without any block being there.
 */
function lengthAfter(seed: number, steps: number): number {
  return seed + (steps * (steps + 1)) / 2;
}

/** The fewest steps after which the string holds `needed` letters. */
function stepsFor(seed: number, needed: number): number {
  if (needed <= seed) {
    return 0;
  }

  let steps = Math.floor(Math.sqrt(2 * (needed - seed)));
  while (lengthAfter(seed, steps) < needed) {
    steps++;
  }
  while (steps > 0 && lengthAfter(seed, steps - 1) >= needed) {
    steps--;
  }

  return steps;
}

/**
 * The seed grown until it holds `needed` letters.
 *
 * Step N copies the N letters at positions N..2N-1 in reverse onto the end. The
 * window is entirely behind `text`'s current end, so appending while reading is
 * never a conflict.
 */
function grow(seed: string, needed: number): string {
  let text = seed;

  for (let step = 1; text.length < needed; step++) {
    const last = 2 * step - 2;
    let block = "";

    for (let offset = 0; offset < step; offset++) {
      block += text[last - offset];
    }

    text += block;
  }

  return text;
}

/**
 * The letter at index `at` (from 0) without building the string: find the step
 * whose block holds it, map the index through that step's reversal
 * (`2k-2-offset`), and ask again of the shorter string.
 *
 * A letter in the newest block arrives below index 2k, and 2k letters need only
 * about 2·sqrt(k) steps, so the step count divides down
 * 14 000 000 → 7 500 → 175 → 26 → 10 → 6 → 4 → 2 → 1: nine rounds, not fourteen
 * million.
 */
function letterAt(seed: string, at: number): string {
  let steps = stepsFor(seed.length, at + 1);

  for (;;) {
    if (steps === 0) {
      return seed[at];
    }

    const before = lengthAfter(seed.length, steps - 1);
    if (at < before) {
      // Older than this block: jump to the first string that holds it.
      steps = stepsFor(seed.length, at + 1);
      continue;
    }

    at = 2 * steps - 2 - (at - before);
    steps--;
  }
}

/** The password: `length` letters from `start`. */
function part1(raw: string): string {
  const { seed, start, length } = parameters(raw);
  const last = start + length - 1;

  return grow(seed, last).slice(start - 1, last);
}

/** The same password with the start moved a hundred trillion letters out. */
function part2(raw: string): string {
  const { seed, start, length } = parameters(raw);
  const first = start - 1 + LATER;

  let answer = "";
  for (let offset = 0; offset < length; offset++) {
    answer += letterAt(seed, first + offset);
  }

  return answer;
}

function report(raw: string): void {
  console.log(`day 08  part 1: ${part1(raw)}  part 2: ${part2(raw)}`);
}

// The worked example: `dceacbed`, and `edebcaac` once the start moves a hundred
// trillion letters out. Both come from the puzzle, which is what makes them ground
// truth rather than this file checking itself.
const EXAMPLE = `Seed: abcde
Password start: 60
Password length: 8
`;

function check(): number {
  const problems: string[] = [];

  const first = part1(EXAMPLE);
  if (first !== "dceacbed") {
    problems.push(`part 1 example -> ${first} (want dceacbed)`);
  }

  const second = part2(EXAMPLE);
  if (second !== "edebcaac") {
    problems.push(`part 2 example -> ${second} (want edebcaac)`);
  }

  // The jump against the string it jumps over: 60 steps of the example seed is
  // 1 835 letters, and `letterAt` has to place every one of them.
  const seed = "abcde";
  const text = grow(seed, lengthAfter(seed.length, 60));
  for (let at = 0; at < text.length; at++) {
    const got = letterAt(seed, at);
    if (got !== text[at]) {
      problems.push(`letter ${at} -> ${got} (want ${text[at]})`);
      break;
    }
  }

  console.log(problems.length ? problems.join("\n") : "ok");
  return problems.length ? 1 : 0;
}

function bench(raw: string): void {
  // Best of 20, in process: the puzzle without the runtime in the way. Both parts
  // are microseconds, so both get the same twenty runs.
  for (const [name, solve] of [
    ["part 1", part1],
    ["part 2", part2],
  ] as const) {
    let best = Number.POSITIVE_INFINITY;

    for (let run = 0; run < 20; run++) {
      const started = process.hrtime.bigint();
      solve(raw);
      best = Math.min(best, Number(process.hrtime.bigint() - started));
    }

    console.log(`best ${(best / 1e3).toFixed(1)} µs per solve (${name})`);
  }
}

function main(argv: string[]): number {
  if (argv.includes("--help")) {
    console.log("usage: day08.ts [--check | --bench]");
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
