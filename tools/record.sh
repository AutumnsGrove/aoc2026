#!/bin/sh
# Append this run's measurements to results/timings.csv.
#
#   tools/record.sh 01 02        every language, one block per day
#   tools/record.sh 02           just day 2
#
# Every `process` row is the same measurement: spawn the real program solving
# that one day, wait for it to exit, time it from outside. Best of N runs,
# microseconds. Nothing is excluded — not interpreter start-up, not reading the
# input, not printing.
#
# `startup` rows are the same program doing nothing (`--help` / `help`), which is
# what tells you how much of a `process` number was the puzzle and how much was
# the runtime showing up for work. They are recorded once, under day 0, because
# a runtime's floor does not depend on the puzzle.
set -eu
cd "$(dirname "$0")/.."

csv=results/timings.csv
mkdir -p "$(dirname "$csv")"
today=$(date +%Y-%m-%d)
machine=$(sysctl -n machdep.cpu.brand_string 2>/dev/null | tr ' ' '_' || echo unknown)

if [ ! -f "$csv" ]; then
    printf 'date,machine,language,scope,day,best_us,median_us\n' > "$csv"
fi

# 01 -> 1, without `$((10#$day))`: this script is POSIX sh.
numeric() {
    case $1 in
    0?*) echo "${1#0}" ;;
    *) echo "$1" ;;
    esac
}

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

days=${*:-01}
first=${days%% *}

echo "recorded in $csv"

for day in $days; do
    row rust process "$(numeric "$day")" -- ./rust/target/release/aoc2026 "$(numeric "$day")"
done
row rust startup 0 -- ./rust/target/release/aoc2026 help

for day in $days; do
    row c process "$(numeric "$day")" -- ./target/day"$day"
done
row c startup 0 -- ./target/day"$first" --help

for day in $days; do
    row go process "$(numeric "$day")" -- ./target/go/day"$day"
done
row go startup 0 -- ./target/go/day"$first" --help

for day in $days; do
    row python process "$(numeric "$day")" -- python3 python/day"$day".py
done
row python startup 0 -- python3 -c pass

for day in $days; do
    row ts process "$(numeric "$day")" -- bun ts/day"$day".ts
done
row ts startup 0 -- bun -e ''
