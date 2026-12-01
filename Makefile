# aoc2026 — five languages, one rule.
#
#   make            every solved day, Rust. The project.
#   make day N=3    one day
#   make bench      best-of-N per part, in process (Rust only)
#   make inner      the same, for every language, one line each
#   make wall       the rule, repeated, from outside the process
#   make time       the rule, via /usr/bin/time -p
#   make compare    all five, on the same clock
#   make results    append this run to results/timings.csv
#   make inputs     record the inputs' checksums (not the inputs)
#   make answers    the answers so far
#   make test       cargo test, plus every language's self-check

RUST_BIN := rust/target/release/aoc2026
C_BIN    := target/day01
GO_BIN   := target/day01-go
PY_CMD   := python3 python/day01.py
TS_CMD   := node ts/day01.ts
JS_CMD   := node ts/day01.js
BUN_CMD  := bun ts/day01.ts
WALL_PY  := tools/wall.py

.PHONY: default all day bench inner time wall c go python ts js bun compare results inputs answers test fmt clean

default: all

$(RUST_BIN): $(shell find rust/src -name '*.rs') rust/Cargo.toml
	cargo build --release --quiet --manifest-path rust/Cargo.toml

$(C_BIN): c/day01.c
	@mkdir -p target
	cc -std=c11 -O3 -march=native -Wall -Wextra -o $@ $<

$(GO_BIN): go/day01.go go/go.mod
	@mkdir -p target
	cd go && go build -trimpath -ldflags='-s -w' -o ../$(GO_BIN) .

all: $(RUST_BIN)
	@./$(RUST_BIN) all

day: $(RUST_BIN)
	@if [ -z "$(N)" ]; then echo "usage: make day N=3" >&2; exit 2; fi
	@./$(RUST_BIN) $(N)

bench: $(RUST_BIN)
	@./$(RUST_BIN) bench

# In process, input already in memory: the algorithm without a runtime in the way.
inner: $(RUST_BIN) $(C_BIN) $(GO_BIN)
	@echo "rust";   ./$(RUST_BIN) bench
	@echo "c";      ./$(C_BIN) --bench
	@echo "go";     ./$(GO_BIN) --bench
	@echo "python"; $(PY_CMD) --bench
	@echo "ts";     $(TS_CMD) --bench
	@echo "js";     $(JS_CMD) --bench
	@echo "bun";    $(BUN_CMD) --bench

# /usr/bin/time -p reports the process wall clock: cold start, file reads,
# solving, printing, exit. Coarse, but it is the number the project is judged on.
time: $(RUST_BIN)
	@/usr/bin/time -p ./$(RUST_BIN) all

# Same measurement at a resolution that can see a two-millisecond process.
wall: $(RUST_BIN)
	@./$(RUST_BIN) wall

c: $(C_BIN)
	@./$(C_BIN)

go: $(GO_BIN)
	@./$(GO_BIN)

python:
	@$(PY_CMD)

ts:
	@$(TS_CMD)

# The same program with every type annotation deleted: it exists to price Node's
# TypeScript layer, which is not free.
js:
	@$(JS_CMD)

bun:
	@$(BUN_CMD)

# One clock for all five: spawn, wait for exit, best of twenty. Never compare a
# number this produced to one `make inner` produced; they measure different things.
compare: $(RUST_BIN) $(C_BIN) $(GO_BIN)
	@printf 'rust       '; $(WALL_PY) -- ./$(RUST_BIN) all
	@printf 'c          '; $(WALL_PY) -- ./$(C_BIN)
	@printf 'go         '; $(WALL_PY) -- ./$(GO_BIN)
	@printf 'python     '; $(WALL_PY) -- $(PY_CMD)
	@printf 'ts (node)  '; $(WALL_PY) -- $(TS_CMD)
	@printf 'js (node)  '; $(WALL_PY) -- $(JS_CMD)
	@printf 'ts (bun)   '; $(WALL_PY) -- $(BUN_CMD)

results: $(RUST_BIN) $(C_BIN) $(GO_BIN)
	@./tools/record.sh

# The inputs are gitignored, so their checksums are the only trace of them here.
# Run this after saving a new day's input: it catches a truncated paste now
# rather than after an hour of debugging a solution that was never wrong.
inputs:
	@./tools/record-inputs.sh >/dev/null
	@tail -n +9 results/input-checksums.txt

answers:
	@cat results/answers.csv

test: $(C_BIN) $(GO_BIN)
	cargo test --quiet --manifest-path rust/Cargo.toml
	@./$(C_BIN) --check
	@./$(GO_BIN) --check
	@$(PY_CMD) --check
	@$(TS_CMD) --check
	@$(JS_CMD) --check
	@$(BUN_CMD) --check
	@ts=$$($(TS_CMD)); js=$$($(JS_CMD)); \
		if [ "$$ts" = "$$js" ]; then echo "ts and js agree: $$ts"; \
		else echo "ts and js DIVERGED: $$ts / $$js"; exit 1; fi

fmt:
	cargo fmt --manifest-path rust/Cargo.toml
	gofmt -w go

clean:
	cargo clean --manifest-path rust/Cargo.toml
	rm -rf target
