# aoc2026 — five languages, one rule.
#
#   make            every solved day, Rust. The project.
#   make day N=3    one day, Rust
#   make c          the same day(s) in C, Go, Python, TypeScript
#   make c N=2      just day 2 in C  (go/python/ts take N= the same way)
#   make bench      best-of-N per part, in process (Rust only)
#   make inner      the same, for every language, one block per day
#   make wall       the rule, repeated, from outside the process
#   make time       the rule, via /usr/bin/time -p
#   make compare    all five, on the same clock, per day
#   make results    append this run to results/timings.csv
#   make tally      the month in total, every language, added up
#   make inputs     record the inputs' checksums (not the inputs)
#   make answers    the answers so far
#   make test       cargo test, plus every language's self-check, per day
#   make agree      the five implementations print the same line, per day
#
# Every day gets a yardstick in all four other languages. Adding a day is: add
# its number to YDAYS, then one file per language (c/dayNN.c, go/dayNN/main.go,
# python/dayNN.py, ts/dayNN.ts). No new targets, no new rules.

RUST_BIN := rust/target/release/aoc2026
WALL_PY  := tools/wall.py
PY       := python3
BUN      := bun

# The days that exist in all five languages.
YDAYS := 1 2 3 4 5 6 7 8 9 10 11 12

# 1 -> 01, so a file name and the printed day always agree.
pad = $(if $(filter 1 2 3 4 5 6 7 8 9,$(1)),0$(1),$(1))

DAYS     := $(foreach day,$(YDAYS),$(call pad,$(day)))
# What a run touches: one day when N= is given, all of them otherwise.
SELECTED := $(if $(N),$(call pad,$(N)),$(DAYS))

C_BINS    := $(foreach day,$(DAYS),target/day$(day))
GO_BINS   := $(foreach day,$(DAYS),target/go/day$(day))
YARD_DEPS := $(C_BINS) $(GO_BINS)

.PHONY: default all day bench inner time wall c go python ts compare results inputs answers tally test agree fmt clean

default: all

$(RUST_BIN): $(shell find rust/src -name '*.rs') rust/Cargo.toml
	cargo build --release --quiet --manifest-path rust/Cargo.toml

target/day%: c/day%.c
	@mkdir -p target
	cc -std=c11 -O3 -march=native -Wall -Wextra -o $@ $<

# One package per day, so each day is its own `main`. `./day$*` is the package,
# `../$@` is the output path once cd has moved us into go/.
target/go/day%: go/day%/main.go go/go.mod
	@mkdir -p target/go
	cd go && go build -trimpath -ldflags='-s -w' -o ../$@ ./day$*

all: $(RUST_BIN)
	@./$(RUST_BIN) all

day: $(RUST_BIN)
	@if [ -z "$(N)" ]; then echo "usage: make day N=3" >&2; exit 2; fi
	@./$(RUST_BIN) $(N)

bench: $(RUST_BIN)
	@./$(RUST_BIN) bench

# In process, input already in memory: the algorithm without a runtime in the way.
inner: $(RUST_BIN) $(YARD_DEPS)
	@for day in $(SELECTED); do \
	  echo "day $$day"; \
	  ./$(RUST_BIN) bench $$((10#$$day)); \
	  printf 'c       '; ./target/day$$day --bench; \
	  printf 'go      '; ./target/go/day$$day --bench; \
	  printf 'python  '; $(PY) python/day$$day.py --bench; \
	  printf 'ts      '; $(BUN) ts/day$$day.ts --bench; \
	done

# /usr/bin/time -p reports the process wall clock: cold start, file reads,
# solving, printing, exit. Coarse, but it is the number the project is judged on.
time: $(RUST_BIN)
	@/usr/bin/time -p ./$(RUST_BIN) all

# Same measurement at a resolution that can see a two-millisecond process.
wall: $(RUST_BIN)
	@./$(RUST_BIN) wall

c: $(C_BINS)
	@for day in $(SELECTED); do ./target/day$$day; done

go: $(GO_BINS)
	@for day in $(SELECTED); do ./target/go/day$$day; done

python:
	@for day in $(SELECTED); do $(PY) python/day$$day.py; done

ts:
	@for day in $(SELECTED); do $(BUN) ts/day$$day.ts; done

# Node was dropped on 2026-12-02: Bun runs the same .ts file 7x faster and that is
# the runtime worth measuring from here. `git log -- ts/day01.js` has the twin we
# used to price Node's TypeScript layer.

# One clock for all five: spawn, wait for exit, best of twenty, one block per
# day. Never compare a number this produced to one `make inner` produced; they
# measure different things.
compare: $(RUST_BIN) $(YARD_DEPS)
	@for day in $(SELECTED); do \
	  echo "day $$day"; \
	  printf '  rust    '; $(WALL_PY) -- ./$(RUST_BIN) $$((10#$$day)); \
	  printf '  c       '; $(WALL_PY) -- ./target/day$$day; \
	  printf '  go      '; $(WALL_PY) -- ./target/go/day$$day; \
	  printf '  python  '; $(WALL_PY) -- $(PY) python/day$$day.py; \
	  printf '  ts      '; $(WALL_PY) -- $(BUN) ts/day$$day.ts; \
	done

results: $(RUST_BIN) $(YARD_DEPS)
	@./tools/record.sh $(DAYS)

# The inputs are gitignored, so their checksums are the only trace of them here.
# Run this after saving a new day's input: it catches a truncated paste now
# rather than after an hour of debugging a solution that was never wrong.
inputs:
	@./tools/record-inputs.sh >/dev/null
	@tail -n +9 results/input-checksums.txt

answers:
	@cat results/answers.csv

# Twelve days, one whole-process run each, best of 20, added up. The number is the
# CSV's, not a fresh measurement: run `make results` first if a day is missing.
tally:
	@./tools/tally.py

test: $(YARD_DEPS)
	cargo test --quiet --manifest-path rust/Cargo.toml
	@for day in $(DAYS); do \
	  ./target/day$$day --check | sed "s|^|day $$day  c       |" || exit 1; \
	  ./target/go/day$$day --check | sed "s|^|day $$day  go      |" || exit 1; \
	  $(PY) python/day$$day.py --check | sed "s|^|day $$day  python  |" || exit 1; \
	  $(BUN) ts/day$$day.ts --check | sed "s|^|day $$day  ts      |" || exit 1; \
	done

# `make test` proves every implementation agrees with the puzzle's worked example.
# This proves something different and equally necessary: that the five agree with
# each other, character for character. A formatter can differ while both are
# right, and a reader diffing five lines by eye is how that gets missed.
agree: $(RUST_BIN) $(YARD_DEPS)
	@status=0; for day in $(SELECTED); do \
	  distinct=$$( { ./$(RUST_BIN) $$((10#$$day)) 2>/dev/null; \
	                ./target/day$$day; \
	                ./target/go/day$$day; \
	                $(PY) python/day$$day.py; \
	                $(BUN) ts/day$$day.ts; } | sort -u ); \
	  count=$$(printf '%s\n' "$$distinct" | wc -l | tr -d ' '); \
	  if [ "$$count" = "1" ]; then \
	    echo "day $$day  agree  $$distinct"; \
	  else \
	    echo "day $$day  DISAGREE"; printf '%s\n' "$$distinct"; status=1; \
	  fi; \
	done; exit $$status

fmt:
	cargo fmt --manifest-path rust/Cargo.toml
	cd go && go fmt ./...

clean:
	cargo clean --manifest-path rust/Cargo.toml
	rm -rf target
