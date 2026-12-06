/* Day 6 in C: the yardstick.
 *
 * Same rule as the other four implementations: the whole process, reading
 * inputs/day06.txt from the repository root, printing the same line as they do.
 * Same algorithm as the Rust version on purpose — the wires are adjacency lists,
 * two breadth-first searches from a corner give every light a (row, column), and
 * part 2 picks which of the eight ways up the grid the three anchor lights say it
 * is — so diffing this file against rust/src/days/day06.rs shows the two
 * languages.
 *
 * Things that are C here, and not Rust with different punctuation:
 *
 *   - Every buffer is `static`, sized by a `#define`, so a solve touches no
 *     allocator at all: the whole board is 200 KB of BSS that the OS hands over
 *     zeroed. Only the range a solve actually used is cleared between runs.
 *   - The adjacency list is the same counting-sort layout as Rust's, written with
 *     a prefix-sum loop and a `cursor` — the array-of-slices problem is the same
 *     problem in both languages.
 *   - Coordinates are `int`, so `-r` and `-c` in the eight symmetries are just
 *     arithmetic with no `i64` to spell out.
 *   - `best_ns_per_solve` batches solves: `clock_gettime(CLOCK_MONOTONIC)` on
 *     macOS ticks in whole microseconds and one solve here is a few, so a single
 *     timed call would mostly measure rounding. c/day02.c explains the `volatile`
 *     sink that keeps clang from deleting the call.
 *
 * Build: cc -std=c11 -O3 -march=native -Wall -Wextra -o target/day06 c/day06.c
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define MAX_BYTES (1u << 20)
/* The largest ID the input uses is 2026; room to spare, since a buffer index is
 * cheaper than a lookup from ID to index. */
#define MAX_LIGHTS 4096
#define MAX_WIRES 8192

#define BENCH_RUNS 20
#define BENCH_BATCH 20

/* The file on disk, and every buffer one solve needs. */
static char raw[MAX_BYTES];
static unsigned pairs[2 * MAX_WIRES];
static unsigned starts[MAX_LIGHTS + 2];
static unsigned cursor[MAX_LIGHTS + 2];
static unsigned edges[2 * MAX_WIRES];
static unsigned queue_buf[MAX_LIGHTS + 1];
static unsigned dist_first[MAX_LIGHTS + 1];
static unsigned dist_beside[MAX_LIGHTS + 1];
static int rows[MAX_LIGHTS + 1];
static int columns[MAX_LIGHTS + 1];

/* How many IDs the input uses: valid IDs are 0 .. lights - 1. */
static unsigned lights;
/* Corner to opposite corner, in steps: `2m` for `m + 1` lights on a side. */
static int across;

static volatile unsigned long long sink;

/* Every wire as a flattened pair of IDs, and the largest ID seen.
 *
 * One pass over the bytes, one branch each: a digit extends the number being
 * read, a dash means "that number was the light at the start of the line", and
 * any other byte ends a number, which makes it a neighbour. The comma and the
 * newline are both "any other byte". */
static unsigned parse(const char *input, size_t len)
{
    unsigned wires = 0;
    unsigned number = 0;
    unsigned light = 0;
    unsigned largest = 0;

    for (size_t i = 0; i < len; i++) {
        unsigned char byte = (unsigned char)input[i];

        if (byte >= '0' && byte <= '9') {
            number = number * 10 + (unsigned)(byte - '0');
        } else if (byte == '-') {
            light = number;
            number = 0;
        } else if (number != 0) {
            if (wires < MAX_WIRES) {
                pairs[2 * wires] = light;
                pairs[2 * wires + 1] = number;
            }
            if (light > largest) {
                largest = light;
            }
            if (number > largest) {
                largest = number;
            }
            wires++;
            number = 0;
        }
    }

    lights = largest + 1;
    return wires;
}

/* Counting sort into one flat edge array: `edges[starts[id] .. starts[id + 1]]`
 * are the neighbours of `id`. Each wire is written twice, once per end. */
static void layout(unsigned wires)
{
    memset(cursor, 0, (size_t)(lights + 1) * sizeof cursor[0]);

    for (unsigned k = 0; k < wires; k++) {
        cursor[pairs[2 * k]]++;
        cursor[pairs[2 * k + 1]]++;
    }

    starts[0] = 0;
    for (unsigned id = 0; id < lights; id++) {
        starts[id + 1] = starts[id] + cursor[id];
    }

    memcpy(cursor, starts, (size_t)lights * sizeof cursor[0]);

    for (unsigned k = 0; k < wires; k++) {
        unsigned a = pairs[2 * k];
        unsigned b = pairs[2 * k + 1];

        edges[cursor[a]++] = b;
        edges[cursor[b]++] = a;
    }
}

static unsigned degree(unsigned light)
{
    return starts[light + 1] - starts[light];
}

/* Breadth-first distances from `from` into `dist`; returns the furthest light. */
static unsigned distances(unsigned from, unsigned *dist)
{
    memset(dist, 0xff, (size_t)lights * sizeof dist[0]);
    dist[from] = 0;

    unsigned head = 0;
    unsigned tail = 0;
    unsigned furthest = from;
    queue_buf[tail++] = from;

    while (head < tail) {
        unsigned light = queue_buf[head++];
        unsigned next_distance = dist[light] + 1;

        for (unsigned at = starts[light]; at < starts[light + 1]; at++) {
            unsigned next = edges[at];

            if (dist[next] == 0xffffffffu) {
                dist[next] = next_distance;
                furthest = next;
                queue_buf[tail++] = next;
            }
        }
    }

    return furthest;
}

/* Read the input and put every light on a (row, column).
 *
 * A light's distance from one corner is `row + column`; from the corner beside
 * it, `row + (m - column)`. Two equations, so both fall out — no drawing. */
static void build(const char *input, size_t len)
{
    unsigned wires = parse(input, len);
    layout(wires);

    unsigned corners[4];
    unsigned count = 0;

    for (unsigned id = 0; id < lights; id++) {
        if (degree(id) == 2) {
            if (count < 4) {
                corners[count] = id;
            }
            count++;
        }
    }
    if (count != 4) {
        fputs("the wires do not form a square grid\n", stderr);
        exit(1);
    }

    unsigned far = distances(corners[0], dist_first);
    across = (int)dist_first[far];
    int m = across / 2;

    unsigned beside = 0;
    for (int i = 1; i < 4; i++) {
        if ((int)dist_first[corners[i]] == m) {
            beside = corners[i];
            break;
        }
    }
    distances(beside, dist_beside);

    for (unsigned id = 0; id < lights; id++) {
        if (dist_first[id] == 0xffffffffu) {
            rows[id] = -1;
            columns[id] = -1;
            continue;
        }

        int row = ((int)dist_first[id] + (int)dist_beside[id] - m) / 2;
        rows[id] = row;
        columns[id] = (int)dist_first[id] - row;
    }
}

/* Part 1: the ID of the light at the middle of the grid. */
static unsigned long long part1(const char *input, size_t len)
{
    build(input, len);

    int middle = across / 4;

    for (unsigned id = 0; id < lights; id++) {
        if (rows[id] == middle && columns[id] == middle) {
            return id;
        }
    }

    fputs("the grid has no middle light\n", stderr);
    exit(1);
}

/* The eight ways to turn a square over and around: swap the axes, then two
 * signs. Four rotations and four reflections is all a square grid has. */
static const int SYMMETRIES[8][3] = {
    {0, 1, 1}, {0, 1, -1}, {0, -1, 1}, {0, -1, -1},
    {1, 1, 1}, {1, 1, -1}, {1, -1, 1}, {1, -1, -1},
};

static void turn(const int *symmetry, int light, int *x, int *y)
{
    int row = rows[light];
    int column = columns[light];

    if (symmetry[0]) {
        *x = symmetry[1] * column;
        *y = symmetry[2] * row;
    } else {
        *x = symmetry[1] * row;
        *y = symmetry[2] * column;
    }
}

/* Where light `wanted` lands once lights 1, 2 and 3 sit on `anchors`.
 *
 * One anchor fixes where the grid sits, once the turn is chosen; the other two
 * are what choose the turn, because only one of the eight puts all three there. */
static void orient(int wanted, const int anchors[3][2], int *out_x, int *out_y)
{
    for (int i = 0; i < 8; i++) {
        const int *symmetry = SYMMETRIES[i];
        int x, y;

        turn(symmetry, 1, &x, &y);
        int shift_x = anchors[0][0] - x;
        int shift_y = anchors[0][1] - y;

        turn(symmetry, 2, &x, &y);
        if (x + shift_x != anchors[1][0] || y + shift_y != anchors[1][1]) {
            continue;
        }

        turn(symmetry, 3, &x, &y);
        if (x + shift_x != anchors[2][0] || y + shift_y != anchors[2][1]) {
            continue;
        }

        turn(symmetry, wanted, &x, &y);
        *out_x = x + shift_x;
        *out_y = y + shift_y;
        return;
    }

    fputs("no orientation puts lights 1, 2 and 3 where the puzzle says\n", stderr);
    exit(1);
}

/* Part 2: the coordinates of light 2026, once the grid is the right way up. */
static void part2(const char *input, size_t len, int *out_x, int *out_y)
{
    /* Light 1 at 47,30, light 2 at 29,59, light 3 at 56,35. */
    static const int ANCHORS[3][2] = {{47, 30}, {29, 59}, {56, 35}};

    build(input, len);
    orient(2026, ANCHORS, out_x, out_y);
}

/* Part 2's answer is a pair, and the timing loop needs one number to keep the
 * call alive. The bit pack is not an encoding anything else depends on: `report`
 * prints the pair and `--check` proves it. */
static unsigned long long part2_bench(const char *input, size_t len)
{
    int x, y;
    part2(input, len, &x, &y);

    return ((unsigned long long)(unsigned)x << 32) | (unsigned)y;
}

static double best_ns_per_solve(const char *input, size_t len,
                                unsigned long long (*solve)(const char *, size_t))
{
    double best = -1.0;

    for (int run = 0; run < BENCH_RUNS; run++) {
        struct timespec t0, t1;

        clock_gettime(CLOCK_MONOTONIC, &t0);
        for (int i = 0; i < BENCH_BATCH; i++) {
            sink = solve(input, len);
        }
        clock_gettime(CLOCK_MONOTONIC, &t1);

        double ns = (double)(t1.tv_sec - t0.tv_sec) * 1e9 +
                    (double)(t1.tv_nsec - t0.tv_nsec);
        ns /= BENCH_BATCH;

        if (best < 0.0 || ns < best) {
            best = ns;
        }
    }

    return best;
}

/* The worked example, and both of its answers: the middle light is 6, and with
 * light 1 at 11,20, light 2 at 10,22 and light 3 at 12,20, light 7 is at 12,22. */
static const char EXAMPLE[] = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

static int check(void)
{
    int failed = 0;

    unsigned long long middle = part1(EXAMPLE, strlen(EXAMPLE));
    if (middle != 6) {
        printf("part 1 example -> %llu (want 6)\n", middle);
        failed = 1;
    }

    static const int EXAMPLE_ANCHORS[3][2] = {{11, 20}, {10, 22}, {12, 20}};
    int x, y;

    build(EXAMPLE, strlen(EXAMPLE));
    orient(7, EXAMPLE_ANCHORS, &x, &y);
    if (x != 12 || y != 22) {
        printf("part 2 example -> %d,%d (want 12,22)\n", x, y);
        failed = 1;
    }

    puts(failed ? "WRONG" : "ok");
    return failed;
}

static void report(const char *input, size_t len)
{
    int x, y;

    unsigned long long middle = part1(input, len);
    part2(input, len, &x, &y);

    printf("day 06  part 1: %llu  part 2: %d,%d\n", middle, x, y);
}

int main(int argc, char **argv)
{
    if (argc > 1 && strcmp(argv[1], "--help") == 0) {
        fputs("usage: day06 [--check | --bench]\n", stdout);
        return 0;
    }

    if (argc > 1 && strcmp(argv[1], "--check") == 0) {
        return check();
    }

    FILE *handle = fopen("inputs/day06.txt", "rb");
    if (handle == NULL) {
        perror("inputs/day06.txt");
        return 1;
    }

    size_t len = fread(raw, 1, sizeof raw, handle);
    int failed = ferror(handle);
    fclose(handle);
    if (failed) {
        fputs("read error\n", stderr);
        return 1;
    }

    if (argc > 1 && strcmp(argv[1], "--bench") == 0) {
        printf("best %.0f ns per solve (part 1)\n",
               best_ns_per_solve(raw, len, part1));
        printf("best %.0f ns per solve (part 2)\n",
               best_ns_per_solve(raw, len, part2_bench));
        return 0;
    }

    report(raw, len);
    return 0;
}
