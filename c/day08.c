/* Day 8 in C: the yardstick.
 *
 * Same rule as the other four implementations: the whole process, reading
 * inputs/day08.txt from the repository root, printing the same line as they do.
 * Same algorithms as the Rust version, part 1 building the string and part 2
 * jumping over it, so diffing this file against rust/src/days/day08.rs shows the
 * two languages.
 *
 * Things that are C here, and not Rust with different punctuation:
 *
 *   - The three parameters are one `sscanf` call. The format is a name, a colon
 *     and a value, whitespace in the format matches whitespace in the input
 *     (newlines included), so this reads the whole file in one statement where
 *     Rust hand-writes a key/value scanner. It is brittle in the way C is
 *     allowed to be: it only accepts this file's three lines in this order.
 *   - The integer square root is Newton's method in eight lines, not `sqrt` from
 *     libm: no -lm to add to the Makefile, and no question about what a double
 *     does at 10^14. `steps_for` then walks the last step either way.
 *   - Part 1's string is a static buffer the OS hands over zeroed, so a solve
 *     allocates nothing; part 2 never touches it.
 *   - `best_ns_per_solve` batches solves and writes into a `volatile` sink:
 *     `clock_gettime(CLOCK_MONOTONIC)` on macOS ticks in whole microseconds, and
 *     clang deletes a solve whose result nobody keeps. c/day02.c explains both.
 *
 * Build: cc -std=c11 -O3 -march=native -Wall -Wextra -o target/day08 c/day08.c
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

/* The input is three lines; part 1's string is 1 629 letters for it. Both fit
 * here with room to spare, and `part1` refuses to overrun rather than truncate. */
#define MAX_BYTES (1u << 16)
#define MAX_LENGTH 64

#define BENCH_RUNS 20
#define BENCH_BATCH 1000

/* Part 2's shift: the warden's new protocol adds a hundred trillion. */
#define LATER 100000000000000ull

/* The input, and the buffer part 1 grows into. */
static char raw[MAX_BYTES + 1];
static char text[MAX_BYTES + 1];

static volatile unsigned long long sink;

struct parameters {
    char seed[MAX_LENGTH + 1];
    size_t seed_len;
    unsigned long long start;
    unsigned long long length;
};

static struct parameters read_parameters(const char *input)
{
    struct parameters p;

    memset(&p, 0, sizeof p);
    if (sscanf(input, "Seed: %64s Password start: %llu Password length: %llu",
               p.seed, &p.start, &p.length) != 3) {
        fputs("cannot read the three parameters\n", stderr);
        exit(1);
    }
    p.seed_len = strlen(p.seed);
    if (p.seed_len == 0 || p.length == 0 || p.length > MAX_LENGTH) {
        fputs("the password does not fit this file's buffers\n", stderr);
        exit(1);
    }

    return p;
}

/* The length after `steps` steps: the seed plus the triangle number 1+2+…+steps.
 * That closed form is the whole reason part 2 does not build the string. */
static unsigned long long length_after(size_t seed, unsigned long long steps)
{
    return seed + steps * (steps + 1) / 2;
}

/* Integer square root by Newton's method: exact, and no libm. The starting guess
 * is what makes it cheap — from `n` itself the loop halves its way down and takes
 * forty-seven steps at 10^14; from the power of two just above the root, Newton's
 * doubling of correct digits finishes in five. */
static unsigned long long isqrt(unsigned long long n)
{
    if (n == 0) {
        return 0;
    }

    unsigned long long bits = 0;
    for (unsigned long long rest = n; rest != 0; rest >>= 1) {
        bits++;
    }

    unsigned long long x = 1ull << ((bits + 1) / 2);
    for (;;) {
        unsigned long long y = (x + n / x) / 2;

        if (y >= x) {
            return x;
        }
        x = y;
    }
}

/* The fewest steps after which the string holds `needed` letters. Inverting the
 * triangle number is a square root; the two loops walk `isqrt`'s last step. */
static unsigned long long steps_for(size_t seed, unsigned long long needed)
{
    if (needed <= seed) {
        return 0;
    }

    unsigned long long steps = isqrt(2 * (needed - seed));

    while (length_after(seed, steps) < needed) {
        steps++;
    }
    while (steps > 0 && length_after(seed, steps - 1) >= needed) {
        steps--;
    }

    return steps;
}

/* Part 1: the seed grown until it holds `needed` letters.
 *
 * Step N copies the N letters at positions N..2N-1 in reverse onto the end. The
 * window is always behind `made`, so reading and writing the same buffer cannot
 * overlap. */
static void grow(const char *seed, size_t seed_len, unsigned long long needed)
{
    memcpy(text, seed, seed_len);
    size_t made = seed_len;

    for (size_t step = 1; made < needed; step++) {
        size_t last = 2 * step - 2;

        for (size_t offset = 0; offset < step; offset++) {
            text[made + offset] = text[last - offset];
        }

        made += step;
    }

    text[made] = '\0';
}

/* The letter at index `at` (from 0) without building the string: find the step
 * whose block holds it, map the index through that step's reversal
 * (`2k-2-offset`), and ask again of the shorter string.
 *
 * A letter that lands in the newest block arrives below index `2k`, and `2k`
 * letters need only about `2*sqrt(k)` steps — so the loop divides the step count
 * down 14 000 000 → 7 500 → 175 → 26 → 10 → 6 → 4 → 2 → 1 instead of walking it. */
static char letter_at(const char *seed, size_t seed_len, unsigned long long at)
{
    unsigned long long steps = steps_for(seed_len, at + 1);

    for (;;) {
        if (steps == 0) {
            return seed[at];
        }

        unsigned long long before = length_after(seed_len, steps - 1);
        if (at < before) {
            /* Older than this block: jump to the first string that holds it
             * rather than stepping down one at a time. */
            steps = steps_for(seed_len, at + 1);
            continue;
        }

        at = 2 * steps - 2 - (at - before);
        steps--;
    }
}

/* Part 1's password, into `out`: `length` letters from `start`. */
static void part1(const char *input, char *out)
{
    struct parameters p = read_parameters(input);
    unsigned long long last = p.start + p.length - 1;

    if (last > MAX_BYTES) {
        fputs("day 8 input is longer than this file's buffers\n", stderr);
        exit(1);
    }

    grow(p.seed, p.seed_len, last);
    memcpy(out, text + p.start - 1, (size_t)p.length);
    out[p.length] = '\0';
}

/* Part 2's password: the same letters, a hundred trillion later. */
static void part2(const char *input, char *out)
{
    struct parameters p = read_parameters(input);
    unsigned long long first = p.start - 1 + LATER;

    for (unsigned long long offset = 0; offset < p.length; offset++) {
        out[offset] = letter_at(p.seed, p.seed_len, first + offset);
    }

    out[p.length] = '\0';
}

/* One number to keep a benched call alive, and a string to hash it from. */
static unsigned long long hash(const char *answer)
{
    unsigned long long h = 1469598103934665603ull;

    for (; *answer; answer++) {
        h = (h ^ (unsigned char)*answer) * 1099511628211ull;
    }

    return h;
}

static unsigned long long part1_bench(const char *input)
{
    char answer[MAX_LENGTH + 1];

    part1(input, answer);
    return hash(answer);
}

static unsigned long long part2_bench(const char *input)
{
    char answer[MAX_LENGTH + 1];

    part2(input, answer);
    return hash(answer);
}

static double best_ns_per_solve(const char *input, int batch,
                                unsigned long long (*solve)(const char *))
{
    double best = -1.0;

    for (int run = 0; run < BENCH_RUNS; run++) {
        struct timespec t0, t1;

        clock_gettime(CLOCK_MONOTONIC, &t0);
        for (int i = 0; i < batch; i++) {
            sink = solve(input);
        }
        clock_gettime(CLOCK_MONOTONIC, &t1);

        double ns = (double)(t1.tv_sec - t0.tv_sec) * 1e9 +
                    (double)(t1.tv_nsec - t0.tv_nsec);
        ns /= batch;

        if (best < 0.0 || ns < best) {
            best = ns;
        }
    }

    return best;
}

/* The worked example: `dceacbed`, and `edebcaac` once the start moves a hundred
 * trillion letters out. Both come from the puzzle, which is what makes them
 * ground truth rather than this file checking itself. */
static const char EXAMPLE[] = "Seed: abcde\n"
                              "Password start: 60\n"
                              "Password length: 8\n";

static int check(void)
{
    char answer[MAX_LENGTH + 1];
    int failed = 0;

    part1(EXAMPLE, answer);
    if (strcmp(answer, "dceacbed") != 0) {
        printf("part 1 example -> %s (want dceacbed)\n", answer);
        failed = 1;
    }

    part2(EXAMPLE, answer);
    if (strcmp(answer, "edebcaac") != 0) {
        printf("part 2 example -> %s (want edebcaac)\n", answer);
        failed = 1;
    }

    /* The jump against the string it jumps over: 60 steps of the example seed is
     * 1 835 letters, every one of which `letter_at` has to place correctly. */
    struct parameters p = read_parameters(EXAMPLE);
    grow(p.seed, p.seed_len, length_after(p.seed_len, 60));

    for (size_t at = 0; text[at] != '\0'; at++) {
        if (letter_at(p.seed, p.seed_len, at) != text[at]) {
            printf("letter %zu -> %c (want %c)\n", at,
                   letter_at(p.seed, p.seed_len, at), text[at]);
            failed = 1;
            break;
        }
    }

    puts(failed ? "WRONG" : "ok");
    return failed;
}

int main(int argc, char **argv)
{
    if (argc > 1 && strcmp(argv[1], "--help") == 0) {
        fputs("usage: day08 [--check | --bench]\n", stdout);
        return 0;
    }

    if (argc > 1 && strcmp(argv[1], "--check") == 0) {
        return check();
    }

    FILE *handle = fopen("inputs/day08.txt", "rb");
    if (handle == NULL) {
        perror("inputs/day08.txt");
        return 1;
    }

    size_t len = fread(raw, 1, MAX_BYTES, handle);
    int failed = ferror(handle);
    fclose(handle);
    if (failed) {
        fputs("read error\n", stderr);
        return 1;
    }
    raw[len] = '\0';

    if (argc > 1 && strcmp(argv[1], "--bench") == 0) {
        /* Both parts are well under a microsecond, so both are batched: the clock
         * ticks in whole microseconds and would otherwise report part 2 as 0 ns. */
        printf("best %.1f ns per solve (part 1)\n", best_ns_per_solve(raw, BENCH_BATCH, part1_bench));
        printf("best %.1f ns per solve (part 2)\n", best_ns_per_solve(raw, BENCH_BATCH, part2_bench));
        return 0;
    }

    char first[MAX_LENGTH + 1], second[MAX_LENGTH + 1];
    part1(raw, first);
    part2(raw, second);
    printf("day 08  part 1: %s  part 2: %s\n", first, second);
    return 0;
}
