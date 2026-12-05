// Day 5 in TypeScript, run by Bun.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day05.txt from the repository root, printing the same line as they do.
// Same algorithm as the Rust version — three rounds of breadth-first search from
// 0 over the values, every button applied to every value in the round before,
// duplicates dropped at the end — so the diff against rust/src/days/day05.rs is
// the two languages.
//
// What is worth knowing here, and differs from the other four:
//
//   - A button is `type Button = (v: number) => number`, and the operand is
//     captured by the closure `makeButton` returns, so the search never asks what
//     kind of button it is holding.
//   - A round is a `Set` built from every press of every value in the frontier:
//     `new Set(frontier.flatMap(...))` is tempting, but a nested `for` loop
//     pushing into one `Set` allocates a lot less than 729 little arrays.
//   - `v.toString(8)` and `String(v).split(from).join(to)` for octal and digit
//     rewriting; `Number(...)` reads the text back, which also drops the leading
//     zero a replacement can leave. `Math.floor` is `/` for numbers.
//   - Numbers here are doubles. Every value on this day's input stays under a
//     thousand, so the 2^53 integer range is never in question — part of why
//     this is a fair yardstick rather than a language quibble.
//
// Run: bun ts/day05.ts      (or: make ts N=5)

import { readFileSync } from "node:fs";

const INPUT = "inputs/day05.txt";

/** The depth of part 1's search: the puzzle asks for at most three presses. */
const PRESSES = 3;

/** One past the largest value the screen can show: four digits, so 0..9999. */
const LIMIT = 10_000;

type Button = (value: number) => number;

/**
 * Turn the text between a pair of brackets into `value => value`.
 *
 * The digits are single characters, as the puzzle describes them (`[3]`,
 * `[*11]`'s multiplier is the only multi-digit number), so `*` and `/` read their
 * operand as a whole number and the arrow form reads one digit a side.
 */
function makeButton(body: string): Button {
  if (body === "oct") {
    // The digits of the octal form, read back as decimal digits.
    return (v) => Number(v.toString(8));
  }

  if (body === "bksp") {
    // 0 / 10 is 0, so "one digit or none" needs no special case.
    return (v) => Math.floor(v / 10);
  }

  if (body.startsWith("*")) {
    const factor = Number(body.slice(1));
    return (v) => v * factor;
  }

  if (body.startsWith("/")) {
    const divisor = Number(body.slice(1));
    return (v) => Math.floor(v / divisor);
  }

  const arrow = body.indexOf("->");
  if (arrow >= 0) {
    const from = body.slice(0, arrow);
    const to = body.slice(arrow + 2);
    // An empty result is 0, and NaN too: the screen has no "nothing" to show.
    return (v) => Number(String(v).split(from).join(to)) || 0;
  }

  const digit = Number(body);
  // A lone 0 is replaced rather than added to: no leading zeros.
  return (v) => (v === 0 ? digit : v * 10 + digit);
}

/**
 * Every button in the input, in order: `[5] [*7] [1->9] [oct] ...` becomes four
 * closures. A bracket match that is never closed simply does not match, so a
 * truncated paste is a missing button rather than a crash.
 */
function parse(raw: string): Button[] {
  return (raw.match(/\[[^\]]*\]/g) ?? []).map((token) =>
    makeButton(token.slice(1, -1)),
  );
}

/** Every value the screen can show in at most `presses` presses, ascending. */
function reachable(raw: string, presses = PRESSES): number[] {
  const buttons = parse(raw);

  const all = new Set<number>([0]);
  let frontier = [0];

  for (let round = 0; round < presses; round++) {
    const next = new Set<number>();

    for (const value of frontier) {
      for (const press of buttons) {
        next.add(press(value));
      }
    }

    // Rounds are not filtered against earlier rounds: a value reached in round 1
    // may be explored again in round 2, which only ever produces values that
    // three presses reach anyway. One dedup at the end is simpler than keeping a
    // sorted set in step by hand.
    for (const value of next) {
      all.add(value);
    }
    frontier = [...next];
  }

  return [...all].sort((a, b) => a - b);
}

function part1(raw: string): number {
  let total = 0;
  for (const value of reachable(raw)) {
    total += value;
  }
  return total;
}

/**
 * The same walk, pressed until nothing new turns up.
 *
 * The screen can show 10 000 values, so "any number of presses" is a finite walk
 * over 10 000 nodes: a `Uint8Array` of flags answers "seen this?" without hashing
 * 9 220 integers through a `Set` key, and the queue is the answer as well as the
 * work, because a value is pushed only when it is newly seen.
 */
function part2(raw: string): number {
  const buttons = parse(raw);

  const seen = new Uint8Array(LIMIT);
  const queue: number[] = [0];
  seen[0] = 1;

  let total = 0;

  for (let head = 0; head < queue.length; head++) {
    const value = queue[head];
    total += value;

    for (const press of buttons) {
      // A button that would push past four digits does nothing, which is a step
      // back to the value we are standing on and so already seen.
      const next = press(value);
      if (next < LIMIT && seen[next] === 0) {
        seen[next] = 1;
        queue.push(next);
      }
    }
  }

  return total;
}

function report(raw: string): void {
  console.log(`day 05  part 1: ${part1(raw)}  part 2: ${part2(raw)}`);
}

// Part 1's worked example: those buttons, and the values the puzzle says they
// reach in three presses.
const EXAMPLE = "[9] [*9] [/2] [1->9] [oct] [bksp]";
const EXAMPLE_VALUES = [
  0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819,
  891, 999,
];

function check(): number {
  const problems: string[] = [];

  // The whole set, not just the sum: a missing value and an extra one can cancel
  // out in a sum, and they cannot do that here.
  const values = reachable(EXAMPLE);
  if (
    values.length !== EXAMPLE_VALUES.length ||
    values.some((value, i) => value !== EXAMPLE_VALUES[i])
  ) {
    problems.push(`part 1 example reaches ${values.join(",")} (want the 22 others)`);
  }

  const total = part1(EXAMPLE);
  if (total !== 4268) {
    problems.push(`part 1 example -> ${total} (want 4268)`);
  }

  // Part 2's example is the same six buttons searched to exhaustion: the puzzle
  // says those values sum to 35 332 647.
  const all = part2(EXAMPLE);
  if (all !== 35332647) {
    problems.push(`part 2 example -> ${all} (want 35332647)`);
  }

  console.log(problems.length ? problems.join("\n") : "ok");
  return problems.length ? 1 : 0;
}

function bench(raw: string): void {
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
    console.log("usage: day05.ts [--check | --bench]");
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
