# aoc2026 — three languages, one rule.
#
#   make            every solved day, Rust. The project.
#   make day N=3    one day
#   make bench      best-of-N per part, in process
#   make wall       the rule, repeated, from outside the process
#   make time       the rule, via /usr/bin/time -p
#   make c          day 1 in C
#   make python     day 1 in Python
#   make compare    all three, on the same clock
#   make results    append this run to results/timings.csv
#   make inputs     record the inputs' checksums (not the inputs)
#   make test       cargo test, plus the C and Python self-checks

RUST_BIN := rust/target/release/aoc2026
C_BIN    := target/day01
PY_BIN   := python3 python/day01.py
WALL_PY  := tools/wall.py

.PHONY: default all day bench time wall c python compare results inputs answers test fmt clean

default: all

$(RUST_BIN): $(shell find rust/src -name '*.rs') rust/Cargo.toml
	cargo build --release --quiet --manifest-path rust/Cargo.toml

$(C_BIN): c/day01.c
	@mkdir -p target
	cc -std=c11 -O3 -march=native -Wall -Wextra -o $@ $<

all: $(RUST_BIN)
	@./$(RUST_BIN) all

day: $(RUST_BIN)
	@if [ -z "$(N)" ]; then echo "usage: make day N=3" >&2; exit 2; fi
	@./$(RUST_BIN) $(N)

bench: $(RUST_BIN)
	@./$(RUST_BIN) bench

# /usr/bin/time -p reports the process wall clock: cold start, file reads,
# solving, printing, exit. Coarse, but it is the number the project is judged on.
time: $(RUST_BIN)
	@/usr/bin/time -p ./$(RUST_BIN) all

# Same measurement at a resolution that can see a two-millisecond process.
wall: $(RUST_BIN)
	@./$(RUST_BIN) wall

c: $(C_BIN)
	@./$(C_BIN)

python:
	@$(PY_BIN)

# One clock for all three: spawn, wait for exit, best of twenty. Never compare
# a number this produced to one a different tool produced.
compare: $(RUST_BIN) $(C_BIN)
	@printf 'rust     '; python3 $(WALL_PY) -- ./$(RUST_BIN) all
	@printf 'c        '; python3 $(WALL_PY) -- ./$(C_BIN)
	@printf 'python   '; python3 $(WALL_PY) -- $(PY_BIN)

results: $(RUST_BIN) $(C_BIN)
	@./tools/record.sh

# The inputs are gitignored, so their checksums are the only trace of them here.
# Run this after saving a new day's input: it catches a truncated paste now
# rather than after an hour of debugging a solution that was never wrong.
inputs:
	@./tools/record-inputs.sh >/dev/null
	@cat results/input-checksums.txt | tail -n +9

answers:
	@cat results/answers.csv

test: $(C_BIN)
	cargo test --quiet --manifest-path rust/Cargo.toml
	@./$(C_BIN) --check
	@$(PY_BIN) --check

fmt:
	cargo fmt --manifest-path rust/Cargo.toml

clean:
	cargo clean --manifest-path rust/Cargo.toml
	rm -rf target
