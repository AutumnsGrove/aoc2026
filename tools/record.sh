#!/bin/sh
# Append this run's measurements to results/timings.csv.
#
# Every `process` row is the same measurement: spawn the real program, wait for
# it to exit, time it from outside. Best of N runs, microseconds. Nothing is
# excluded — not interpreter start-up, not reading the input, not printing.
#
# `startup` rows are the same program doing nothing, which is what tells you how
# much of a `process` number was the puzzle and how much was the runtime showing
# up for work.
set -eu
cd "$(dirname "$0")/.."

csv=results/timings.csv
mkdir -p "$(dirname "$csv")"
today=$(date +%Y-%m-%d)
machine=$(sysctl -n machdep.cpu.brand_string 2>/dev/null | tr ' ' '_' || echo unknown)

if [ ! -f "$csv" ]; then
    printf 'date,machine,language,scope,day,best_us,median_us\n' > "$csv"
fi

row() { # language scope day command...
    language=$1
    scope=$2
    day=$3
    shift 3

    # `row rust process 1 -- cmd` — drop the optional separator.
    if [ "${1:-}" = "--" ]; then
        shift
    fi

    values=$(python3 tools/wall.py --csv -- "$@")
    printf '%s,%s,%s,%s,%s,%s\n' "$today" "$machine" "$language" "$scope" "$day" "$values" >> "$csv"
    printf '%-8s %-8s day %-2s %s\n' "$language" "$scope" "$day" "$values"
}

echo "recorded in $csv"
row rust   process 1 -- ./rust/target/release/aoc2026 all
row rust   startup 0 -- ./rust/target/release/aoc2026 help
row c      process 1 -- ./target/day01
row c      startup 0 -- ./target/day01 --help
row go     process 1 -- ./target/day01-go
row go     startup 0 -- ./target/day01-go --help
row python process 1 -- python3 python/day01.py
row python startup 0 -- python3 -c pass
row ts     process 1 -- node ts/day01.ts
row ts     startup 0 -- node -e ''
row js     process 1 -- node ts/day01.js
row ts_bun process 1 -- bun ts/day01.ts
row ts_bun startup 0 -- bun -e ''
