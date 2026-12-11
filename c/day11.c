/* Day 11 in C: one register, one pass, and one inversion.
 *
 * Same rule as the other four implementations: the whole process, reading
 * inputs/day11.txt from the repository root, printing the same line as they do.
 *
 * Part 1 is straight-line code: no branches in the program, so "running" it is
 * one walk over an array and the day's yardstick is really about the parser.
 *
 * Part 2 inverts the program: every starting value that ends at 2026. Brute
 * force is out (the answers run to +-10^14), so the set of values that still
 * reach 2026 is carried backwards as a list of intervals. One instruction turns
 * an interval into at most two — the values where it ran, inverted, and the
 * values where it skipped, untouched — and merging touching intervals after each
 * step keeps the list at a few hundred thousand entries instead of 2^84.
 *
 * The parse never writes to the input buffer: it copies each line into a small
 * local `char` array, so the same bytes can be parsed again by `--bench` and by
 * part 2.
 *
 * Build: cc -std=c11 -O3 -march=native -Wall -Wextra -o target/day11 c/day11.c
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define MAX_BYTES (1u << 20)
#define MAX_INSNS 4096u
#define MAX_LINE  160u

/* The two things an instruction can do to the accumulator. */
enum { OP_ADD, OP_SUB };

/* When it is allowed to run. `COND_ALWAYS` is the common case. */
enum { COND_ALWAYS, COND_LESS, COND_GREATER };

struct insn {
    long long value;   /* the X in `acc + X` or `X - acc` */
    long long limit;   /* the Y in `if acc < Y` / `if acc > Y` */
    unsigned char op;
    unsigned char cond;
};

/* One program, parsed once. `run` is what the bench measures. */
static struct insn program[MAX_INSNS];
static size_t program_len;

static const long long item = 2026;

/* "No bound in this direction". Long long holds it plus every drift a bound can
 * pick up here: the constants are about 10^14 and there are 187 of them, so a
 * bound cannot move by more than about 10^17. */
#define UNBOUNDED (1LL << 60)

/* An inclusive interval of values: lo..=hi. */
struct span {
    long long lo;
    long long hi;
};

/* A growable list of spans, and the two the inversion alternates between. */
struct spans {
    struct span *data;
    size_t len;
    size_t cap;
};

static void push(struct spans *list, struct span span)
{
    if (list->len == list->cap) {
        size_t cap = list->cap ? list->cap * 2 : 1024;
        struct span *data = realloc(list->data, cap * sizeof *data);
        if (data == NULL) {
            fputs("out of memory\n", stderr);
            exit(1);
        }
        list->data = data;
        list->cap = cap;
    }
    list->data[list->len++] = span;
}

/* Undo one instruction over a whole interval. `acc + X` inverts to `acc - X`;
 * `X - acc` inverts to itself, with the ends swapped because subtracting from X
 * turns the interval inside out. */
static struct span invert(int op, long long value, struct span span)
{
    if (op == OP_ADD) {
        return (struct span){span.lo - value, span.hi - value};
    }
    return (struct span){value - span.hi, value - span.lo};
}

static int intersect(struct span a, struct span b, struct span *out)
{
    long long lo = a.lo > b.lo ? a.lo : b.lo;
    long long hi = a.hi < b.hi ? a.hi : b.hi;
    if (lo > hi) {
        return 0;
    }
    *out = (struct span){lo, hi};
    return 1;
}

static int compare_lo(const void *a, const void *b)
{
    const struct span *left = a;
    const struct span *right = b;
    if (left->lo < right->lo) {
        return -1;
    }
    return left->lo > right->lo ? 1 : 0;
}

/* Part 2: how many starting values run through the software to `target`.
 *
 * `ran` is the range of post-values whose pre-value passed the guard, `skipped`
 * the range where it did not — a skipped instruction leaves the value alone, so
 * those post-values are their own pre-values. Both are halves of the guard's
 * threshold, which is why a guard costs one comparison instead of a search. */
static unsigned long long count_preimage(long long target)
{
    struct spans current = {0};
    struct spans next = {0};
    push(&current, (struct span){target, target});

    for (size_t index = program_len; index-- > 0;) {
        const struct insn *insn = &program[index];
        next.len = 0;

        for (size_t i = 0; i < current.len; i++) {
            struct span span = current.data[i];

            if (insn->cond == COND_ALWAYS) {
                push(&next, invert(insn->op, insn->value, span));
                continue;
            }

            struct span ran;
            struct span skipped;
            if (insn->cond == COND_LESS) {
                if (insn->op == OP_ADD) {
                    ran = (struct span){-UNBOUNDED, insn->limit + insn->value - 1};
                } else {
                    ran = (struct span){insn->value - insn->limit + 1, UNBOUNDED};
                }
                skipped = (struct span){insn->limit, UNBOUNDED};
            } else {
                if (insn->op == OP_ADD) {
                    ran = (struct span){insn->limit + insn->value + 1, UNBOUNDED};
                    skipped = (struct span){-UNBOUNDED, insn->limit};
                } else {
                    ran = (struct span){-UNBOUNDED, insn->value - insn->limit - 1};
                    skipped = (struct span){-UNBOUNDED, insn->limit};
                }
            }

            struct span hit;
            if (intersect(span, ran, &hit)) {
                push(&next, invert(insn->op, insn->value, hit));
            }
            if (intersect(span, skipped, &hit)) {
                push(&next, hit);
            }
        }

        /* Touching intervals are the same set of values; merging them is what
         * keeps this linear instead of exponential. */
        qsort(next.data, next.len, sizeof *next.data, compare_lo);
        current.len = 0;
        for (size_t i = 0; i < next.len; i++) {
            if (current.len > 0 &&
                next.data[i].lo <= current.data[current.len - 1].hi + 1) {
                if (next.data[i].hi > current.data[current.len - 1].hi) {
                    current.data[current.len - 1].hi = next.data[i].hi;
                }
            } else {
                push(&current, next.data[i]);
            }
        }
    }

    unsigned long long total = 0;
    for (size_t i = 0; i < current.len; i++) {
        if (current.data[i].lo <= -UNBOUNDED || current.data[i].hi >= UNBOUNDED) {
            fputs("infinite set of starting values\n", stderr);
            exit(1);
        }
        total += (unsigned long long)(current.data[i].hi - current.data[i].lo + 1);
    }

    free(current.data);
    free(next.data);
    return total;
}

/* Part 2 on the text, parsing first. */
static void parse(const char *bytes, size_t len);

static unsigned long long locate_all(const char *bytes, size_t len)
{
    parse(bytes, len);
    return count_preimage(item);
}

/* Walk past spaces; every helper starts by doing this, so `at` is only ever
 * moved forward and no caller has to know how wide the gaps are. */
static void skip_spaces(const char **at)
{
    while (**at == ' ' || **at == '\t' || **at == '\r') {
        (*at)++;
    }
}

/* Take `word` if it is next, and only if it is a whole word: `acc` must not
 * match the start of `accumulator`. */
static int accept(const char **at, const char *word)
{
    skip_spaces(at);
    size_t len = strlen(word);
    if (strncmp(*at, word, len) != 0) {
        return 0;
    }
    char after = (*at)[len];
    if (after != '\0' && after != ' ') {
        return 0;
    }
    *at += len;
    return 1;
}

static int accept_char(const char **at, char wanted)
{
    skip_spaces(at);
    if (**at != wanted) {
        return 0;
    }
    (*at)++;
    return 1;
}

/* A signed number. A leading `-` is legal because several constants here are
 * negative — including the constant that goes on the left of `X - acc`. */
static int number(const char **at, long long *out)
{
    skip_spaces(at);
    int negative = 0;
    if (**at == '-') {
        negative = 1;
        (*at)++;
    }

    const char *start = *at;
    long long value = 0;
    while (**at >= '0' && **at <= '9') {
        value = value * 10 + (**at - '0');
        (*at)++;
    }

    if (*at == start) {
        return 0;
    }
    *out = negative ? -value : value;
    return 1;
}

/* One NUL-terminated line into one instruction. Anything that does not parse is
 * not an instruction and is reported by returning 0. */
static int parse_line(const char *text, struct insn *out)
{
    const char *at = text;

    if (!accept(&at, "acc") || !accept_char(&at, '=')) {
        return 0;
    }

    if (accept(&at, "acc")) {
        /* `acc = acc + X` */
        if (!accept_char(&at, '+')) {
            return 0;
        }
        out->op = OP_ADD;
        if (!number(&at, &out->value)) {
            return 0;
        }
    } else {
        /* `acc = X - acc` */
        out->op = OP_SUB;
        if (!number(&at, &out->value)) {
            return 0;
        }
        if (!accept_char(&at, '-') || !accept(&at, "acc")) {
            return 0;
        }
    }

    out->cond = COND_ALWAYS;
    out->limit = 0;
    if (accept(&at, "if")) {
        if (!accept(&at, "acc")) {
            return 0;
        }
        skip_spaces(&at);
        char operator = *at;
        if (operator != '<' && operator != '>') {
            return 0;
        }
        at++;
        out->cond = operator == '<' ? COND_LESS : COND_GREATER;
        if (!number(&at, &out->limit)) {
            return 0;
        }
    }

    return 1;
}

/* Text in, instructions out. The input buffer stays untouched. */
static void parse(const char *bytes, size_t len)
{
    program_len = 0;
    const char *at = bytes;
    const char *end = bytes + len;

    while (at < end && program_len < MAX_INSNS) {
        const char *line_end = memchr(at, '\n', (size_t)(end - at));
        size_t line_len = (size_t)((line_end ? line_end : end) - at);

        if (line_len < MAX_LINE) {
            char line[MAX_LINE];
            memcpy(line, at, line_len);
            line[line_len] = '\0';

            struct insn insn;
            if (parse_line(line, &insn)) {
                program[program_len++] = insn;
            }
        }

        at += line_len;
        if (at < end) {
            at++; /* the newline itself */
        }
    }
}

/* The whole language: no jumps, so this loop is the program running. */
static long long run(const struct insn *code, size_t count, long long start)
{
    long long acc = start;

    for (size_t i = 0; i < count; i++) {
        const struct insn *insn = &code[i];

        switch (insn->cond) {
        case COND_LESS:
            if (!(acc < insn->limit)) {
                continue;
            }
            break;
        case COND_GREATER:
            if (!(acc > insn->limit)) {
                continue;
            }
            break;
        default:
            break;
        }

        acc = insn->op == OP_ADD ? acc + insn->value : insn->value - acc;
    }

    return acc;
}

/* Part 1: locate item 2026. */
static long long locate(const char *bytes, size_t len)
{
    parse(bytes, len);
    return run(program, program_len, item);
}

/* The bench takes one function shape for both parts, so part 1 gets a wrapper
 * rather than the two parts agreeing on a signedness they do not share. */
static unsigned long long locate_signed(const char *bytes, size_t len)
{
    return (unsigned long long)locate(bytes, len);
}

/* The answer lands in a volatile sink: a function that only reads globals can be
 * hoisted out of the timing loop by clang, and then the bench measures nothing.
 * Day 1's C function gets away without this because it writes to a global. */
static volatile unsigned long long sink;

#define BENCH_RUNS  200 /* measurements; the fastest one wins */

/* clock_gettime(CLOCK_MONOTONIC) ticks in whole microseconds on macOS, which is
 * coarser than part 1 here — 187 instructions is a few hundred nanoseconds, so a
 * single timed solve reads 0 ns as often as not. Time a batch of solves per
 * measurement and divide; part 2 is milliseconds and needs no batch at all, so
 * the batch size is a parameter and not a constant. */
static double best_ns_per_solve(const char *bytes, size_t len, int batch,
                                unsigned long long (*solve)(const char *, size_t))
{
    double best = -1.0;

    for (int run_index = 0; run_index < BENCH_RUNS; run_index++) {
        struct timespec t0, t1;
        clock_gettime(CLOCK_MONOTONIC, &t0);
        for (int i = 0; i < batch; i++) {
            sink = solve(bytes, len);
        }
        clock_gettime(CLOCK_MONOTONIC, &t1);

        double ns = (double)(t1.tv_sec - t0.tv_sec) * 1e9 +
                    (double)(t1.tv_nsec - t0.tv_nsec);
        ns /= batch;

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
    /* The software the puzzle works through: item 2026 lands at 3545. */
    static const char example[] =
        "acc = acc + 48 if acc < 460\n"
        "acc = 1538 - acc\n"
        "acc = 2109 - acc if acc > 1055\n"
        "acc = acc + 513\n"
        "acc = acc + -8 if acc > 1554\n"
        "acc = 3937 - acc\n"
        "acc = 4773 - acc if acc > 2385\n"
        "acc = acc + 1 if acc > 2380\n"
        "acc = 4765 - acc if acc < 2382\n"
        "acc = acc + -1 if acc < 2384\n"
        "acc = 4769 - acc if acc < 2385\n"
        "acc = acc + -359\n";

    size_t len = strlen(example);
    long long got = locate(example, len);
    unsigned long long locations = locate_all(example, len);
    int failed = got != 3545 || locations != 40;

    if (failed) {
        printf("example -> %lld at %llu locations (want 3545 and 40)\n", got,
               locations);
    }
    puts(failed ? "WRONG" : "ok");
    return failed;
}

int main(int argc, char **argv)
{
    if (argc > 1 && strcmp(argv[1], "--help") == 0) {
        fputs("usage: day11 [--check | --bench]\n", stdout);
        return 0;
    }

    if (argc > 1 && strcmp(argv[1], "--check") == 0) {
        return check();
    }

    static char buf[MAX_BYTES + 1];
    FILE *handle = fopen("inputs/day11.txt", "rb");
    if (handle == NULL) {
        perror("inputs/day11.txt");
        return 1;
    }

    size_t len = fread(buf, 1, MAX_BYTES, handle);
    int failed = ferror(handle);
    fclose(handle);
    if (failed) {
        fputs("read error\n", stderr);
        return 1;
    }

    if (argc > 1 && strcmp(argv[1], "--bench") == 0) {
        printf("best %.0f ns per solve (part 1)\n",
               best_ns_per_solve(buf, len, 200, locate_signed));
        printf("best %.0f ns per solve (part 2)\n",
               best_ns_per_solve(buf, len, 1, locate_all));
        return 0;
    }

    printf("day 11  part 1: %lld  part 2: %llu\n", locate(buf, len),
           locate_all(buf, len));
    return 0;
}
