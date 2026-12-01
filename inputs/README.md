# inputs

Advent of Code gives every account a different puzzle input, and
[the site asks that they not be published](https://adventofcode.com/about), so
nothing in here except this file is committed. `.gitignore` keeps `*.txt` out.

## Save your input

1. Log in at <https://adventofcode.com/2026/day/N>.
2. Copy the block of text inside the code block after "your puzzle input".
3. Save it **exactly** as `inputs/dayNN.txt` — `day01.txt`, `day02.txt`, and so
   on. Keep the trailing newline; none of the solutions rely on it either way,
   but editors that strip it cause confusing diffs later.

From the repository root:

```sh
./target/release/aoc2026 1   # one day
./target/release/aoc2026 all # everything
```

Answers go back to the site by hand, in the browser. This project never talks to
adventofcode.com, so there is no session cookie to store and no rate limit to
trip over.
