# Day 1, 2026 — the questions she asked, and the answers that landed

Kept because the framing worked. Reuse it; only re-derive when the language changes.

## TypeScript

**"What is a Map? I understand vectors and arrays."**
An array is a numbered shelf; a Map is a shelf with labels instead. Show the Python
`dict` first, then `counts.set(57, 1)` / `counts.get(57)` / `counts.get(999) ?? 0`.

**"The editor says `process` is undefined — is it a standard library import?"**
It is the running program itself: `process.argv` ≈ `sys.argv`, `process.exit` ≈
`sys.exit`, `process.hrtime.bigint()` ≈ `time.perf_counter_ns()`. It comes from the
*runtime*, not the language, and the editor's red squiggle means its dictionary of
runtime facts (`@types/node`) was never installed. It runs fine. Red ≠ broken.

**Why not use `{}` instead of `Map`?**
Objects stringify numeric keys and inherit `toString`, `constructor`. Map is the
purpose-built one.

**`??` vs `||`**
Nullish coalescing only falls back on null/undefined, so a stored `0` survives.

**`sort((a, b) => a[1] - b[1])`**
Compare numbers; the default sort stringifies and `"10" < "9"`.

## C

**`unsigned` / `signed` — is that memory management?**
No. It is how the 32 bits of an `int` are interpreted: signed spends one bit on
the sign (±2.1 billion), unsigned spends it on magnitude (0 to 4.29 billion). Counts
are unsigned because they cannot be negative.

**`memset` — is that memory management?**
It fills a block of memory with one byte. It is the C spelling of `[0] * 900`.
A `static` array is already all zeroes, so it is only needed on reuse.

**`inline`**
A hint: paste the function body at the call site instead of jumping. `static`
on a function means file-private — Python's leading underscore, but enforced.

**`fprintf` — why is print surrounded by `f`? Two print functions?**
One function family; `f` means *file*. `printf(x)` is `fprintf(stdout, x)`. `fopen`,
`fclose` are the same family. Python's `print(..., file=sys.stderr)` is the sibling.

**`long long`, is there a `short`?**
Yes. Sizes of box: `short` ~16 bits, `int` ~32, `long long` ≥64. `long long` is one
type name, not two words. `double` is the 64-bit decimal — Python's `float` *is* a
C double. `%llu` in the format string must match the box or C prints garbage.

## Rust

**"Why so many files?"**
Modules are files, one puzzle per file, and `main.rs` stays readable at day 25.
Only `days/dayNN.rs` is puzzle logic; the rest is plumbing.

**`mut`**
Immutable by default; `mut` opts a binding into reassignment. The compiler can then
flag accidental writes and optimise a value it knows never changes.

**`::`**
Path lookup: `std::iter::from_fn` is Python's `std.iter.from_fn`. `::` for paths,
`.` for method calls.

**`||`**
An empty parameter list. `|| 3` is `lambda: 3`; `|x| x + 1` is `lambda x: x + 1`.
`move` in front means the closure owns what it captures instead of borrowing.

**`let`**
Declares and assigns. `let mut` to allow change; `const` for compile-time constants.

**`&`**
"Here is a view of x, not a copy." `&mut` is a view you may change. Python variables
are already references, which is why she has never had to write this.

**`super::*`**
Parent module — `..` in a filesystem, `from . import *` in Python. Coloured red
because `super` is a keyword, not a name someone chose.

## Meta-lessons that applied

- Name the layer first (language / runtime / library / editor). Most confusion is
  about which layer is talking.
- Say what is *not* measured rather than filling the gap with a plausible reason.
- "That is C for you" lands better than "that's just how C works": it names the
  design choice instead of shrugging.
