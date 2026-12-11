// Day 11 in TypeScript, run by Bun.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day11.txt from the repository root, printing the same line as they do.
//
// The machine has one register and no jumps, so the program is straight-line
// code and the interesting half of this file is the parse. What is JavaScript
// here rather than Rust with different punctuation:
//
//   - `readFileSync(INPUT, "ascii")` gives a string directly. Every other
//     implementation works on bytes; here the language's natural text unit is
//     the right one, because the arithmetic is the whole hot path anyway.
//   - `line.trim().split(/\s+/)` is the split. A regex in a solve is a cost the
//     Rust version refuses — but this runs once per line on 187 lines, and the
//     engine's regex engine is fast enough that hand-rolling the scanner would
//     only make the file harder to read. The rule about no regex exists for the
//     per-byte hot loop, not for start-up parsing.
//   - `Number.parseInt(text, 10)` rather than `+text`: it is explicit about the
//     radix, which is where `+` gets surprising with leading zeros.
//   - The accumulator is a plain `number`. These values are around 10^13, well
//     inside the 2^53 a double holds exactly, so there is no BigInt here; adding
//     one would cost an allocation per instruction for accuracy this puzzle does
//     not need.
//
// Run: bun ts/day11.ts      (or: make ts N=11)

import { readFileSync } from "node:fs";

const INPUT = "inputs/day11.txt";

// The item number the puzzle asks to locate: the North Pole hard copy of pi.
const ITEM = 2026;

const EXAMPLE_LOCATION = 3545;

// `add` is `acc = acc + value`; `subtract` is `acc = value - acc`.
type Op = "add" | "subtract";

interface Instruction {
  readonly op: Op;
  readonly value: number;
  // `undefined` when the instruction has no guard at all.
  readonly comparison: "<" | ">" | undefined;
  readonly limit: number;
}

// One pass, no jumps: this loop is the program running.
function run(program: readonly Instruction[], start: number): number {
  let acc = start;

  for (const instruction of program) {
    const { comparison, limit } = instruction;
    if (
      (comparison === "<" && !(acc < limit)) ||
      (comparison === ">" && !(acc > limit))
    ) {
      continue;
    }

    acc =
      instruction.op === "add" ? acc + instruction.value : instruction.value - acc;
  }

  return acc;
}

function parse(text: string): Instruction[] {
  const program: Instruction[] = [];

  for (const line of text.split("\n")) {
    const words = line.split(/\s+/).filter((word) => word.length > 0);
    if (words.length < 5 || words[0] !== "acc" || words[1] !== "=") {
      continue;
    }

    let op: Op;
    let value: number;

    if (words[2] === "acc" && words[3] === "+") {
      op = "add";
      value = Number.parseInt(words[4], 10);
    } else if (words[3] === "-" && words[4] === "acc") {
      op = "subtract";
      value = Number.parseInt(words[2], 10);
    } else {
      continue;
    }

    // `if acc < Y` / `if acc > Y`, when there is one. Both instruction shapes
    // put the guard in the same words, so the operator is `words[7]` either way.
    let comparison: "<" | ">" | undefined;
    let limit = 0;
    if (words.length >= 9 && words[5] === "if" && words[6] === "acc") {
      if (words[7] !== "<" && words[7] !== ">") {
        continue;
      }
      comparison = words[7];
      limit = Number.parseInt(words[8], 10);
    }

    program.push({ op, value, comparison, limit });
  }

  return program;
}

// Part 1: the accumulator after the software runs on item 2026.
function locate(text: string): number {
  return run(parse(text), ITEM);
}

const EXAMPLE = `acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
`;

function report(text: string): void {
  console.log(`day 11  part 1: ${locate(text)}  part 2: —`);
}

function check(): number {
  const where = locate(EXAMPLE);
  if (where === EXAMPLE_LOCATION) {
    console.log("ok");
    return 0;
  }

  console.log(`example -> ${where} (want ${EXAMPLE_LOCATION})`);
  console.log("WRONG");
  return 1;
}

// The parse is inside the measurement on purpose: it is most of the work on this
// day, and timing only the 187-instruction loop would compare a run with a hole
// in it. The other four languages include their parse too.
function bench(text: string): void {
  let best = Number.POSITIVE_INFINITY;

  for (let attempt = 0; attempt < 200; attempt++) {
    const started = process.hrtime.bigint();
    locate(text);
    best = Math.min(best, Number(process.hrtime.bigint() - started));
  }

  console.log(`best ${best} ns per solve (part 1)`);
}

function main(argv: string[]): number {
  if (argv.includes("--help")) {
    console.log("usage: day11.ts [--check | --bench]");
    return 0;
  }

  if (argv.includes("--check")) {
    return check();
  }

  const text = readFileSync(INPUT, "ascii");

  if (argv.includes("--bench")) {
    bench(text);
    return 0;
  }

  report(text);
  return 0;
}

process.exit(main(process.argv.slice(2)));
