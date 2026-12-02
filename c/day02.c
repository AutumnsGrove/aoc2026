/* Day 2 in C: the waypoint robot.
 *
 * Same rule as the Rust version — the whole process, reading inputs/day02.txt
 * from the repository root, printing the same line — because a comparison that
 * quietly excludes file I/O or start-up compares nothing.
 *
 * Both lookups are tables, which is the C point: `color[byte]` is one load and
 * `dist[from][to]` is one more, so the whole program is a loop with no branch on
 * the input at all. The colour table is a BYTE table, not a bit of cleverness:
 * 256 entries of BSS, filled once in main, and every byte that is not a colour
 * maps to 6 so newlines fall out without a test.
 *
 * Part 2 counts the letters first, then spends them greedily: from a waypoint of
 * colour `at` the longest hop belongs to `at` itself (6), then `at-1` (5), then
 * `at-2` (4). No sorting, no search — six counters and one backwards walk.
 *
 * Build: cc -std=c11 -O3 -march=native -Wall -Wextra -o target/day02 c/day02.c
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define MAX_BYTES (1u << 20)
#define NOT_A_COLOUR 6u

/* Colour index of each byte, 0..5 for roygbv and 6 for everything else. */
static unsigned char color[256];

/* dist[from][to]: steps forward to the next waypoint of colour `to`. Zero steps
 * means a full lap of six — a colour is always six ahead of itself. Each row is
 * the previous one rotated, which is the (to - from) mod 6 rule written out. */
static const unsigned char dist[6][6] = {
    {6, 1, 2, 3, 4, 5},
    {5, 6, 1, 2, 3, 4},
    {4, 5, 6, 1, 2, 3},
    {3, 4, 5, 6, 1, 2},
    {2, 3, 4, 5, 6, 1},
    {1, 2, 3, 4, 5, 6},
};

static void init_color(void)
{
    memset(color, NOT_A_COLOUR, sizeof color);
    color['r'] = 0;
    color['o'] = 1;
    color['y'] = 2;
    color['g'] = 3;
    color['b'] = 4;
    color['v'] = 5;
}

/* One pass: the robot starts on red, and every hop's distance depends only on
 * the colour it is leaving and the colour it wants. */
static unsigned long long total_distance(const char *bytes, size_t len)
{
    unsigned long long total = 0;
    unsigned at = 0; /* red */

    for (size_t i = 0; i < len; i++) {
        unsigned to = color[(unsigned char)bytes[i]];
        if (to == NOT_A_COLOUR) {
            continue;
        }
        total += dist[at][to];
        at = to;
    }

    return total;
}

/* Part 2: spend every letter, always taking the colour that moves furthest.
 *
 * From a waypoint of colour `at` the longest hop belongs to `at` itself (6), then
 * `at-1` (5), then `at-2` (4) — so the choice is a backwards walk over six
 * counters in L1, stopping at the first that is not zero. `letters` hops exist,
 * so it always stops. */
static unsigned long long greedy_distance(const char *bytes, size_t len)
{
    unsigned counts[6] = {0};
    size_t letters = 0;

    for (size_t i = 0; i < len; i++) {
        unsigned c = color[(unsigned char)bytes[i]];
        if (c != NOT_A_COLOUR) {
            counts[c]++;
            letters++;
        }
    }

    unsigned long long total = 0;
    unsigned at = 0;

    for (size_t hop = 0; hop < letters; hop++) {
        unsigned step = 0;
        while (counts[(at + 6 - step) % 6] == 0) {
            step++;
        }

        unsigned to = (at + 6 - step) % 6;
        counts[to]--;
        total += dist[at][to];
        at = to;
    }

    return total;
}

/* The answer lands in a volatile sink, and that is not superstition: without it
 * clang proves the call is loop-invariant, hoists the whole sum out of the bench
 * loop in main, and reports 0 ns for work it never did. Day 1's C function gets
 * away without this because it writes to a global counting array, so it cannot be
 * hoisted; a function that only reads needs a sink to stay in the timer. */
static volatile unsigned long long sink;

#define BENCH_RUNS  200 /* measurements; the fastest one wins */
#define BENCH_BATCH 200 /* solves inside one measurement */

/* clock_gettime(CLOCK_MONOTONIC) ticks in whole microseconds on macOS, which is
 * coarser than this puzzle: one solve is about half a microsecond, so timing a
 * single solve reads 0 ns more often than not, and `best of 200` would then be
 * 0. Time BENCH_BATCH solves per measurement and divide — the clock only has to
 * resolve the batch, and the batch is a hundred microseconds. */
static double best_ns_per_solve(const char *bytes, size_t len,
                                unsigned long long (*solve)(const char *, size_t))
{
    double best = -1.0;

    for (int run = 0; run < BENCH_RUNS; run++) {
        struct timespec t0, t1;
        clock_gettime(CLOCK_MONOTONIC, &t0);
        for (int i = 0; i < BENCH_BATCH; i++) {
            sink = solve(bytes, len);
        }
        clock_gettime(CLOCK_MONOTONIC, &t1);

        double ns = (double)(t1.tv_sec - t0.tv_sec) * 1e9 +
                    (double)(t1.tv_nsec - t0.tv_nsec);
        ns /= BENCH_BATCH;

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
    /* The worked examples from the puzzle text, both parts: program, part 1
     * distance as given, part 2 distance after rearranging. Program order is
     * the one the puzzle gives them in. */
    static const struct {
        const char *program;
        unsigned long long given;
        unsigned long long rearranged;
    } examples[] = {
        {"roygbv", 11, 31},
        {"vbgyor", 30, 31},
        {"vvvvvv", 35, 35},
        {"obbvb", 16, 25},
        {"rybryb", 16, 32},
        {"vrvbvg", 21, 33},
        {"groovyyoyo", 37, 55},
        {"roygbvroygbvroygbv", 23, 103},
    };

    int failed = 0;
    for (size_t i = 0; i < sizeof examples / sizeof examples[0]; i++) {
        size_t len = strlen(examples[i].program);
        unsigned long long given = total_distance(examples[i].program, len);
        unsigned long long rearranged = greedy_distance(examples[i].program, len);
        if (given != examples[i].given || rearranged != examples[i].rearranged) {
            printf("%s -> %llu/%llu (want %llu/%llu)\n", examples[i].program,
                   given, rearranged, examples[i].given, examples[i].rearranged);
            failed = 1;
        }
    }

    puts(failed ? "WRONG" : "ok");
    return failed;
}

int main(int argc, char **argv)
{
    init_color();

    if (argc > 1 && strcmp(argv[1], "--help") == 0) {
        fputs("usage: day02 [--check | --bench]\n", stdout);
        return 0;
    }

    if (argc > 1 && strcmp(argv[1], "--check") == 0) {
        return check();
    }

    static char buf[MAX_BYTES];
    FILE *handle = fopen("inputs/day02.txt", "rb");
    if (handle == NULL) {
        perror("inputs/day02.txt");
        return 1;
    }

    size_t len = fread(buf, 1, sizeof buf, handle);
    int failed = ferror(handle);
    fclose(handle);
    if (failed) {
        fputs("read error\n", stderr);
        return 1;
    }

    /* Same in-process format as the other four, so the algorithm can be compared
     * without a process start-up in the way. */
    if (argc > 1 && strcmp(argv[1], "--bench") == 0) {
        printf("best %.0f ns per solve (part 1)\n",
               best_ns_per_solve(buf, len, total_distance));
        printf("best %.0f ns per solve (part 2)\n",
               best_ns_per_solve(buf, len, greedy_distance));
        return 0;
    }

    printf("day 02  part 1: %llu  part 2: %llu\n", total_distance(buf, len),
           greedy_distance(buf, len));
    return 0;
}
