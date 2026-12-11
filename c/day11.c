/* Day 11 in C: one register, one pass.
 *
 * Same rule as the other four implementations: the whole process, reading
 * inputs/day11.txt from the repository root, printing the same line as they do.
 *
 * The instruction set has no branch, so the program is straight-line code and
 * "running" it is one walk over an array. That makes this day's yardstick about
 * the parser: 187 lines of text become 187 structs once, and the solve that the
 * comparison times is the cheap part.
 *
 * The parser never writes to the input buffer. It copies each line into a small
 * local `char` array so the helpers can walk a plain C string, which means the
 * same bytes can be parsed again by `--bench` and by the second part.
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

/* The answer lands in a volatile sink: a function that only reads globals can be
 * hoisted out of the timing loop by clang, and then the bench measures nothing.
 * Day 1's C function gets away without this because it writes to a global. */
static volatile long long sink;

#define BENCH_RUNS  200 /* measurements; the fastest one wins */
#define BENCH_BATCH 200 /* solves inside one measurement */

/* clock_gettime(CLOCK_MONOTONIC) ticks in whole microseconds on macOS, which is
 * coarser than one solve here — 187 instructions is a few hundred nanoseconds,
 * so a single timed solve reads 0 ns as often as not. Time a batch and divide. */
static double best_ns_per_solve(const char *bytes, size_t len,
                                long long (*solve)(const char *, size_t))
{
    double best = -1.0;

    for (int run_index = 0; run_index < BENCH_RUNS; run_index++) {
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

    long long got = locate(example, strlen(example));
    int failed = got != 3545;

    if (failed) {
        printf("example -> %lld (want 3545)\n", got);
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
               best_ns_per_solve(buf, len, locate));
        return 0;
    }

    printf("day 11  part 1: %lld  part 2: —\n", locate(buf, len));
    return 0;
}
