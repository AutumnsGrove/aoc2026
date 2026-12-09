#!/usr/bin/env python3
"""Day 9 in Python: the mainboard of trace tiles.

Same rule as the other four implementations: the whole process, reading
inputs/day09.txt from the repository root, printing the same line as they do.
Same algorithms as the Rust version — one local rule for part 1, then a search for
the single closed loop of part 2 — so diffing this file against
rust/src/days/day09.rs is the two languages.

Where this file is Python and not Rust with different punctuation:

  - A shape *is* the pair of directions it connects, as a 4-bit mask. Six shapes,
    six pairs of four directions, so `TILE` and `GLYPH` are one dict each way and
    the deduction is bit tests rather than character comparisons.
  - The board is padded with a `#` border, exactly as the Rust one is, so a
    neighbour is `board[r + dr][c + dc]` with no bounds check to write. Reading it
    is a list of lists because the repair has to write to it.
  - Part 2 searches over bitmask domains (`1 << shape`) and keeps an undo log
    rather than copying the board at every node: copying 20 000 entries per node
    is the single thing that would make this slow enough to matter.
  - `int.bit_count()` is "how many candidates are left" and `x & -x` picks the
    lowest set bit. Those two are the whole search.

Part 2 costs about 0.4 s here against 1.3 ms in Rust, with the same algorithm and
the same 909 search nodes. That gap is the comparison, not a difference in what
the code decides.
"""

import sys
import time

INPUT = "inputs/day09.txt"

# Directions as bits, so a shape is a 4-bit mask with exactly two bits set.
UP, RIGHT, DOWN, LEFT = 1, 2, 4, 8

GLYPH = {
    UP | DOWN: "|",
    LEFT | RIGHT: "-",
    DOWN | RIGHT: "F",
    DOWN | LEFT: "7",
    UP | RIGHT: "L",
    UP | LEFT: "J",
}
SHAPES = list(GLYPH)
TILE = {glyph: mask for mask, glyph in GLYPH.items()}

# Microseconds to print each shape, before the position factor.
BASE = {
    UP | DOWN: 2,
    LEFT | RIGHT: 3,
    DOWN | RIGHT: 5,
    DOWN | LEFT: 7,
    UP | RIGHT: 11,
    UP | LEFT: 13,
}

# For each direction: the bit a neighbour points back with, and the step to it.
STEP = {UP: (DOWN, -1, 0), RIGHT: (LEFT, 0, 1), DOWN: (UP, 1, 0), LEFT: (RIGHT, 0, -1)}

ALL_SHAPES = 0b111111

# What a domain says about a tile: the directions its candidates might use, and
# the ones every candidate uses. An empty domain is an obstruction, which requires
# nothing — hence zero, not the all-ones an intersection over no sets would give.
MAYBE = []
MUST = []
for _domain in range(64):
    _masks = [SHAPES[s] for s in range(len(SHAPES)) if _domain >> s & 1]
    _maybe = 0
    _must = 0b1111 if _masks else 0
    for _mask in _masks:
        _maybe |= _mask
        _must &= _mask
    MAYBE.append(_maybe)
    MUST.append(_must)

# FITS[(need << 4) | ban]: the shapes that use every direction in `need` and none
# in `ban` — the local rule, tabulated for all 256 pairs at once.
FITS = [0] * 256
for _need in range(16):
    for _ban in range(16):
        for _shape, _mask in enumerate(SHAPES):
            if _mask & _need == _need and _mask & _ban == 0:
                FITS[_need << 4 | _ban] |= 1 << _shape


def facing(bit: int, stride: int) -> tuple:
    """The bit a neighbour points back with, and the step to it, in a flat board."""
    if bit == UP:
        return DOWN, -stride
    if bit == DOWN:
        return UP, stride
    if bit == RIGHT:
        return LEFT, 1
    return RIGHT, -1


def picture(raw: str) -> list:
    """The input as rows of glyphs, padded with a `#` border all the way round."""
    body = [line.strip() for line in raw.splitlines() if line.strip()]
    width = len(body[0])
    wall = "#" * (width + 2)
    rows = ["#" + line.ljust(width, "#") + "#" for line in body]
    return [list(wall)] + [list(row) for row in rows] + [list(wall)]


def repaired(raw: str) -> list:
    """Part 1's local rule, run to a fixpoint.

    A damaged tile is repairable when its neighbours leave exactly one shape: the
    directions a neighbour already reaches back along are *required*, and the ones
    an obstruction, the edge of the board, or a finished neighbour rules out are
    impossible. Anything in between stays damaged.
    """
    board = picture(raw)
    height = len(board) - 2
    width = len(board[0]) - 2

    queue = [(r, c) for r in range(1, height + 1) for c in range(1, width + 1) if board[r][c] == "."]

    while queue:
        r, c = queue.pop()
        if board[r][c] != ".":
            continue

        need = ban = 0
        for bit, (back, dr, dc) in STEP.items():
            neighbour = board[r + dr][c + dc]
            if neighbour == "#":
                ban |= bit
            elif neighbour == ".":
                continue
            elif TILE[neighbour] & back:
                need |= bit
            else:
                ban |= bit

        fits = FITS[need << 4 | ban]
        if fits.bit_count() == 1:
            board[r][c] = GLYPH[SHAPES[fits.bit_length() - 1]]
            for bit, (back, dr, dc) in STEP.items():
                if board[r + dr][c + dc] == ".":
                    queue.append((r + dr, c + dc))

    return board


def print_time(board: list) -> int:
    """Base time times `1 + row + 1000 * column`, over every tile with a shape."""
    total = 0
    for r in range(1, len(board) - 1):
        for c in range(1, len(board[0]) - 1):
            mask = TILE.get(board[r][c])
            if mask is not None:
                total += BASE[mask] * (1 + (r - 1) + 1000 * (c - 1))
    return total


class Loop:
    """Part 2: finish the board so that every trace is one closed circuit.

    The rule part 1 used is necessary and nowhere near enough — on the real board
    it leaves 1705 tiles. What is missing is global: the traces are one circuit, so
    a connection that closes a loop while any tile is still undecided is wrong.
    That single fact prunes the search to a few hundred nodes.
    """

    def __init__(self, board: list):
        self.board = board
        self.height = len(board) - 2
        self.width = len(board[0]) - 2
        self.stride = self.width + 2
        size = self.stride * (self.height + 2)

        self.dom = [0] * size
        for r in range(1, self.height + 1):
            for c in range(1, self.width + 1):
                glyph = board[r][c]
                cell = r * self.stride + c
                if glyph in TILE:
                    self.dom[cell] = 1 << SHAPES.index(TILE[glyph])
                elif glyph == ".":
                    self.dom[cell] = ALL_SHAPES

        self.nbrs = [()] * size
        for r in range(1, self.height + 1):
            for c in range(1, self.width + 1):
                cell = r * self.stride + c
                self.nbrs[cell] = (
                    (cell - self.stride, UP, DOWN),
                    (cell + 1, RIGHT, LEFT),
                    (cell + self.stride, DOWN, UP),
                    (cell - 1, LEFT, RIGHT),
                )

        # Union-find over tiles, with an undo log: path compression is left out
        # because it rewrites nodes it did not create, and joining by weight keeps
        # the trees shallow enough for that not to matter.
        self.parent = list(range(size))
        self.weight = [1] * size
        self.links = []

        self.changes = []
        self.open = [cell for cell in range(size) if self.dom[cell].bit_count() > 1]
        self.undecided = len(self.open)

    def find(self, cell: int) -> int:
        while self.parent[cell] != cell:
            cell = self.parent[cell]
        return cell

    def link(self, cell: int, bit: int) -> bool:
        """Record an edge both ends are certain of. False: it closed a loop early."""
        back, step = facing(bit, self.stride)
        neighbour = cell + step
        if self.dom[neighbour] == 0 or not MUST[self.dom[neighbour]] & back:
            return True

        left, right = self.find(cell), self.find(neighbour)
        if left == right:
            return self.undecided == 0
        if self.weight[left] < self.weight[right]:
            left, right = right, left
        self.links.append((right, self.parent[right], left, self.weight[left]))
        self.parent[right] = left
        self.weight[left] += self.weight[right]
        return True

    def link_all(self) -> bool:
        """Link what is already certain before the search moves.

        Only the down and right edges are walked, so each edge is seen from exactly
        one end and this pass cannot mistake its own work for a loop.
        """
        for cell in range(len(self.dom)):
            must = MUST[self.dom[cell]]
            for bit in (DOWN, RIGHT):
                if must & bit and not self.link(cell, bit):
                    return False
        return True

    def mark(self) -> tuple:
        return len(self.changes), len(self.links)

    def undo(self, mark: tuple) -> None:
        changes, links = mark
        while len(self.changes) > changes:
            cell, old = self.changes.pop()
            if self.dom[cell].bit_count() == 1 and old.bit_count() > 1:
                self.undecided += 1
            self.dom[cell] = old
        while len(self.links) > links:
            child, parent, root, weight = self.links.pop()
            self.parent[child] = parent
            self.weight[root] = weight

    def narrow(self, cell: int, domain: int) -> bool:
        """Cut a tile's domain down, recording what it takes to undo this."""
        old = self.dom[cell]
        self.changes.append((cell, old))
        self.dom[cell] = domain
        if old.bit_count() > 1 and domain.bit_count() == 1:
            self.undecided -= 1

        # A direction this tile now *must* take, where the neighbour must take the
        # opposite one, is an edge decided for good. Every edge is found here: an
        # edge only becomes certain when one of its ends narrows, and that end is
        # the tile being looked at.
        became = MUST[domain] & ~MUST[old]
        while became:
            bit = became & -became
            became ^= bit
            if not self.link(cell, bit):
                return False
        return True

    def propagate(self, queue: list) -> bool:
        dom, nbrs = self.dom, self.nbrs
        while queue:
            cell = queue.pop()
            old = dom[cell]
            if not old:
                continue

            need = ban = 0
            for neighbour, bit, back in nbrs[cell]:
                there = dom[neighbour]
                if not MAYBE[there] & back:
                    ban |= bit
                elif MUST[there] & back:
                    need |= bit

            domain = old & FITS[need << 4 | ban]
            if not domain:
                return False
            if domain != old:
                if not self.narrow(cell, domain):
                    return False
                for neighbour, _, _ in nbrs[cell]:
                    queue.append(neighbour)
        return True

    def one_loop(self) -> bool:
        only = None
        for cell in range(len(self.dom)):
            if self.dom[cell] == 0:
                continue
            root = self.find(cell)
            if only is None:
                only = root
            elif only != root:
                return False
        return True

    def branch(self, queue: list) -> bool:
        mark = self.mark()

        if self.propagate(queue):
            choice = None
            for cell in self.open:
                count = self.dom[cell].bit_count()
                if count > 1 and (choice is None or count < self.dom[choice].bit_count()):
                    choice = cell

            if choice is None:
                # Every tile has a shape, and the cycle rule has already refused
                # every loop that closed too early. What is left is one loop.
                return self.one_loop()

            options = self.dom[choice]
            seed = [choice] + [neighbour for neighbour, _, _ in self.nbrs[choice]]
            while options:
                option = options & -options
                options ^= option

                tried = self.mark()
                if self.narrow(choice, option) and self.branch(list(seed)):
                    return True
                self.undo(tried)

        self.undo(mark)
        return False

    def solve(self) -> bool:
        """Fill the board in. On success it holds a shape in every trace tile."""
        if not self.link_all() or not self.branch(list(self.open)):
            return False

        for r in range(1, self.height + 1):
            for c in range(1, self.width + 1):
                domain = self.dom[r * self.stride + c]
                if domain:
                    self.board[r][c] = GLYPH[SHAPES[domain.bit_length() - 1]]
        return True


def part1(raw: str) -> int:
    return print_time(repaired(raw))


def part2(raw: str) -> int:
    board = repaired(raw)
    if not Loop(board).solve():
        raise ValueError("the mainboard cannot be repaired into a single loop")
    return print_time(board)


def report(raw: str) -> None:
    print(f"day 09  part 1: {part1(raw)}  part 2: {part2(raw)}")


def bench() -> None:
    """Best of a few, input already in memory, same shape as the other four.

    Fewer runs than the other days because part 2 is four hundred milliseconds of
    Python rather than four microseconds: twenty of those is a coffee break, and
    best-of-5 already finds the fast one.
    """
    raw = open(INPUT).read()

    for name, solve in (("part 1", part1), ("part 2", part2)):
        best = float("inf")

        for _ in range(5):
            started = time.perf_counter()
            solve(raw)
            best = min(best, time.perf_counter() - started)

        print(f"best {best * 1e6:.1f} µs per solve ({name})")


# The worked examples, with the totals the puzzle prints. Both parts of the tiny
# board come from the puzzle too: it is already one closed loop around its `#`.
EXAMPLES = (
    ("...#..\n......\nF...F.\nL..7..\n......\n...#..\n", 290521, 662985),
    ("F-7\n|#|\nL-J\n", 50104, 50104),
    (
        "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n"
        ".....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........\n",
        1853455,
        2663193,
    ),
)


def check() -> int:
    problems = []

    for raw, want_first, want_second in EXAMPLES:
        if (found := part1(raw)) != want_first:
            problems.append(f"part 1 example -> {found} (want {want_first})")
        if (found := part2(raw)) != want_second:
            problems.append(f"part 2 example -> {found} (want {want_second})")

    # Part 1 must never print more than part 2: the second repair only adds tiles.
    if part1(EXAMPLES[0][0]) > part2(EXAMPLES[0][0]):
        problems.append("part 1 printed more than part 2, which cannot happen")

    print("\n".join(problems) or "ok")
    return 1 if problems else 0


def main(argv: list) -> int:
    if "--help" in argv:
        print("usage: day09.py [--check | --bench]")
        return 0

    if "--check" in argv:
        return check()

    if "--bench" in argv:
        bench()
        return 0

    report(open(INPUT).read())
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
