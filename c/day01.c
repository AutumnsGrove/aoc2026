/* Day 1 in C: the yardstick.
 *
 * Same rule as the Rust version — the whole process, reading inputs/day01.txt
 * from the repository root — because a comparison that quietly excludes file
 * I/O or start-up compares nothing. Same output format too, for the same reason.
 *
 * Counted, not sorted. The IDs are small integers, so an array of counts indexed
 * by ID is one pass with no comparisons at all, where the Rust version sorts a
 * vector first. The array lives in BSS: 4 MB of zero pages that cost nothing
 * until an ID actually lands on them.
 *
 * Both parts come out of the same frequency table, read from opposite ends.
 *
 * Build: cc -std=c11 -O3 -march=native -Wall -Wextra -o target/day01 c/day01.c
 */

#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define MAX_ID    (1u << 20)
#define MAX_BYTES (8u << 20)

static unsigned counts[MAX_ID];
static unsigned max_seen;

/* Only the range that was actually used needs clearing, so a fresh process
 * clears four bytes rather than four megabytes. Clearing all of it would cost
 * more than the puzzle does and would be charged to the measurement. */
static void reset_counts(void)
{
    memset(counts, 0, (size_t)(max_seen + 1) * sizeof *counts);
    max_seen = 0;
}

static inline void count_one(unsigned id)
{
    if (id >= MAX_ID) {
        fprintf(stderr, "id %u does not fit in this file's table (%u)\n", id, MAX_ID);
        exit(1);
    }
    counts[id]++;
    if (id > max_seen) {
        max_seen = id;
    }
}

static void fill_counts(const char *bytes, size_t len)
{
    unsigned id = 0;
    int in_digits = 0;

    for (size_t i = 0; i < len; i++) {
        unsigned char c = (unsigned char)bytes[i];
        if (c >= '0' && c <= '9') {
            id = id * 10 + (unsigned)(c - '0');
            in_digits = 1;
        } else if (in_digits) {
            count_one(id);
            id = 0;
            in_digits = 0;
        }
    }
    if (in_digits) {
        count_one(id);
    }
}

/* Multiply the three most (or least) common IDs.
 *
 * Same tie-break as the Rust version: a candidate must strictly beat the worst
 * of the three, so equal counts keep the ID seen first, and the scan runs in
 * ascending ID order. On this input there is no tie at either boundary, which is
 * what makes both answers well-defined at all. */
static unsigned long long multiply_extremes(const char *bytes, size_t len, int lowest)
{
    fill_counts(bytes, len);

    unsigned long long picked_id[3] = {0, 0, 0};
    unsigned picked_count[3] = {
        lowest ? UINT_MAX : 0,
        lowest ? UINT_MAX : 0,
        lowest ? UINT_MAX : 0,
    };

    for (unsigned i = 0; i <= max_seen; i++) {
        unsigned c = counts[i];
        if (c == 0) {
            continue;
        }
        if (lowest ? c >= picked_count[2] : c <= picked_count[2]) {
            continue;
        }

        unsigned slot;
        if (lowest) {
            slot = c < picked_count[0] ? 0 : c < picked_count[1] ? 1 : 2;
        } else {
            slot = c > picked_count[0] ? 0 : c > picked_count[1] ? 1 : 2;
        }

        for (unsigned k = 2; k > slot; k--) {
            picked_id[k] = picked_id[k - 1];
            picked_count[k] = picked_count[k - 1];
        }
        picked_id[slot] = i;
        picked_count[slot] = c;
    }

    reset_counts();
    return picked_id[0] * picked_id[1] * picked_id[2];
}

static void report(const char *bytes, size_t len)
{
    printf("day 01  part 1: %llu  part 2: %llu\n",
           multiply_extremes(bytes, len, 0),
           multiply_extremes(bytes, len, 1));
}

static double solve_once_ns(const char *bytes, size_t len, int lowest)
{
    struct timespec t0, t1;
    clock_gettime(CLOCK_MONOTONIC, &t0);
    unsigned long long answer = multiply_extremes(bytes, len, lowest);
    clock_gettime(CLOCK_MONOTONIC, &t1);

    if (answer == 0) {
        fputs("impossible answer\n", stderr);
        exit(1);
    }
    return (double)(t1.tv_sec - t0.tv_sec) * 1e9 + (double)(t1.tv_nsec - t0.tv_nsec);
}

static int check(void)
{
    static const char example[] =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";
    size_t len = sizeof example - 1;

    unsigned long long most = multiply_extremes(example, len, 0);
    unsigned long long least = multiply_extremes(example, len, 1);
    unsigned long long want_most = 76ull * 57 * 43;
    unsigned long long want_least = 45ull * 78 * 55;

    printf("%llu %llu %s\n", most, least,
           (most == want_most && least == want_least) ? "ok" : "WRONG");
    return (most == want_most && least == want_least) ? 0 : 1;
}

int main(int argc, char **argv)
{
    if (argc > 1 && strcmp(argv[1], "--help") == 0) {
        fputs("usage: day01 [--check | --bench]\n", stdout);
        return 0;
    }

    if (argc > 1 && strcmp(argv[1], "--check") == 0) {
        return check();
    }

    static char buf[MAX_BYTES];
    FILE *handle = fopen("inputs/day01.txt", "rb");
    if (handle == NULL) {
        perror("inputs/day01.txt");
        return 1;
    }

    size_t len = fread(buf, 1, sizeof buf, handle);
    int failed = ferror(handle);
    fclose(handle);
    if (failed) {
        fputs("read error\n", stderr);
        return 1;
    }

    /* The in-process format, so the algorithm can be compared with Rust's and
     * Python's without a process start-up in the way. */
    if (argc > 1 && strcmp(argv[1], "--bench") == 0) {
        for (int part = 0; part < 2; part++) {
            double best = -1.0;
            for (int run = 0; run < 200; run++) {
                double ns = solve_once_ns(buf, len, part);
                if (best < 0.0 || ns < best) {
                    best = ns;
                }
            }
            printf("best %.0f ns per solve (part %d)\n", best, part + 1);
        }
        return 0;
    }

    report(buf, len);
    return 0;
}
