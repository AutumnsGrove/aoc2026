# aoc2026 — the entry points. `make time` is the one that matters.
#
#   make            build release, then show the answers
#   make day N=3    one day
#   make bench      best-of-N per part plus the whole pipeline
#   make time       the rule: whole process under 1 second
#   make test       cargo test

BIN := target/release/aoc2026

.PHONY: default all day bench time test fmt clean

default: all

$(BIN): $(shell find src -name '*.rs') Cargo.toml
	cargo build --release --quiet

all: $(BIN)
	@./$(BIN) all

day: $(BIN)
	@if [ -z "$(N)" ]; then echo "usage: make day N=3" >&2; exit 2; fi
	@./$(BIN) $(N)

bench: $(BIN)
	@./$(BIN) bench

# /usr/bin/time -p reports the process wall clock: cold start, file reads,
# solving, printing, exit. This is the number the project is judged on.
time: $(BIN)
	@/usr/bin/time -p ./$(BIN) all

test:
	cargo test --quiet

fmt:
	cargo fmt

clean:
	cargo clean
