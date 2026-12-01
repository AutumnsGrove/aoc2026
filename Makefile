# aoc2026 — the entry points. `make time` is the one that matters.
#
#   make            build release, then show the answers
#   make day N=3    one day
#   make bench      best-of-N per part plus the whole pipeline
#   make time       the rule: whole process under 1 second
#   make test       cargo test

RUST_BIN := rust/target/release/aoc2026

.PHONY: default all day bench time wall test fmt clean

default: all

$(RUST_BIN): $(shell find rust/src -name '*.rs') rust/Cargo.toml
	cargo build --release --quiet --manifest-path rust/Cargo.toml

all: $(RUST_BIN)
	@./$(RUST_BIN) all

day: $(RUST_BIN)
	@if [ -z "$(N)" ]; then echo "usage: make day N=3" >&2; exit 2; fi
	@./$(RUST_BIN) $(N)

bench: $(RUST_BIN)
	@./$(RUST_BIN) bench

# /usr/bin/time -p reports the process wall clock: cold start, file reads,
# solving, printing, exit. This is the number the project is judged on.
time: $(RUST_BIN)
	@/usr/bin/time -p ./$(RUST_BIN) all

# Same measurement, but repeated and reported in microseconds. `/usr/bin/time -p`
# only resolves to 10 ms, which is blind at today's scale.
wall: $(RUST_BIN)
	@./$(RUST_BIN) wall

test:
	cargo test --quiet --manifest-path rust/Cargo.toml

fmt:
	cargo fmt --manifest-path rust/Cargo.toml

clean:
	cargo clean --manifest-path rust/Cargo.toml
