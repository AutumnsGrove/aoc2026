#!/bin/sh
# Record the shape and checksum of every input, without copying the input.
#
# The inputs are gitignored, so this is the only trace of them in the repository:
# enough to prove which numbers produced an answer, nothing that would let
# someone else run the puzzle.
set -eu
cd "$(dirname "$0")/.."

out=results/input-checksums.txt
today=$(date +%Y-%m-%d)

{
    printf '# Input checksums\n#\n'
    printf '# The input files themselves stay out of git: they are personal to an Advent of\n'
    printf '# Code account. This file records their identity instead, so an answer or a\n'
    printf '# timing can always be tied to the exact numbers it came from, and a re-pasted\n'
    printf '# or truncated input is caught before it wastes an hour.\n#\n'
    printf '#   make inputs    re-records this file from whatever is in inputs/\n#\n'
    printf '# %-64s %-10s %5s  %5s  %s\n' sha256 file lines bytes recorded

    for input in inputs/day*.txt; do
        [ -e "$input" ] || continue
        name=$(basename "$input")
        sum=$(shasum -a 256 "$input" | cut -d' ' -f1)
        lines=$(wc -l < "$input" | tr -d ' ')
        bytes=$(wc -c < "$input" | tr -d ' ')
        printf '  %-64s %-10s %5s  %5s  %s\n' "$sum" "$name" "$lines" "$bytes" "$today"
    done
} > "$out"

cat "$out"
