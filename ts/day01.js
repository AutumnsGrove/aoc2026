// Day 1 in plain JavaScript — day01.ts with every type annotation deleted.
//
// Exists to answer one question with a number instead of an opinion: how much of
// the TypeScript version's cost is Node stripping the types? Run alongside the
// .ts file by `make js`. Same algorithm, same output, same rule.
//
// If this file is kept, it has to stay identical to day01.ts apart from types —
// two copies that drift would turn every future measurement into a comparison of
// two different programs.

import { readFileSync } from "node:fs";

const INPUT = "inputs/day01.txt";

const EXAMPLE = [
  57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
].join("\n");

function frequencyTable(raw) {
  const counts = new Map();

  for (const token of raw.split("\n")) {
    if (token === "") {
      continue;
    }
    const id = Number(token);
    counts.set(id, (counts.get(id) ?? 0) + 1);
  }

  return counts;
}

function extremeProduct(counts, lowest) {
  const pairs = [...counts.entries()].sort((a, b) => a[1] - b[1]);
  const chosen = lowest ? pairs.slice(0, 3) : pairs.slice(-3);

  return chosen.reduce((product, [id]) => product * id, 1);
}

function report(raw) {
  const counts = frequencyTable(raw);
  console.log(
    `day 01  part 1: ${extremeProduct(counts, false)}  part 2: ${extremeProduct(counts, true)}`,
  );
}

function check() {
  const counts = frequencyTable(EXAMPLE);
  const got = [extremeProduct(counts, false), extremeProduct(counts, true)];
  const want = [76 * 57 * 43, 45 * 78 * 55];
  const ok = got[0] === want[0] && got[1] === want[1];

  console.log(got.join(" "), ok ? "ok" : "WRONG");
  return ok ? 0 : 1;
}

function bench(raw) {
  for (const [name, lowest] of [
    ["part 1", false],
    ["part 2", true],
  ]) {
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

function main(argv) {
  if (argv.includes("--help")) {
    console.log("usage: day01.js [--check | --bench]");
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
