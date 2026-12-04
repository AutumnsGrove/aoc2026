// Day 4 in TypeScript, run by Bun.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day04.txt from the repository root, printing the same line as they do.
// Same algorithm as the Rust version — part 1 walks the period of each short
// barcode with a bitmask per residue class; part 2 glues the document into one
// long barcode and rejects a period by the first distance that is a multiple of
// it and carries two different known colors — so the diff against
// rust/src/days/day04.rs is the two languages.
//
// What is worth knowing here, and differs from the other four:
//
//   - `readFileSync(path)` with no encoding is a `Buffer`, a `Uint8Array`
//     subclass, so no string is ever built for the barcode itself. The one
//     property index, `COLOR[byte]`, is a plain array of six bits with holes —
//     `undefined` for `?`, and `| 0` turns that into the 0 the algorithm wants.
//   - The mapped barcode is a `Uint8Array` of the same length as the file, filled
//     by index as the newlines are skipped: one allocation, no `push` growth.
//   - `memo` is a `Uint8Array` of 0/1/2 — "not asked yet", "clean", "conflicts".
//     A `Map<number, boolean>` would box every key and value.
//   - The loops are boring `for (let i = 0; i < end; i++)` loops on purpose: the
//     JIT compiles those to raw integer compares, while a closure per distance
//     (`.every`, `.some`) would allocate a call frame per element.
//
// Run: bun ts/day04.ts      (or: make ts N=4)

import { readFileSync } from "node:fs";

const INPUT = "inputs/day04.txt";

// One bit per color; nothing at all for `?`.
const COLOR: number[] = new Array(256).fill(0);
COLOR["r".charCodeAt(0)] = 1 << 0;
COLOR["o".charCodeAt(0)] = 1 << 1;
COLOR["y".charCodeAt(0)] = 1 << 2;
COLOR["g".charCodeAt(0)] = 1 << 3;
COLOR["b".charCodeAt(0)] = 1 << 4;
COLOR["v".charCodeAt(0)] = 1 << 5;

const NEWLINE = 0x0a;
const CARRIAGE = 0x0d;

// The fewest instructions that print one barcode. `masks` is scratch space of at
// least `line.length` bytes, owned by the caller.
function shortest(line: Uint8Array, masks: Uint8Array): number {
  for (let period = 1; period <= line.length; period++) {
    masks.fill(0, 0, period);

    let residue = 0;
    let fits = true;

    for (let i = 0; i < line.length; i++) {
      const bit = COLOR[line[i]];
      const mask = masks[residue] | bit;
      masks[residue] = mask;

      // More than one bit set means two colors claimed the same instruction.
      // `?` set no bit, so it never trips this.
      if (mask & (mask - 1)) {
        fits = false;
        break;
      }

      residue += 1;
      if (residue === period) {
        residue = 0;
      }
    }

    if (fits) {
      return period;
    }
  }

  // Unreachable: period = line.length always fits.
  return line.length;
}

function part1(raw: Uint8Array): number {
  let longest = 0;
  for (let i = 0, run = 0; i < raw.length; i++) {
    if (raw[i] === NEWLINE) {
      if (run > longest) {
        longest = run;
      }
      run = 0;
    } else {
      run += 1;
    }
  }

  const masks = new Uint8Array(longest);
  let total = 0;
  let start = 0;

  for (let i = 0; i <= raw.length; i++) {
    if (i === raw.length || raw[i] === NEWLINE) {
      if (i > start) {
        total += shortest(raw.subarray(start, i), masks);
      }
      start = i + 1;
    }
  }

  return total;
}

// Is there a pair of known, different colors exactly `distance` apart? With the
// barcode mapped to one bit per color, "known" is "not zero".
function conflicts(bar: Uint8Array, distance: number): boolean {
  const end = bar.length - distance;

  for (let i = 0; i < end; i++) {
    const a = bar[i];
    const b = bar[i + distance];
    if (a !== 0 && b !== 0 && a !== b) {
      return true;
    }
  }

  return false;
}

function part2(raw: Uint8Array): number {
  const bar = new Uint8Array(raw.length);
  let length = 0;

  for (let i = 0; i < raw.length; i++) {
    const c = raw[i];
    if (c !== NEWLINE && c !== CARRIAGE) {
      bar[length++] = COLOR[c];
    }
  }

  if (length === 0) {
    return 0;
  }

  // memo[d]: 0 = distance not asked about yet, 1 = clean, 2 = conflicts.
  const memo = new Uint8Array(length + 1);

  for (let period = 1; period <= length; period++) {
    let fits = true;

    // Two positions share a residue class exactly when their distance is a
    // multiple of the period, so one conflicting multiple rules it out.
    for (let multiple = period; multiple < length; multiple += period) {
      let bad = memo[multiple] === 2;

      if (memo[multiple] === 0) {
        bad = conflicts(bar, multiple);
        memo[multiple] = bad ? 2 : 1;
      }

      if (bad) {
        fits = false;
        break;
      }
    }

    if (fits) {
      return period;
    }
  }

  return length;
}

function report(raw: Uint8Array): void {
  console.log(`day 04  part 1: ${part1(raw)}  part 2: ${part2(raw)}`);
}

// Part 1's worked example: the six short barcodes, and the 16 they total.
const PART1_EXAMPLE = Buffer.from(
  "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n",
  "ascii",
);

// Part 2's: the same document rewritten with stray newlines — as one barcode it
// needs 16 instructions, the puzzle says.
const PART2_EXAMPLE = Buffer.from(
  "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n" +
    "?y??v?or\n????r?o\n??\n?????\n?r??v?r\n",
  "ascii",
);

function check(): number {
  const problems: string[] = [];

  const short = part1(PART1_EXAMPLE);
  if (short !== 16) {
    problems.push(`part 1 example -> ${short} (want 16)`);
  }

  const giant = part2(PART2_EXAMPLE);
  if (giant !== 16) {
    problems.push(`part 2 example -> ${giant} (want 16)`);
  }

  console.log(problems.length ? problems.join("\n") : "ok");
  return problems.length ? 1 : 0;
}

function bench(raw: Uint8Array): void {
  for (const [name, solve] of [
    ["part 1", part1],
    ["part 2", part2],
  ] as const) {
    let best = Number.POSITIVE_INFINITY;

    for (let run = 0; run < 20; run++) {
      const started = process.hrtime.bigint();
      solve(raw);
      const elapsed = Number(process.hrtime.bigint() - started);
      best = Math.min(best, elapsed);
    }

    console.log(`best ${(best / 1e6).toFixed(2)} ms per solve (${name})`);
  }
}

function main(argv: string[]): number {
  if (argv.includes("--help")) {
    console.log("usage: day04.ts [--check | --bench]");
    return 0;
  }

  if (argv.includes("--check")) {
    return check();
  }

  const raw = readFileSync(INPUT);

  if (argv.includes("--bench")) {
    bench(raw);
    return 0;
  }

  report(raw);
  return 0;
}

process.exit(main(process.argv.slice(2)));
