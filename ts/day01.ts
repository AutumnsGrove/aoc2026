// Day 1 in TypeScript, run by Bun.
//
// Same rule as the other four implementations: the whole process, reading
// inputs/day01.txt from the repository root, printing the same line as they do.
// Same shape as the rest: build a frequency table, read the three biggest or
// three smallest entries off it.
//
// What is worth knowing here, and is different from the other languages:
//
//   - The types are erased before the program runs. Bun transpiles the file on
//     the way in (no tsc, no build step, and no Node-style ~21 ms transformer
//     tax), so `Map<number, number>` costs nothing at run time and catches
//     nothing either. Types are a check you run, not a cost you pay — and this
//     file is not being checked at all unless `tsc --noEmit` is in the loop,
//     which it currently is not.
//   - `Map`, not an object. `{}` with numeric keys turns them into strings and
//     inherits Object.prototype, so `counts[toString]` is a live landmine. Map
//     keys are real numbers, lookups are hash lookups, and iteration order is
//     insertion order — which is what makes the tie-break below deterministic.
//   - `[...map.entries()].sort(...)` materialises an array of pairs, because
//     sort mutates and a Map has no sort. The comparator is mandatory: default
//     sort converts to strings, and "10" < "9".
//   - `?? 0` is nullish coalescing, not `||`. It only falls back on null or
//     undefined, so a count of 0 stays 0. With `|` a zero count would be
//     replaced by the fallback — the kind of bug that hides for weeks.
//
// Run: bun ts/day01.ts       (or: make ts)

import { readFileSync } from "node:fs";

const INPUT = "inputs/day01.txt";

const EXAMPLE = [
  57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
].join("\n");

function frequencyTable(raw: string): Map<number, number> {
  const counts = new Map<number, number>();

  for (const token of raw.split("\n")) {
    if (token === "") {
      continue;
    }
    const id = Number(token);
    counts.set(id, (counts.get(id) ?? 0) + 1);
  }

  return counts;
}

// One part from each end of the same table. `lowest` plays the part Go's
// `lowest bool` and Rust's two functions do in their own idioms.
function extremeProduct(counts: Map<number, number>, lowest: boolean): number {
  const pairs = [...counts.entries()].sort((a, b) => a[1] - b[1]);
  const chosen = lowest ? pairs.slice(0, 3) : pairs.slice(-3);

  return chosen.reduce((product, [id]) => product * id, 1);
}

function report(raw: string): void {
  const counts = frequencyTable(raw);
  console.log(
    `day 01  part 1: ${extremeProduct(counts, false)}  part 2: ${extremeProduct(counts, true)}`,
  );
}

function check(): number {
  const counts = frequencyTable(EXAMPLE);
  const got = [extremeProduct(counts, false), extremeProduct(counts, true)];
  const want = [76 * 57 * 43, 45 * 78 * 55];
  const ok = got[0] === want[0] && got[1] === want[1];

  console.log(got.join(" "), ok ? "ok" : "WRONG");
  return ok ? 0 : 1;
}

// Each part redoes the parse, so one part's cost means the same thing here as it
// does in the other four implementations.
function bench(raw: string): void {
  for (const [name, lowest] of [
    ["part 1", false],
    ["part 2", true],
  ] as const) {
    let best = Number.POSITIVE_INFINITY;

    for (let run = 0; run < 200; run++) {
      const started = process.hrtime.bigint();
      extremeProduct(frequencyTable(raw), lowest);
      const elapsed = Number(process.hrtime.bigint() - started);
      best = Math.min(best, elapsed);
    }

    console.log(`best ${best} ns per solve (${name})`);
  }
}

function main(argv: string[]): number {
  if (argv.includes("--help")) {
    console.log("usage: day01.ts [--check | --bench]");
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
