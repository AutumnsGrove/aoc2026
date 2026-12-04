/* Day 4 in C: the yardstick.
 *
 * Same rule as the other four implementations: the whole process, reading
 * inputs/day04.txt from the repository root, printing the same line as they do.
 * Same algorithm as the Rust version on purpose — part 1 walks the period of each
 * short barcode with a bitmask per residue class; part 2 glues the document into
 * one long barcode and rejects a period by the first *distance* that is a
 * multiple of it and carries two different known colors — so diffing this file
 * against rust/src/days/day04.rs shows the two languages.
 *
 * Things that are C here, and not Rust with different punctuation:
 *
 *   - Both scratch arrays are static, so the work is one `memset` of the bytes
 *     actually used and no allocator at all. Rust hands out a `Vec` per call.
 *   - The barcode is mapped once, in place, into a second static buffer: colors
 *     become their single bit, `?` becomes 0, newlines disappear. After that the
 *     hot loop compares bytes, and "unreadable" is simply "zero".
 *   - `best_ns_per_solve` batches solves, because clock_gettime on macOS ticks in
 *     whole microseconds and one part 1 solve is well under that. c/day02.c
 *     explains the sink that keeps clang from hoisting the call out of the timer.
 *
 * Build: cc -std=c11 -O3 -march=native -Wall -Wextra -o target/day04 c/day04.c
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define MAX_BYTES (1u << 20)

/* The file on disk: ASCII, newlines and all. */
static char raw[MAX_BYTES];
/* The barcode part 2 prints: one bit per color, zero for `?`, no newlines. */
static unsigned char barcode[MAX_BYTES];
/* memo[d]: 0 = distance not asked about yet, 1 = clean, 2 = conflicts. */
static unsigned char memo[MAX_BYTES + 1];

static volatile unsigned long long sink;

/* One bit per color, zero for `?` (or anything else unreadable). A 256-byte
 * table rather than a switch: the switch measured 199 us on part 1 and this
 * measured 112, because a switch on a byte is a chain of compares per call and a
 * table is one load. 256 bytes of .rodata is cheaper than the compares. */
static const unsigned char COLOR[256] = {
    ['r'] = 1u << 0,
    ['o'] = 1u << 1,
    ['y'] = 1u << 2,
    ['g'] = 1u << 3,
    ['b'] = 1u << 4,
    ['v'] = 1u << 5,
};

static inline unsigned char color(unsigned char c)
{
    return COLOR[c];
}

/* The fewest instructions that print one barcode. `masks` is scratch space of at
 * least `len` bytes, owned by the caller: one buffer for the whole list. */
static unsigned long long shortest(const char *line, size_t len, unsigned char *masks)
{
    for (size_t period = 1; period <= len; period++) {
        memset(masks, 0, period);

        size_t residue = 0;
        int fits = 1;

        for (size_t i = 0; i < len; i++) {
            unsigned char *class = &masks[residue];
            *class |= color((unsigned char)line[i]);

            /* More than one bit set means two colors claimed the same
             * instruction. `?` set no bit, so it never trips this. */
            if (*class & (unsigned char)(*class - 1)) {
                fits = 0;
                break;
            }

            if (++residue == period) {
                residue = 0;
            }
        }

        if (fits) {
            return period;
        }
    }

    /* Unreachable: period = len always fits. */
    return len;
}

static unsigned long long part1(const char *bytes, size_t len)
{
    size_t longest = 0;
    for (size_t i = 0, run = 0; i < len; i++) {
        if (bytes[i] == '\n') {
            if (run > longest) {
                longest = run;
            }
            run = 0;
        } else {
            run++;
        }
    }

    unsigned char *masks = calloc(longest ? longest : 1, 1);
    if (masks == NULL) {
        fputs("out of memory\n", stderr);
        exit(1);
    }

    unsigned long long total = 0;
    size_t start = 0;

    for (size_t i = 0; i <= len; i++) {
        if (i == len || bytes[i] == '\n') {
            if (i > start) {
                total += shortest(bytes + start, i - start, masks);
            }
            start = i + 1;
        }
    }

    free(masks);
    return total;
}

/* Is there a pair of known, different colors exactly `distance` apart? With the
 * barcode mapped to one bit per color, "known" is "not zero". */
static int conflicts(const unsigned char *bar, size_t len, size_t distance)
{
    size_t end = len - distance;

    for (size_t i = 0; i < end; i++) {
        unsigned char a = bar[i];
        unsigned char b = bar[i + distance];
        if (a != 0 && b != 0 && a != b) {
            return 1;
        }
    }

    return 0;
}

static unsigned long long part2(const char *bytes, size_t len)
{
    size_t n = 0;
    for (size_t i = 0; i < len; i++) {
        unsigned char c = (unsigned char)bytes[i];
        if (c != '\n' && c != '\r') {
            barcode[n++] = color(c);
        }
    }

    if (n == 0) {
        return 0;
    }

    /* Static, so a bench run starts from the previous run's memo. */
    memset(memo, 0, n + 1);

    for (size_t period = 1; period <= n; period++) {
        int fits = 1;

        /* Two positions share a residue class exactly when their distance is a
         * multiple of the period, so one conflicting multiple rules it out. */
        for (size_t multiple = period; multiple < n; multiple += period) {
            int bad;

            if (memo[multiple] == 0) {
                bad = conflicts(barcode, n, multiple);
                memo[multiple] = (unsigned char)(bad ? 2 : 1);
            } else {
                bad = memo[multiple] == 2;
            }

            if (bad) {
                fits = 0;
                break;
            }
        }

        if (fits) {
            return period;
        }
    }

    return n;
}

static void report(const char *bytes, size_t len)
{
    printf("day 04  part 1: %llu  part 2: %llu\n", part1(bytes, len), part2(bytes, len));
}

/* Part 2's worked example: the document with its stray newlines, glued back into
 * one barcode that the puzzle says needs 16 instructions. */
static const char *PART2_EXAMPLE =
    "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n"
    "????r?o\n??\n?????\n?r??v?r\n";

/* Part 1's worked example, and the total it is said to cost. */
static const char *PART1_EXAMPLE =
    "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";

static int check(void)
{
    int failed = 0;

    unsigned long long total = part1(PART1_EXAMPLE, strlen(PART1_EXAMPLE));
    if (total != 16) {
        printf("part 1 example -> %llu (want 16)\n", total);
        failed = 1;
    }

    unsigned long long joined = part2(PART2_EXAMPLE, strlen(PART2_EXAMPLE));
    if (joined != 16) {
        printf("part 2 example -> %llu (want 16)\n", joined);
        failed = 1;
    }

    puts(failed ? "WRONG" : "ok");
    return failed;
}

#define BENCH_RUNS  200
#define BENCH_BATCH 200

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

int main(int argc, char **argv)
{
    if (argc > 1 && strcmp(argv[1], "--help") == 0) {
        fputs("usage: day04 [--check | --bench]\n", stdout);
        return 0;
    }

    if (argc > 1 && strcmp(argv[1], "--check") == 0) {
        return check();
    }

    FILE *handle = fopen("inputs/day04.txt", "rb");
    if (handle == NULL) {
        perror("inputs/day04.txt");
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
               best_ns_per_solve(raw, len, part2));
        return 0;
    }

    report(raw, len);
    return 0;
}
