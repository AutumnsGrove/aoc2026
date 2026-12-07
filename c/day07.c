/* Day 7 in C: the yardstick.
 *
 * Same rule as the other four implementations: the whole process, reading
 * inputs/day07.txt from the repository root, printing the same line as they do.
 * Same algorithm as the Rust version on purpose — the instructions are three
 * kinds of equation between named points, and the answer comes from sweeping all
 * of them until a sweep learns nothing new — so diffing this file against
 * rust/src/days/day07.rs shows the two languages.
 *
 * Things that are C here, and not Rust with different punctuation:
 *
 *   - A word is `struct word { const char *start; size_t len; }`, which is
 *     Rust's `&[u8]` spelled out. Nothing is copied and nothing is NUL-
 *     terminated, so the document can be parsed again and again without being
 *     damaged — which `--bench` needs, since it solves the same buffer a
 *     thousand times.
 *   - Numbers are read by hand from those words. That is not a dislike of
 *     `strtoll`: `strtoll` wants a NUL, and the whole point of the word struct is
 *     that the bytes are not NUL-terminated. Fourteen lines of digit loop buys a
 *     parse with no copied strings in it.
 *   - Names become rows of a `char names[][MAX_NAME]` table by linear `strcmp`.
 *     591 names is 591 comparisons per new name, which is nothing next to the
 *     process start-up this file is measured with — Rust reaches for a hash map
 *     because Rust pays for it inside the one-second budget.
 *   - `best_ns_per_solve` batches solves and writes into a `volatile` sink:
 *     `clock_gettime(CLOCK_MONOTONIC)` on macOS ticks in whole microseconds, and
 *     clang deletes a solve whose result nobody keeps. c/day02.c explains both.
 *
 * Build: cc -std=c11 -O3 -march=native -Wall -Wextra -o target/day07 c/day07.c
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define MAX_BYTES (1u << 20)
/* Day 7's input: 781 lines, 591 named locations. Room to spare. */
#define MAX_RULES 1024
#define MAX_NAMES 1024
/* The longest name in the input is SHOVEL, six letters. */
#define MAX_NAME 8
/* Names are interned through a small open-addressed hash table: day 7's input
 * names 591 locations, and a linear scan per lookup would make this file's
 * number a measurement of the scan rather than of the puzzle. */
#define MAX_BUCKETS 2048

#define BENCH_RUNS 20
#define BENCH_BATCH 50

/* Part 2's linear system: one row per rule in X's component, one column per
 * location in it, and two more columns for the two coordinates. 8 MB of BSS,
 * handed over zeroed by the OS, so a solve allocates nothing. */
static double matrix[MAX_RULES][MAX_NAMES + 2];
/* One pointer per row, so swapping two rows during elimination is two pointers
 * instead of 727 doubles. That is not a micro-optimisation: pivoting swaps a row
 * once per column, so copying rows cost this file 1.45 ms and swapping pointers
 * costs it 0.87 ms. Go, Bun and Python were already doing this — a slice, an
 * array reference and a list reference are all one word. */
static double *row_at[MAX_RULES];
/* Component membership, by union-find: two names are in one system exactly when
 * the rules connect them. */
static unsigned group_of[MAX_NAMES];
static int column_of[MAX_NAMES];

/* The file on disk, and every buffer one solve needs. */
static char raw[MAX_BYTES + 1];
static size_t raw_len;

static char names[MAX_NAMES][MAX_NAME];
static unsigned name_lens[MAX_NAMES];
static unsigned buckets[MAX_BUCKETS]; /* the bucket's name row, or NO_NAME */
static unsigned name_count;
static long long at_x[MAX_NAMES];
static long long at_y[MAX_NAMES];
static unsigned char known[MAX_NAMES];

#define NO_NAME MAX_NAMES

/* `AT` for an anchor, `FROM` for an offset, `BETWEEN` for a midpoint. */
enum kind { AT, FROM, BETWEEN };

struct rule {
    unsigned char kind;
    unsigned name;
    /* AT: the coordinates. FROM: the offset and the point it starts from.
     * BETWEEN: the two ends. */
    unsigned other;
    unsigned second;
    long long first;
    long long last;
};

static struct rule rules[MAX_RULES];
static unsigned rule_count;

static volatile long long sink;

/* One word of a line: the bytes it occupies, not a copy of them. */
struct word {
    const char *start;
    size_t len;
};

/* The next space-separated word, advancing `at` past it. A line is given as a
 * pointer and a span, so the newline at its end is not a word and not a special
 * case either. */
static struct word next_word(const char *line, size_t span, size_t *at)
{
    while (*at < span && line[*at] == ' ') {
        (*at)++;
    }

    struct word word = {line + *at, 0};
    while (*at < span && line[*at] != ' ') {
        (*at)++;
    }
    word.len = (size_t)(line + *at - word.start);

    return word;
}

static int same(struct word word, const char *text)
{
    size_t len = strlen(text);
    return word.len == len && memcmp(word.start, text, len) == 0;
}

static int same_name(struct word word, unsigned row)
{
    return word.len == name_lens[row] && memcmp(word.start, names[row], word.len) == 0;
}

/* FNV-1a over the letters of a name. Six bytes is all the entropy a location
 * name has, so any mixing function does; this one is four lines and needs no
 * state. */
static unsigned bucket(struct word word)
{
    unsigned hash = 2166136261u;

    for (size_t i = 0; i < word.len; i++) {
        hash = (hash ^ (unsigned char)word.start[i]) * 16777619u;
    }

    return hash & (MAX_BUCKETS - 1);
}

/* A signed integer out of a word. `+17` and `17` are the same number, `-161` is
 * not, and the instructions use both spellings in one line. */
static long long number(struct word word, size_t *at)
{
    int negative = 0;

    if (*at < word.len && (word.start[*at] == '-' || word.start[*at] == '+')) {
        negative = word.start[*at] == '-';
        (*at)++;
    }

    long long value = 0;
    while (*at < word.len && word.start[*at] >= '0' && word.start[*at] <= '9') {
        value = value * 10 + (word.start[*at] - '0');
        (*at)++;
    }

    return negative ? -value : value;
}

/* `123,456` or `-2,+8`: two signed integers with a comma between them. */
static void pair(struct word word, long long *first, long long *second)
{
    size_t at = 0;

    *first = number(word, &at);
    at++; /* the comma the first number stopped on */
    *second = number(word, &at);
}

static unsigned intern(struct word word)
{
    for (unsigned slot = bucket(word);; slot = (slot + 1) & (MAX_BUCKETS - 1)) {
        unsigned row = buckets[slot];

        if (row == NO_NAME) {
            if (name_count == MAX_NAMES || word.len >= MAX_NAME) {
                fputs("bad name table\n", stderr);
                exit(1);
            }

            memcpy(names[name_count], word.start, word.len);
            names[name_count][word.len] = '\0';
            name_lens[name_count] = (unsigned)word.len;
            buckets[slot] = name_count;
            return name_count++;
        }

        if (same_name(word, row)) {
            return row;
        }
    }
}

/* Turn the lines into rules, adding each new name to the table as it appears. */
static void read_instructions(const char *input, size_t len)
{
    name_count = 0;
    rule_count = 0;
    for (unsigned slot = 0; slot < MAX_BUCKETS; slot++) {
        buckets[slot] = NO_NAME;
    }

    for (size_t line_at = 0; line_at < len;) {
        const char *line = input + line_at;
        const char *newline = memchr(line, '\n', len - line_at);
        size_t span = newline == NULL ? len - line_at : (size_t)(newline - line);
        line_at += span + 1;

        if (span == 0) {
            continue;
        }
        if (rule_count == MAX_RULES) {
            fputs("too many instructions\n", stderr);
            exit(1);
        }

        size_t at = 0;
        unsigned name = intern(next_word(line, span, &at));
        next_word(line, span, &at); /* "is", which the third word says better */
        struct word shape = next_word(line, span, &at);

        struct rule rule = {AT, name, 0, 0, 0, 0};

        if (same(shape, "at")) {
            pair(next_word(line, span, &at), &rule.first, &rule.last);
        } else if (same(shape, "between")) {
            rule.other = intern(next_word(line, span, &at));
            next_word(line, span, &at); /* "and" */
            rule.second = intern(next_word(line, span, &at));
            rule.kind = BETWEEN;
        } else {
            /* The offset is the third word; `from` and the base follow it. */
            pair(shape, &rule.first, &rule.last);
            next_word(line, span, &at); /* "from" */
            rule.other = intern(next_word(line, span, &at));
            rule.kind = FROM;
        }

        rules[rule_count++] = rule;
    }
}

/* Sweep every rule until a sweep learns nothing. Each rule is read in both
 * directions, because the chain from an anchor to the shovel runs both ways. */
static void locate(void)
{
    memset(known, 0, name_count);

    for (int learned = 1; learned;) {
        learned = 0;

        for (unsigned r = 0; r < rule_count; r++) {
            const struct rule *rule = &rules[r];
            unsigned name = rule->name;
            unsigned other = rule->other;
            unsigned second = rule->second;

            switch (rule->kind) {
            case AT:
                if (!known[name]) {
                    at_x[name] = rule->first;
                    at_y[name] = rule->last;
                    known[name] = 1;
                    learned = 1;
                }
                break;

            case FROM:
                if (!known[name] && known[other]) {
                    at_x[name] = at_x[other] + rule->first;
                    at_y[name] = at_y[other] + rule->last;
                    known[name] = 1;
                    learned = 1;
                } else if (known[name] && !known[other]) {
                    at_x[other] = at_x[name] - rule->first;
                    at_y[other] = at_y[name] - rule->last;
                    known[other] = 1;
                    learned = 1;
                }
                break;

            case BETWEEN:
                if (!known[name] && known[other] && known[second]) {
                    at_x[name] = (at_x[other] + at_x[second]) / 2;
                    at_y[name] = (at_y[other] + at_y[second]) / 2;
                    known[name] = 1;
                    learned = 1;
                } else if (known[name] && known[other] && !known[second]) {
                    at_x[second] = 2 * at_x[name] - at_x[other];
                    at_y[second] = 2 * at_y[name] - at_y[other];
                    known[second] = 1;
                    learned = 1;
                } else if (known[name] && !known[other] && known[second]) {
                    at_x[other] = 2 * at_x[name] - at_x[second];
                    at_y[other] = 2 * at_y[name] - at_y[second];
                    known[other] = 1;
                    learned = 1;
                }
                break;
            }
        }
    }
}

/* The row SHOVEL sits on, or an exit: without it there is no answer to print. */
static unsigned shovel(void)
{
    for (unsigned row = 0; row < name_count; row++) {
        if (strcmp(names[row], "SHOVEL") == 0) {
            return row;
        }
    }

    fputs("the instructions never mention SHOVEL\n", stderr);
    exit(1);
}

/* Part 1: the coordinates of SHOVEL, filled into `out_x` and `out_y`. */
static void part1(const char *input, size_t len, long long *out_x, long long *out_y)
{
    read_instructions(input, len);
    locate();

    unsigned row = shovel();
    if (!known[row]) {
        fputs("SHOVEL is not pinned down\n", stderr);
        exit(1);
    }

    *out_x = at_x[row];
    *out_y = at_y[row];
}

static unsigned group_find(unsigned name)
{
    while (group_of[name] != name) {
        group_of[name] = group_of[group_of[name]];
        name = group_of[name];
    }
    return name;
}

static void group_join(unsigned a, unsigned b)
{
    a = group_find(a);
    b = group_find(b);
    if (a != b) {
        group_of[a] = b;
    }
}

/* Part 2: the coordinates of the X, out of the linear system the rules make.
 *
 * The sweep in `part1` cannot get there: every rule around X has two unknowns,
 * so no rule can be turned around on its own. Taken together they are equations,
 * and Gauss-Jordan solves them. Only the locations connected to X belong in the
 * matrix — the document is 92 separate graphs, and the rest of it is the "extra
 * unrelated instructions" — and both coordinates share one elimination, since the
 * coefficients are the same and only the answers differ.
 *
 * Two guards keep `double` honest: X's row must have no free column left in it
 * (that is what "the instructions determine this location" means) and the answer
 * must land on a whole number. */
static void part2(const char *input, size_t len, long long *out_x, long long *out_y)
{
    read_instructions(input, len);

    for (unsigned name = 0; name < name_count; name++) {
        group_of[name] = name;
    }
    for (unsigned r = 0; r < rule_count; r++) {
        const struct rule *rule = &rules[r];
        group_join(rule->name, rule->other);
        if (rule->kind == BETWEEN) {
            group_join(rule->name, rule->second);
        }
    }

    unsigned wanted;
    for (wanted = 0; wanted < name_count; wanted++) {
        if (strcmp(names[wanted], "X") == 0) {
            break;
        }
    }
    if (wanted == name_count) {
        fputs("the instructions never mention X\n", stderr);
        exit(1);
    }

    unsigned root = group_find(wanted);
    unsigned width = 0;
    for (unsigned name = 0; name < name_count; name++) {
        column_of[name] = -1;
        if (group_find(name) == root) {
            column_of[name] = (int)width++;
        }
    }

    unsigned rows = 0;
    for (unsigned r = 0; r < rule_count; r++) {
        const struct rule *rule = &rules[r];
        int here = column_of[rule->name];
        if (here < 0) {
            continue; /* another component: not this system */
        }

        double *row = row_at[rows] = matrix[rows];
        memset(row, 0, (size_t)(width + 2) * sizeof row[0]);

        switch (rule->kind) {
        case AT:
            row[here] = 1.0;
            row[width] = (double)rule->first;
            row[width + 1] = (double)rule->last;
            break;
        case FROM:
            row[here] = 1.0;
            row[column_of[rule->other]] = -1.0;
            row[width] = (double)rule->first;
            row[width + 1] = (double)rule->last;
            break;
        case BETWEEN:
            row[here] = 2.0;
            row[column_of[rule->other]] = -1.0;
            row[column_of[rule->second]] = -1.0;
            break;
        }

        rows++;
    }

    /* Gauss-Jordan with column pivoting. The rows are dense arrays but almost
     * entirely zeros, so the `if` inside the row loop skips nearly all the work:
     * that sparsity is what makes this milliseconds instead of seconds. */
    static unsigned pivot_row[MAX_NAMES];
    unsigned pivots = 0;

    for (unsigned column = 0; column < width; column++) {
        pivot_row[column] = (unsigned)-1;

        unsigned found = (unsigned)-1;
        for (unsigned k = pivots; k < rows; k++) {
            double cell = row_at[k][column];
            if (cell > 1e-9 || cell < -1e-9) {
                found = k;
                break;
            }
        }
        if (found == (unsigned)-1) {
            continue; /* a free column: no rule decides this location */
        }

        double *swap = row_at[pivots];
        row_at[pivots] = row_at[found];
        row_at[found] = swap;

        double *pivotal = row_at[pivots];
        double pivot = pivotal[column];
        for (unsigned j = column; j < width + 2; j++) {
            pivotal[j] /= pivot;
        }

        for (unsigned k = 0; k < rows; k++) {
            double *row_k = row_at[k];
            double factor = row_k[column];
            if (k == pivots || (factor < 1e-12 && factor > -1e-12)) {
                continue;
            }
            for (unsigned j = column; j < width + 2; j++) {
                row_k[j] -= factor * pivotal[j];
            }
        }

        pivot_row[column] = pivots++;
    }

    /* A row of zeros with a non-zero answer is a document that contradicts itself. */
    for (unsigned k = pivots; k < rows; k++) {
        int empty = 1;
        for (unsigned column = 0; column < width; column++) {
            if (row_at[k][column] > 1e-9 || row_at[k][column] < -1e-9) {
                empty = 0;
            }
        }
        if (empty && (row_at[k][width] > 1e-6 || row_at[k][width] < -1e-6)) {
            fputs("the instructions contradict each other\n", stderr);
            exit(1);
        }
    }

    unsigned here = (unsigned)column_of[wanted];
    if (pivot_row[here] == (unsigned)-1) {
        fputs("the instructions do not pin down the X\n", stderr);
        exit(1);
    }

    const double *answer = row_at[pivot_row[here]];
    for (unsigned column = 0; column < width; column++) {
        if (pivot_row[column] == (unsigned)-1 &&
            (answer[column] > 1e-9 || answer[column] < -1e-9)) {
            fputs("the X is not determined: its row still leans on a free column\n",
                  stderr);
            exit(1);
        }
    }

    double x = answer[width];
    double y = answer[width + 1];
    if ((x < 0 ? -x : x) - (double)(long long)((x < 0 ? -x : x) + 0.5) > 1e-6 ||
        (y < 0 ? -y : y) - (double)(long long)((y < 0 ? -y : y) + 0.5) > 1e-6) {
        fputs("the answer is not a whole number\n", stderr);
        exit(1);
    }

    *out_x = (long long)(x < 0 ? x - 0.5 : x + 0.5);
    *out_y = (long long)(y < 0 ? y - 0.5 : y + 0.5);
}

/* The timing loop needs one number to keep the call alive. The bit pack is not
 * an encoding anything else depends on: `report` prints the pair and `--check`
 * proves it. */
static long long part1_bench(const char *input, size_t len)
{
    long long x, y;
    part1(input, len, &x, &y);

    return (x << 32) | (y & 0xffffffffLL);
}

static long long part2_bench(const char *input, size_t len)
{
    long long x, y;
    part2(input, len, &x, &y);

    return (x << 32) | (y & 0xffffffffLL);
}

static double best_ns_per_solve(const char *input, size_t len, int batch,
                                long long (*solve)(const char *, size_t))
{
    double best = -1.0;

    for (int run = 0; run < BENCH_RUNS; run++) {
        struct timespec t0, t1;

        clock_gettime(CLOCK_MONOTONIC, &t0);
        for (int i = 0; i < batch; i++) {
            sink = solve(input, len);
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

/* The worked example, and its answer: 10185,13797. The chain has to be read
 * backwards (SHOVEL ← C ← D ← B ← A), and G's offset from H never resolves,
 * because H is mentioned nowhere else. */
static const char EXAMPLE[] = "A is at 10606,13707\n"
                              "B is +17,-161 from A\n"
                              "C is -91,+60 from D\n"
                              "E is at 10379,13888\n"
                              "G is +0,-0 from H\n"
                              "SHOVEL is between F and C\n"
                              "F is at 9960,13817\n"
                              "D is between E and B\n";

static int check(void)
{
    int failed = 0;
    long long x, y;

    part1(EXAMPLE, strlen(EXAMPLE), &x, &y);
    if (x != 10185 || y != 13797) {
        printf("part 1 example -> %lld,%lld (want 10185,13797)\n", x, y);
        failed = 1;
    }

    /* The unrelated instructions must stay unknown rather than default to 0,0. */
    for (unsigned row = 0; row < name_count; row++) {
        if (strcmp(names[row], "H") == 0 && known[row]) {
            puts("H was invented out of nothing");
            failed = 1;
        }
    }

    /* Part 2's example: every rule around the X has two unknowns, so the sweep
     * gives up there and only the algebra answers. 3X = 2P + R = 12,6 puts the X
     * at 4,2. */
    static const char KNOT[] = "P is at 0,0\n"
                               "R is at 12,6\n"
                               "Q is between R and X\n"
                               "X is between P and Q\n";

    part2(KNOT, strlen(KNOT), &x, &y);
    if (x != 4 || y != 2) {
        printf("part 2 example -> %lld,%lld (want 4,2)\n", x, y);
        failed = 1;
    }

    puts(failed ? "WRONG" : "ok");
    return failed;
}

int main(int argc, char **argv)
{
    if (argc > 1 && strcmp(argv[1], "--help") == 0) {
        fputs("usage: day07 [--check | --bench]\n", stdout);
        return 0;
    }

    if (argc > 1 && strcmp(argv[1], "--check") == 0) {
        return check();
    }

    FILE *handle = fopen("inputs/day07.txt", "rb");
    if (handle == NULL) {
        perror("inputs/day07.txt");
        return 1;
    }

    raw_len = fread(raw, 1, MAX_BYTES, handle);
    int failed = ferror(handle);
    fclose(handle);
    if (failed) {
        fputs("read error\n", stderr);
        return 1;
    }

    if (argc > 1 && strcmp(argv[1], "--bench") == 0) {
        /* Part 1 is microseconds, so it is batched to beat the whole-microsecond
         * clock. Part 2 is a millisecond: no batching needed, but a few solves per
         * measurement so that a stray scheduler tick cannot set the number. */
        printf("best %.0f ns per solve (part 1)\n",
               best_ns_per_solve(raw, raw_len, BENCH_BATCH, part1_bench));
        printf("best %.0f ns per solve (part 2)\n",
               best_ns_per_solve(raw, raw_len, 5, part2_bench));
        return 0;
    }

    long long x, y, first, second;
    part1(raw, raw_len, &x, &y);
    part2(raw, raw_len, &first, &second);
    printf("day 07  part 1: %lld,%lld  part 2: %lld,%lld\n", x, y, first, second);
    return 0;
}
