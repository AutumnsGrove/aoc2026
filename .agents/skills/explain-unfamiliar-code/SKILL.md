---
name: explain-unfamiliar-code
description: >
  Explain unfamiliar language mechanics (Rust, C, Go, TypeScript) to Autumn, who
  is fluent in basic Python only, using Python-anchored comparisons, tiny examples
  and plain words. Use when she asks "what is X", "why does that mean", "what does
  this line do", when she says a construct is confusing, or when she is reading one
  of the five aoc2026 implementations and hits syntax she does not know.
license: MIT
metadata:
  author: autumn
  version: "1.0.0"
allowed-tools:
  - Read
  - Bash(grep:*)
  - Bash(sed:*)
---

# Explaining unfamiliar code to a Python-first junior

## Who you are explaining to

- **Scripting**: basic Python. Knows loops, dicts, lists, functions, lambdas, `with
  open(...)`, a little numpy from a photo-sorting script. Not decorators,
  generators, classes, or metaprogramming.
- **Java**: one high-school course. `void` meaning "returns nothing" stuck; the
  rest did not.
- **Go, TypeScript, Svelte**: uses them, does not claim fluency.
- **Rust, C**: does not know them at all, and *wants* to learn Rust.
- **Self-description**: "a junior at best". She is not overselling or fishing —
  treat the level as accurate, and treat her as quick, because she is.

Her stated preference: *"slow, one at a time, with examples that are simple and no
words that are confusing."* When she says a language "makes a lot of sense", that
is a signal the format was right — do more of it.

## Goal

She can read the line, then restate it in her own words, without needing to look
anything up. Not "she saw an explanation" — she can *use* it.

## Rules

1. **Answer in the order she asked.** She lists questions numbered in her head;
   jumping around loses her.
2. **Anchor every concept to Python**, even when the mapping is imperfect — say so
   when it is imperfect (`long long` ≈ Python `int`, except Python's is unbounded).
3. **One concept per heading.** Code example of two to five lines. No wall of prose.
4. **Name the layer.** Language feature? Runtime? Library? Editor noise? The
   distinction is where beginners get lost — `process` showing as "undefined" is the
   editor missing type definitions, not a broken program.
5. **No "just", "simply", "obviously", "of course".** They are all ways of telling
   someone their confusion is silly.
6. **Do not introduce a term before explaining it.** If a word is unavoidable
   (`borrow`, `bounds check`), define it in the same sentence it first appears.
7. **Say what you did not measure.** "I measured the parse at 10.8 µs; I did not
   chase the 20 % gap in the loop, and I believe X but haven't proven it."
8. **Verify line numbers before quoting them** (`grep -n`). Files move when a part 2
   lands. If a number she quoted no longer exists, say the file grew and give the
   current one — never quietly answer about a different line.
9. **Offer the follow-up, do not quiz.** "The `&`/`&mut` thing takes three passes —
   want me to go deeper on that one?" rather than questions she has to pass.
10. **Tables for anything with more than three values** (type sizes, stdio
    functions, runtime costs). She scans tables and remembers them.

## The shape that worked (day 1, 2026)

```
### The question, restated in her words

Python version — three lines she already understands:

    counts[57] = 1

The other language's version:

    counts.set(57, 1)

One or two sentences: what is the same, what is genuinely different, and why the
language chose it that way.
```

Then, where it applies, a table of equivalents, and a note on what the compiler or
runtime was actually doing.

## Reference

- `references/day01-questions.md` — the questions she actually asked on day 1 and
  the answers that landed. Reuse the framing; do not re-derive it.

## Anti-patterns

- **A tour of the language** when she asked about one token.
- **Explaining the algorithm** when she asked about the syntax (she is reading code
  for mechanics here; the puzzle logic is fine).
- **Pretending a C detail is obvious.** `%llu`, `size_t`, `1u << 20` and `static`
  meaning three different things by context are all genuinely strange.
- **"Read the docs."** She is asking because the docs assume more than she has.
- **Silent correction.** If she misidentifies something, name the correct term the
  way someone would correct a friend: "close — that one's a keyword, not a function."
