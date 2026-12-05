/* Day 5 in C: the yardstick.
 *
 * Same rule as the other four implementations: the whole process, reading
 * inputs/day05.txt from the repository root, printing the same line as they do.
 * Same algorithm as the Rust version on purpose — three rounds of breadth-first
 * search from 0 over the values, every button applied to every value in the round
 * before, the duplicates dropped at the end — so diffing this file against
 * rust/src/days/day05.rs shows the two languages.
 *
 * Things that are C here, and not Rust with different punctuation:
 *
 *   - A button is a tagged struct (`kind`, `a`, `b`), the plain C way to say "one
 *     of six things". Rust's `enum` carries the same payload with the tag, but
 *     the tag is the compiler's; here it is the first field, and `press` is one
 *     `switch` on it.
 *   - All three scratch buffers are `static`, so a solve touches no allocator at
 *     all: `calloc` per solve measured 7 435 ns and static buffers 4 465 ns.
 *   - Sorting is a written-out insertion sort, not `qsort`: the standard
 *     library's comparator is a function call per compare, which took the same
 *     solve from 3 040 ns to 4 465. The arrays are a few hundred values, which
 *     is exactly where insertion sort is the right answer anyway.
 *   - `best_ns_per_solve` batches solves: `clock_gettime(CLOCK_MONOTONIC)` on
 *     macOS ticks in whole microseconds and one solve here is a couple of them,
 *     so a single timed call would mostly measure rounding. c/day02.c explains
 *     the `volatile` sink that keeps clang from deleting the call.
 *
 * Build: cc -std=c11 -O3 -march=native -Wall -Wextra -o target/day05 c/day05.c
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define MAX_BYTES (1u << 20)
#define MAX_BUTTONS 64
#define PRESSES 3
/* One past the largest value the screen can show: four digits, so 0..9999. */
#define LIMIT 10000
/* Room for nine buttons: 1 + 9 + 81 + 729 values, with slack. */
#define MAX_VALUES 4096

/* The file on disk: ASCII, one line, brackets and spaces. */
static char raw[MAX_BYTES];

static volatile unsigned long long sink;

enum kind { APPEND, MULTIPLY, DIVIDE, REPLACE, OCTAL, BACKSPACE };

typedef struct {
    enum kind kind;
    unsigned long long a;
    unsigned long long b;
} Button;

/* Every `from` digit in `v` becomes a `to` digit: 101 with 1->8 is 808.
 *
 * Digits are peeled off the right with % 10 and rebuilt with `place`, so no
 * string is ever made and a leading zero simply falls off the front — which is
 * what the screen does too, since it never shows one. */
static unsigned long long replace_digit(unsigned long long v, unsigned from, unsigned to)
{
    unsigned long long old = v;
    unsigned long long new_value = 0;
    unsigned long long place = 1;

    for (;;) {
        unsigned digit = (unsigned)(old % 10);
        if (digit == from) {
            digit = to;
        }
        new_value += digit * place;

        place *= 10;
        old /= 10;
        if (old == 0) {
            return new_value;
        }
    }
}

/* The digits of `v`'s octal representation, read as decimal: 123 -> 173. */
static unsigned long long octal_digits(unsigned long long v)
{
    unsigned long long old = v;
    unsigned long long new_value = 0;
    unsigned long long place = 1;

    for (;;) {
        new_value += (old & 7) * place;

        place *= 10;
        old >>= 3;
        if (old == 0) {
            return new_value;
        }
    }
}

/* The number the screen shows after one press. */
static unsigned long long press(Button btn, unsigned long long v)
{
    switch (btn.kind) {
    case APPEND:
        /* A lone 0 is replaced rather than added to: no leading zeros. */
        return v == 0 ? btn.a : v * 10 + btn.a;
    case MULTIPLY:
        return v * btn.a;
    case DIVIDE:
        return v / btn.a;
    case REPLACE:
        return replace_digit(v, (unsigned)btn.a, (unsigned)btn.b);
    case OCTAL:
        return octal_digits(v);
    case BACKSPACE:
        /* 0 / 10 is 0, so "one digit or none" needs no special case. */
        return v / 10;
    }
    return v;
}

/* A run of ASCII digits as a number. `[*11]` really does mean eleven. */
static unsigned long long number(const char *digits, size_t len)
{
    unsigned long long value = 0;
    for (size_t i = 0; i < len; i++) {
        value = value * 10 + (unsigned long long)(digits[i] - '0');
    }
    return value;
}

/* The four bytes or so between a pair of brackets, as a Button. */
static Button read_button(const char *body, size_t len)
{
    Button btn = {APPEND, 0, 0};

    if (len == 3 && memcmp(body, "oct", 3) == 0) {
        btn.kind = OCTAL;
        return btn;
    }
    if (len == 4 && memcmp(body, "bksp", 4) == 0) {
        btn.kind = BACKSPACE;
        return btn;
    }
    if (len == 0) {
        /* A truncated paste: a `[` with no `]`. Treated as a no-op button. */
        btn.kind = BACKSPACE;
        return btn;
    }

    if (body[0] == '*') {
        btn.kind = MULTIPLY;
        btn.a = number(body + 1, len - 1);
        return btn;
    }
    if (body[0] == '/') {
        btn.kind = DIVIDE;
        btn.a = number(body + 1, len - 1);
        return btn;
    }

    for (size_t i = 0; i + 2 < len; i++) {
        if (body[i] == '-' && body[i + 1] == '>') {
            btn.kind = REPLACE;
            btn.a = (unsigned)(body[0] - '0');
            btn.b = (unsigned)(body[i + 2] - '0');
            return btn;
        }
    }

    btn.kind = APPEND;
    btn.a = (unsigned)(body[0] - '0');
    return btn;
}

/* `[5] [*7] [1->9] [oct] ...`: find a `[`, find its `]`, read what is between.
 * Anything outside a bracket — a space, a newline from a wrapped paste, a stray
 * CR — is skipped by the same loop, so nothing is ever trimmed. */
static int parse(const char *input, size_t len, Button *buttons)
{
    int count = 0;

    for (size_t i = 0; i < len && count < MAX_BUTTONS; i++) {
        if (input[i] != '[') {
            continue;
        }

        size_t start = i + 1;
        size_t end = start;
        while (end < len && input[end] != ']') {
            end++;
        }

        buttons[count++] = read_button(input + start, end - start);
        i = end;
    }

    return count;
}

/* Insertion sort: n is a few hundred at worst, and a comparator behind a
 * function pointer (qsort) cost more than the compares themselves. */
static void insertion_sort(unsigned long long *values, size_t n)
{
    for (size_t i = 1; i < n; i++) {
        unsigned long long value = values[i];
        size_t j = i;
        while (j > 0 && values[j - 1] > value) {
            values[j] = values[j - 1];
            j--;
        }
        values[j] = value;
    }
}

/* Every distinct value the screen can show in at most PRESSES presses, sorted
 * ascending. Returns the array and writes its length to `count_out`; the caller
 * owns it.
 *
 * The buffers are static and sized from the largest input worth supporting: nine
 * buttons name under a thousand values in three presses, and `MAX_VALUES` is
 * several times that. Rust grows two `Vec`s instead, because `push` is the
 * language's habit; a static buffer is the C one. */
static unsigned long long *reachable(const char *input, size_t len, size_t *count_out)
{
    Button buttons[MAX_BUTTONS];
    int nbuttons = parse(input, len, buttons);

    static unsigned long long buffers[3][MAX_VALUES];
    unsigned long long *out = buffers[0];
    unsigned long long *frontier = buffers[1];
    unsigned long long *next = buffers[2];

    size_t total = 1; /* 0, the screen before any press */
    size_t level = 1;
    out[0] = 0;
    frontier[0] = 0;

    for (int round = 0; round < PRESSES; round++) {
        if (level * (size_t)nbuttons > MAX_VALUES) {
            fputs("too many buttons for this day\n", stderr);
            exit(1);
        }

        size_t made = 0;
        for (size_t v = 0; v < level; v++) {
            for (int b = 0; b < nbuttons; b++, made++) {
                next[made] = press(buttons[b], frontier[v]);
            }
        }

        insertion_sort(next, made);

        size_t kept = 0;
        for (size_t i = 0; i < made; i++) {
            if (i == 0 || next[i] != next[i - 1]) {
                next[kept++] = next[i];
            }
        }

        /* Rounds are not filtered against earlier rounds: a value reached in
         * round 1 may be explored again in round 2, which only ever produces
         * values that three presses reach anyway. One dedup at the end is
         * simpler than keeping a sorted set in step by hand. */
        memcpy(out + total, next, kept * sizeof *next);
        total += kept;
        level = kept;

        unsigned long long *swap = frontier;
        frontier = next;
        next = swap;
    }

    insertion_sort(out, total);

    size_t distinct = 0;
    for (size_t i = 0; i < total; i++) {
        if (distinct == 0 || out[i] != out[distinct - 1]) {
            out[distinct++] = out[i];
        }
    }

    *count_out = distinct;
    return out;
}

static unsigned long long sum_reachable(const char *input, size_t len)
{
    size_t count = 0;
    unsigned long long *values = reachable(input, len, &count);

    unsigned long long sum = 0;
    for (size_t i = 0; i < count; i++) {
        sum += values[i];
    }

    return sum;
}

/* Part 2: press until nothing new turns up.
 *
 * The screen can show 10 000 values, so "any number of presses" is a finite walk
 * over 10 000 nodes and a flag per node answers "seen this?" without hashing.
 * The queue is a static array too, so a solve allocates nothing — the same reason
 * part 1's buffers are static, and here it also means the 10 000 bytes of flags
 * cost one `memset` instead of a `calloc` per bench run.
 *
 * A button that would push past four digits does nothing, which is a step back to
 * the value we are standing on and so is already seen; dropping it here loses no
 * value and keeps the walk inside its 10 000 states. */
static unsigned long long sum_all(const char *input, size_t len)
{
    Button buttons[MAX_BUTTONS];
    int nbuttons = parse(input, len, buttons);

    static unsigned char seen[LIMIT];
    static unsigned long long queue[LIMIT];
    memset(seen, 0, sizeof seen);

    size_t head = 0;
    size_t tail = 0;
    unsigned long long total = 0;

    queue[tail++] = 0;
    seen[0] = 1;

    while (head < tail) {
        unsigned long long value = queue[head++];
        total += value;

        for (int b = 0; b < nbuttons; b++) {
            unsigned long long next = press(buttons[b], value);
            if (next < LIMIT && !seen[next]) {
                seen[next] = 1;
                queue[tail++] = next;
            }
        }
    }

    return total;
}

static void report(const char *input, size_t len)
{
    printf("day 05  part 1: %llu  part 2: %llu\n",
           sum_reachable(input, len), sum_all(input, len));
}

/* Part 1's worked example: those buttons, and the 4268 they sum to. */
static const char *EXAMPLE = "[9] [*9] [/2] [1->9] [oct] [bksp]";

/* The twenty-two distinct values the example is said to reach, for a check that
 * would notice a missing number and an extra one cancelling out in the sum. */
static const unsigned long long EXAMPLE_VALUES[] = {
    0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891, 999,
};

static int check(void)
{
    int failed = 0;

    size_t count = 0;
    unsigned long long *values = reachable(EXAMPLE, strlen(EXAMPLE), &count);

    unsigned long long sum = 0;
    for (size_t i = 0; i < count; i++) {
        sum += values[i];
    }

    if (sum != 4268) {
        printf("part 1 example sums to %llu (want 4268)\n", sum);
        failed = 1;
    }

    /* The sum alone does not prove the set: a missing value and an extra one
     * can cancel out, and the values cannot cancel out one at a time. */
    const size_t wanted = sizeof EXAMPLE_VALUES / sizeof EXAMPLE_VALUES[0];
    if (count != wanted) {
        printf("part 1 example reaches %zu values (want %zu)\n", count, wanted);
        failed = 1;
    }
    for (size_t i = 0; i < wanted && i < count; i++) {
        if (values[i] != EXAMPLE_VALUES[i]) {
            printf("value %zu is %llu (want %llu)\n", i, values[i], EXAMPLE_VALUES[i]);
            failed = 1;
            break;
        }
    }

    /* Part 2's example is the same six buttons searched to exhaustion: the
     * puzzle says those values sum to 35 332 647. */
    unsigned long long all = sum_all(EXAMPLE, strlen(EXAMPLE));
    if (all != 35332647) {
        printf("part 2 example -> %llu (want 35332647)\n", all);
        failed = 1;
    }

    puts(failed ? "WRONG" : "ok");
    return failed;
}

#define BENCH_RUNS 200
#define BENCH_BATCH 200

static double best_ns_per_solve(const char *input, size_t len,
                                unsigned long long (*solve)(const char *, size_t),
                                unsigned long long expected)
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

    if (sink != expected) {
        /* Not a proof of anything, just proof the optimiser left the call where
         * it was written. */
        fputs("unexpected answer\n", stderr);
        exit(1);
    }

    return best;
}

int main(int argc, char **argv)
{
    if (argc > 1 && strcmp(argv[1], "--help") == 0) {
        fputs("usage: day05 [--check | --bench]\n", stdout);
        return 0;
    }

    if (argc > 1 && strcmp(argv[1], "--check") == 0) {
        return check();
    }

    FILE *handle = fopen("inputs/day05.txt", "rb");
    if (handle == NULL) {
        perror("inputs/day05.txt");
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
               best_ns_per_solve(raw, len, sum_reachable, 26904));
        printf("best %.0f ns per solve (part 2)\n",
               best_ns_per_solve(raw, len, sum_all, 43594368));
        return 0;
    }

    report(raw, len);
    return 0;
}
