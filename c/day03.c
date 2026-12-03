/* Day 3 in C: trees at the corners of a square, at any rotation.
 *
 * Same rule as the Rust version — the whole process, reading inputs/day03.txt
 * from the repository root, printing the same line — because a comparison that
 * quietly excludes file I/O or start-up compares nothing.
 *
 * Part 1 is three loops over the raw bytes: the side, the top row, the left
 * column, and four corner tests. No grid is built, no row pointers are kept:
 * `bytes + row * stride` is the row, and the stride counts the newline so the
 * byte after a row is the first byte of the next one.
 *
 * Part 2 keeps a list of the trees and takes every pair of them as a side of a
 * square: turn the side a quarter turn, `(dx, dy) -> (-dy, dx)`, and the other
 * two corners fall out. A side can carry a square on either hand, so both turns
 * are tried. Every square has four sides, so the count is divided by four.
 *
 * The coordinates are `long long`, not `size_t`: a rotated corner can land at
 * -1, and an unsigned type would turn that into a number big enough to pass a
 * naive bounds test.
 *
 * Build: cc -std=c11 -O3 -march=native -Wall -Wextra -o target/day03 c/day03.c
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define MAX_BYTES (1u << 20)
#define TREE '#'

typedef struct {
    size_t width;
    size_t height;
    size_t stride;
} grid;

/* Columns, rows, and how far it is from the start of one row to the next. */
static grid shape(const char *bytes, size_t len)
{
    grid g = {len, 0, len};

    const char *newline = memchr(bytes, '\n', len);
    if (newline != NULL) {
        g.stride = (size_t)(newline - bytes) + 1;
    }

    /* The newline, and a CR from a Windows copy, are not columns. */
    g.width = g.stride;
    while (g.width > 0 && (bytes[g.width - 1] == '\n' || bytes[g.width - 1] == '\r')) {
        g.width--;
    }

    size_t newlines = 0;
    for (size_t i = 0; i < len; i++) {
        if (bytes[i] == '\n') {
            newlines++;
        }
    }
    g.height = (len == 0 || bytes[len - 1] == '\n') ? newlines : newlines + 1;

    return g;
}

/* Part 1: every grid-aligned square, named by its side, its top row and its left
 * column. */
static unsigned long long part1(const char *bytes, size_t len)
{
    grid g = shape(bytes, len);
    size_t longest = g.width < g.height ? g.width : g.height;
    unsigned long long squares = 0;

    /* A square of side `s` needs s + 1 rows and s + 1 columns, so the side stops
     * one short of the smaller dimension. */
    for (size_t side = 1; side < longest; side++) {
        for (size_t row = 0; row + side < g.height; row++) {
            const char *top = bytes + row * g.stride;
            const char *bottom = top + side * g.stride;

            for (size_t col = 0; col + side < g.width; col++) {
                if (top[col] == TREE && top[col + side] == TREE &&
                    bottom[col] == TREE && bottom[col + side] == TREE) {
                    squares++;
                }
            }
        }
    }

    return squares;
}

/* Is (x, y) a tree? Off the map is not. */
static inline int is_tree(const char *bytes, size_t stride, long long x,
                          long long y, long long width, long long height)
{
    return x >= 0 && y >= 0 && x < width && y < height &&
           bytes[y * (long long)stride + x] == TREE;
}

/* Part 2: every square at any rotation. */
static unsigned long long part2(const char *bytes, size_t len)
{
    grid g = shape(bytes, len);

    /* One pair of coordinates per tree, and at most one tree per cell. */
    size_t most = g.width * g.height;
    int *xs = malloc((most ? most : 1) * sizeof *xs);
    int *ys = malloc((most ? most : 1) * sizeof *ys);
    if (xs == NULL || ys == NULL) {
        fputs("out of memory\n", stderr);
        exit(1);
    }

    size_t trees = 0;
    for (size_t row = 0; row < g.height; row++) {
        for (size_t col = 0; col < g.width; col++) {
            if (bytes[row * g.stride + col] == TREE) {
                xs[trees] = (int)col;
                ys[trees] = (int)row;
                trees++;
            }
        }
    }

    const long long right = (long long)g.width;
    const long long bottom_edge = (long long)g.height;
    unsigned long long corners = 0;

    for (size_t i = 0; i < trees; i++) {
        const long long x1 = xs[i];
        const long long y1 = ys[i];

        for (size_t j = i + 1; j < trees; j++) {
            const long long x2 = xs[j];
            const long long y2 = ys[j];
            const long long dx = x2 - x1;
            const long long dy = y2 - y1;

            if (is_tree(bytes, g.stride, x1 - dy, y1 + dx, right, bottom_edge) &&
                is_tree(bytes, g.stride, x2 - dy, y2 + dx, right, bottom_edge)) {
                corners++;
            }
            if (is_tree(bytes, g.stride, x1 + dy, y1 - dx, right, bottom_edge) &&
                is_tree(bytes, g.stride, x2 + dy, y2 - dx, right, bottom_edge)) {
                corners++;
            }
        }
    }

    free(xs);
    free(ys);

    return corners / 4;
}

/* The answer lands in a volatile sink, and that is not superstition: without it
 * clang proves the call is loop-invariant, hoists the whole sum out of the bench
 * loop in main, and reports 0 ns for work it never did. */
static volatile unsigned long long sink;

#define BENCH_RUNS 200 /* measurements; the fastest one wins */

/* Unlike day 2, one solve is big enough to time on its own — hundreds of
 * microseconds at least — so there is no batch to divide by: the macOS
 * clock_gettime tick is one microsecond, and this work is thousands of ticks.
 * A batch would only make each measurement slower. */
static double best_ns_per_solve(const char *bytes, size_t len,
                                unsigned long long (*solve)(const char *, size_t))
{
    double best = -1.0;

    for (int run = 0; run < BENCH_RUNS; run++) {
        struct timespec t0, t1;
        clock_gettime(CLOCK_MONOTONIC, &t0);
        sink = solve(bytes, len);
        clock_gettime(CLOCK_MONOTONIC, &t1);

        double ns = (double)(t1.tv_sec - t0.tv_sec) * 1e9 +
                    (double)(t1.tv_nsec - t0.tv_nsec);
        if (best < 0.0 || ns < best) {
            best = ns;
        }
    }

    if (sink == 0) {
        fputs("impossible answer\n", stderr);
        exit(1);
    }
    return best;
}

static int check(void)
{
    /* Every worked example from the puzzle text, both parts. The first ten are
     * the grid-aligned squares of part 1, the rest are the rotated ones from
     * part 2 — a map only appears here with the counts the puzzle states. */
    static const struct {
        const char *map;
        unsigned long long aligned;
        unsigned long long any;
    } examples[] = {
        {"#...#\n.....\n.....\n.....\n#...#\n", 1, 1},
        {".#..#\n.....\n.....\n.#..#\n.....\n", 1, 1},
        {".....\n.....\n.##..\n.##..\n.....\n", 1, 1},
        {"#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 1, 5},
        {"#..#\n.##.\n.##.\n#..#\n", 2, 2},
        {"#...#\n.....\n..#.#\n.....\n#.#.#\n", 2, 2},
        {"#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n", 2, 4},
        {".##..\n.##.#\n.....\n#.##.\n..##.\n", 2, 3},
        {"#.#.#\n.....\n#.#.#\n.....\n#.#.#\n", 5, 6},
        {"#####\n#####\n#####\n#####\n#####\n", 30, 50},
        {".#...\n....#\n.....\n#....\n...#.\n", 0, 1},
        {"..#..\n.....\n#...#\n.....\n..#..\n", 0, 1},
        {"....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n", 0, 1},
        {"#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n", 5, 6},
        {"..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n", 0, 6},
        {"#######\n#######\n#######\n#######\n#######\n#######\n#######\n", 91, 196},
    };

    int failed = 0;
    for (size_t i = 0; i < sizeof examples / sizeof examples[0]; i++) {
        size_t len = strlen(examples[i].map);
        unsigned long long aligned = part1(examples[i].map, len);
        unsigned long long any = part2(examples[i].map, len);
        if (aligned != examples[i].aligned || any != examples[i].any) {
            printf("example %zu -> %llu/%llu (want %llu/%llu)\n", i, aligned,
                   any, examples[i].aligned, examples[i].any);
            failed = 1;
        }
    }

    puts(failed ? "WRONG" : "ok");
    return failed;
}

int main(int argc, char **argv)
{
    if (argc > 1 && strcmp(argv[1], "--help") == 0) {
        fputs("usage: day03 [--check | --bench]\n", stdout);
        return 0;
    }

    if (argc > 1 && strcmp(argv[1], "--check") == 0) {
        return check();
    }

    static char buf[MAX_BYTES];
    FILE *handle = fopen("inputs/day03.txt", "rb");
    if (handle == NULL) {
        perror("inputs/day03.txt");
        return 1;
    }

    size_t len = fread(buf, 1, sizeof buf, handle);
    int failed = ferror(handle);
    fclose(handle);
    if (failed) {
        fputs("read error\n", stderr);
        return 1;
    }

    if (argc > 1 && strcmp(argv[1], "--bench") == 0) {
        printf("best %.0f ns per solve (part 1)\n", best_ns_per_solve(buf, len, part1));
        printf("best %.0f ns per solve (part 2)\n", best_ns_per_solve(buf, len, part2));
        return 0;
    }

    printf("day 03  part 1: %llu  part 2: %llu\n", part1(buf, len), part2(buf, len));
    return 0;
}
