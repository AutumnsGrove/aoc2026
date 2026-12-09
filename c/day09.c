/* Day 9 in C: the mainboard of trace tiles.
 *
 * Same rule as the other four implementations — the whole process, reading
 * inputs/day09.txt from the repository root, printing the same line — because a
 * comparison that quietly excludes file I/O or start-up compares nothing.
 *
 * Same algorithms as the Rust version: one local rule for part 1, then a search
 * for the single closed loop of part 2. What is C here, and not Rust with
 * different punctuation:
 *
 *   - Everything is a static array in BSS, sized once from MAX_SIDE. No malloc in
 *     the solve path at all: the board, the domains, the union-find, both undo
 *     logs and the propagation queue are all fixed storage, so start-up costs
 *     nothing and there is nothing to free.
 *   - The propagation queue is one array shared by every recursive call. Each call
 *     records the current top as its base and drains only its own region, which is
 *     the C way to have a stack of stacks without an allocator: the region above
 *     `qtop` belongs to whoever is deepest.
 *   - Directions and domains are `unsigned char`: four and six bits. The tables
 *     that turn a domain into "what might this tile do" are built once in main, so
 *     the hot loops are array loads rather than shifts.
 *   - `unsigned long long` for the print total. It is 8.7·10^9 microseconds on
 *     this input, which does not fit in 32 bits and would silently wrap.
 *
 * Build: cc -std=c11 -O3 -march=native -Wall -Wextra -o target/day09 c/day09.c
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define MAX_BYTES (1u << 20)
#define MAX_SIDE 200
#define MAX_CELLS ((MAX_SIDE + 2) * (MAX_SIDE + 2))
#define MAX_TRAIL 262144
#define MAX_QUEUE (4 * MAX_CELLS + 16)

/* Directions as bits, so a shape is a 4-bit mask with exactly two bits set. */
#define UP 1u
#define RIGHT 2u
#define DOWN 4u
#define LEFT 8u

/* Tile values: 0..5 are shapes, and the two after them are not traces. */
enum { DAMAGED = 6, OBSTRUCTION = 7 };
#define ALL_SHAPES 0x3f

static const unsigned char shape_mask[8] = {
    UP | DOWN, LEFT | RIGHT, DOWN | RIGHT, DOWN | LEFT, UP | RIGHT, UP | LEFT, 0, 0,
};
static const unsigned long long base_us[6] = {2, 3, 5, 7, 11, 13};

/* maybe[d]: every direction a candidate in domain d might use.
 * must[d]:  the directions every candidate uses. An empty domain is an
 *           obstruction, which requires nothing, so must[0] is 0 rather than the
 *           all-ones an intersection over no shapes would give.
 * fits[(need << 4) | ban]: the shapes that use all of need and none of ban. */
static unsigned char maybe[64];
static unsigned char must[64];
static unsigned char fits[256];

static void init_tables(void)
{
    for (int domain = 0; domain < 64; domain++) {
        unsigned char certain = 0xf;
        int any = 0;
        for (int shape = 0; shape < 6; shape++) {
            if ((domain >> shape) & 1) {
                any = 1;
                maybe[domain] |= shape_mask[shape];
                certain &= shape_mask[shape];
            }
        }
        must[domain] = any ? certain : 0;
    }

    for (int need = 0; need < 16; need++) {
        for (int ban = 0; ban < 16; ban++) {
            unsigned char domain = 0;
            for (int shape = 0; shape < 6; shape++) {
                if ((shape_mask[shape] & need) == need && (shape_mask[shape] & ban) == 0) {
                    domain |= (unsigned char)(1u << shape);
                }
            }
            fits[need << 4 | ban] = domain;
        }
    }
}

static unsigned char tile[MAX_CELLS];
static int stride;
static int board_height;
static int board_width;

static unsigned char value_of(char glyph_byte)
{
    switch (glyph_byte) {
    case '|': return 0;
    case '-': return 1;
    case 'F': return 2;
    case '7': return 3;
    case 'L': return 4;
    case 'J': return 5;
    case '.': return DAMAGED;
    default: return OBSTRUCTION;
    }
}

/* Read the picture into a grid with a one-cell obstruction border all the way
 * round, so the edge of the board says exactly what a '#' says and no step ever
 * leaves the grid. */
static void load(const char *bytes, size_t len)
{
    size_t first = 0;
    while (first < len && bytes[first] != '\n') {
        first++;
    }
    if (first > 0 && bytes[first - 1] == '\r') {
        first--;
    }
    board_width = (int)first;
    stride = board_width + 2;

    memset(tile, OBSTRUCTION, sizeof tile);

    int row = 0;
    int column = 0;
    for (size_t i = 0; i < len; i++) {
        char byte = bytes[i];
        if (byte == '\n') {
            if (column > 0) {
                row++;
                column = 0;
            }
            continue;
        }
        if (byte == '\r') {
            continue;
        }
        if (column < board_width) {
            tile[(row + 1) * stride + column + 1] = value_of(byte);
        }
        column++;
    }
    board_height = column > 0 ? row + 1 : row;
}

/* Part 1: a damaged tile is repairable when its neighbours leave exactly one
 * shape. The directions a neighbour already reaches back along are required; the
 * ones an obstruction, the edge, or a finished neighbour rules out are impossible.
 */
static void repair(void)
{
    static int queue[MAX_CELLS];
    int top = 0;

    for (int cell = 0; cell < stride * (board_height + 2); cell++) {
        if (tile[cell] == DAMAGED) {
            queue[top++] = cell;
        }
    }

    while (top > 0) {
        int cell = queue[--top];
        if (tile[cell] != DAMAGED) {
            continue;
        }

        unsigned char need = 0;
        unsigned char ban = 0;

        /* Four neighbours, in order: up, right, down, left. */
        const int neighbour[4] = {cell - stride, cell + 1, cell + stride, cell - 1};
        const unsigned char bit[4] = {UP, RIGHT, DOWN, LEFT};
        const unsigned char back[4] = {DOWN, LEFT, UP, RIGHT};

        for (int d = 0; d < 4; d++) {
            unsigned char there = tile[neighbour[d]];
            if (there == OBSTRUCTION) {
                ban |= bit[d];
            } else if (there == DAMAGED) {
                continue;
            } else if (shape_mask[there] & back[d]) {
                need |= bit[d];
            } else {
                ban |= bit[d];
            }
        }

        unsigned char domain = fits[need << 4 | ban];
        if (domain == 0 || (domain & (unsigned char)(domain - 1)) != 0) {
            continue; /* more than one candidate left: still damaged */
        }

        unsigned char shape = 0;
        while (!((domain >> shape) & 1)) {
            shape++;
        }
        tile[cell] = shape;

        for (int d = 0; d < 4; d++) {
            if (tile[neighbour[d]] == DAMAGED) {
                queue[top++] = neighbour[d];
            }
        }
    }
}

/* Base time times 1 + row + 1000 * column, over every tile with a known shape. */
static unsigned long long print_time(void)
{
    unsigned long long total = 0;

    for (int row = 0; row < board_height; row++) {
        for (int column = 0; column < board_width; column++) {
            unsigned char shape = tile[(row + 1) * stride + column + 1];
            if (shape < DAMAGED) {
                total += base_us[shape] * (1 + (unsigned long long)row + 1000ull * (unsigned long long)column);
            }
        }
    }

    return total;
}

/* --------------------------------------------------------------------------
 * Part 2: finish the board so that every trace is one closed circuit.
 *
 * The rule part 1 used is necessary and nowhere near enough — on the real board
 * it leaves 1705 tiles. What is missing is global: the traces are one circuit, so
 * a connection that closes a loop while any tile is still undecided is wrong.
 * That single fact prunes the search to a few hundred nodes.
 * ------------------------------------------------------------------------ */

static unsigned char dom[MAX_CELLS];
static int parent[MAX_CELLS];
static int weight[MAX_CELLS];

struct link_step {
    int child;
    int was;
    int root;
    int old_weight;
};
static struct link_step links[MAX_TRAIL];
static int nlinks;

struct change_step {
    int cell;
    unsigned char was;
};
static struct change_step changes[MAX_TRAIL];
static int nchanges;

static int open_cells[MAX_CELLS];
static int nopen;
static int undecided;

static int queue[MAX_QUEUE];
static int qtop;

static int find_root(int cell)
{
    while (parent[cell] != cell) {
        cell = parent[cell];
    }
    return cell;
}

/* Record an edge both ends are certain of. Zero means it closed a loop, which is
 * only allowed once nothing is left to decide. */
static int link_edge(int cell, unsigned char bit)
{
    int step;
    unsigned char back;

    switch (bit) {
    case UP: back = DOWN; step = -stride; break;
    case DOWN: back = UP; step = stride; break;
    case RIGHT: back = LEFT; step = 1; break;
    default: back = RIGHT; step = -1; break;
    }

    int neighbour = cell + step;
    if (dom[neighbour] == 0 || (must[dom[neighbour]] & back) == 0) {
        return 1;
    }

    int left = find_root(cell);
    int right = find_root(neighbour);
    if (left == right) {
        return undecided == 0;
    }
    if (weight[left] < weight[right]) {
        int swap = left;
        left = right;
        right = swap;
    }

    links[nlinks].child = right;
    links[nlinks].was = parent[right];
    links[nlinks].root = left;
    links[nlinks].old_weight = weight[left];
    nlinks++;
    parent[right] = left;
    weight[left] += weight[right];
    return 1;
}

/* Link what is already certain before the search moves. Only the down and right
 * edges are walked, so each edge is seen from exactly one end and this pass cannot
 * mistake its own work for a loop. */
static int link_all(void)
{
    for (int cell = 0; cell < stride * (board_height + 2); cell++) {
        unsigned char certain = must[dom[cell]];
        if ((certain & DOWN) && !link_edge(cell, DOWN)) {
            return 0;
        }
        if ((certain & RIGHT) && !link_edge(cell, RIGHT)) {
            return 0;
        }
    }
    return 1;
}

static void undo(int mark_changes, int mark_links)
{
    while (nchanges > mark_changes) {
        struct change_step step = changes[--nchanges];
        if ((dom[step.cell] & (unsigned char)(dom[step.cell] - 1)) == 0 && dom[step.cell] != 0
            && (step.was & (unsigned char)(step.was - 1)) != 0) {
            undecided++;
        }
        dom[step.cell] = step.was;
    }
    while (nlinks > mark_links) {
        struct link_step step = links[--nlinks];
        parent[step.child] = step.was;
        weight[step.root] = step.old_weight;
    }
}

/* Cut a tile's domain down, recording what it takes to undo this. */
static int narrow(int cell, unsigned char domain)
{
    unsigned char was = dom[cell];
    changes[nchanges].cell = cell;
    changes[nchanges].was = was;
    nchanges++;
    dom[cell] = domain;

    if (was && (was & (unsigned char)(was - 1)) != 0
        && (domain & (unsigned char)(domain - 1)) == 0) {
        undecided--;
    }

    /* A direction this tile now must take, where the neighbour must take the
     * opposite one, is an edge decided for good. */
    unsigned char became = must[domain] & (unsigned char)~must[was];
    for (unsigned char bit = 1; bit < 16; bit <<= 1) {
        if ((became & bit) && !link_edge(cell, bit)) {
            return 0;
        }
    }
    return 1;
}

static int has_one_bit(unsigned char value)
{
    return value != 0 && (value & (unsigned char)(value - 1)) == 0;
}

/* Apply the local rule until nothing changes, draining the region above `base`. */
static int propagate(int base)
{
    while (qtop > base) {
        int cell = queue[--qtop];
        unsigned char was = dom[cell];
        if (was == 0) {
            continue;
        }

        const int neighbour[4] = {cell - stride, cell + 1, cell + stride, cell - 1};
        const unsigned char bit[4] = {UP, RIGHT, DOWN, LEFT};
        const unsigned char back[4] = {DOWN, LEFT, UP, RIGHT};

        unsigned char need = 0;
        unsigned char ban = 0;
        for (int d = 0; d < 4; d++) {
            unsigned char there = dom[neighbour[d]];
            if ((maybe[there] & back[d]) == 0) {
                ban |= bit[d];
            } else if (must[there] & back[d]) {
                need |= bit[d];
            }
        }

        unsigned char domain = was & fits[need << 4 | ban];
        if (domain == 0) {
            qtop = base;
            return 0;
        }
        if (domain == was) {
            continue;
        }
        if (!narrow(cell, domain)) {
            qtop = base;
            return 0;
        }
        for (int d = 0; d < 4; d++) {
            queue[qtop++] = neighbour[d];
        }
    }
    return 1;
}

/* Does every trace tile belong to the same group? */
static int one_loop(void)
{
    int only = -1;
    for (int cell = 0; cell < stride * (board_height + 2); cell++) {
        if (dom[cell] == 0) {
            continue;
        }
        int root = find_root(cell);
        if (only < 0) {
            only = root;
        } else if (only != root) {
            return 0;
        }
    }
    return 1;
}

static int branch(const int *seeds, int nseeds)
{
    int mark_changes = nchanges;
    int mark_links = nlinks;
    int base = qtop;

    for (int i = 0; i < nseeds; i++) {
        queue[qtop++] = seeds[i];
    }

    if (propagate(base)) {
        int choice = -1;
        int fewest = 7;

        for (int i = 0; i < nopen; i++) {
            unsigned char domain = dom[open_cells[i]];
            if (!has_one_bit(domain)) {
                int count = 0;
                for (int bit = 0; bit < 6; bit++) {
                    count += (domain >> bit) & 1;
                }
                if (count < fewest) {
                    fewest = count;
                    choice = open_cells[i];
                }
            }
        }

        if (choice < 0) {
            /* Every tile has a shape, and the cycle rule has already refused
             * every loop that closed too early. What is left is one loop. */
            return one_loop();
        }

        unsigned char domain = dom[choice];
        int seed[5] = {choice, choice - stride, choice + 1, choice + stride, choice - 1};

        for (unsigned char option = 1; option < 64; option <<= 1) {
            if ((domain & option) == 0) {
                continue;
            }
            int tried_changes = nchanges;
            int tried_links = nlinks;
            if (narrow(choice, option) && branch(seed, 5)) {
                return 1;
            }
            undo(tried_changes, tried_links);
        }
    }

    undo(mark_changes, mark_links);
    return 0;
}

/* Fill the board in. Returns 0 if there is no single closed loop. */
static int solve_loop(void)
{
    int cells = stride * (board_height + 2);

    memset(parent, 0, sizeof parent);
    nopen = 0;
    for (int cell = 0; cell < cells; cell++) {
        parent[cell] = cell;
        weight[cell] = 1;

        unsigned char shape = tile[cell];
        if (shape == DAMAGED) {
            dom[cell] = ALL_SHAPES;
        } else if (shape == OBSTRUCTION) {
            dom[cell] = 0;
        } else {
            dom[cell] = (unsigned char)(1u << shape);
        }

        if (!has_one_bit(dom[cell]) && dom[cell] != 0) {
            open_cells[nopen++] = cell;
        }
    }
    undecided = nopen;
    nchanges = 0;
    nlinks = 0;
    qtop = 0;

    static int seeds[MAX_CELLS];
    for (int i = 0; i < nopen; i++) {
        seeds[i] = open_cells[i];
    }

    if (!link_all() || !branch(seeds, nopen)) {
        return 0;
    }

    for (int cell = 0; cell < cells; cell++) {
        if (dom[cell] == 0) {
            continue;
        }
        if (!has_one_bit(dom[cell])) {
            return 0;
        }
        unsigned char shape = 0;
        while (!((dom[cell] >> shape) & 1)) {
            shape++;
        }
        tile[cell] = shape;
    }
    return 1;
}

/* The worked examples, with the totals the puzzle prints. Both parts of the tiny
 * board come from the puzzle too: it is already one closed loop around its `#`. */
static const struct {
    const char *raw;
    unsigned long long first;
    unsigned long long second;
} examples[] = {
    {"...#..\n......\nF...F.\nL..7..\n......\n...#..\n", 290521ull, 662985ull},
    {"F-7\n|#|\nL-J\n", 50104ull, 50104ull},
    {"..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n"
     ".....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........\n",
     1853455ull, 2663193ull},
};

static unsigned long long part1(const char *bytes, size_t len)
{
    load(bytes, len);
    repair();
    return print_time();
}

static int part2(const char *bytes, size_t len, unsigned long long *answer)
{
    load(bytes, len);
    repair();
    if (!solve_loop()) {
        return 0;
    }
    *answer = print_time();
    return 1;
}

static int check(void)
{
    int failed = 0;

    for (size_t i = 0; i < sizeof examples / sizeof examples[0]; i++) {
        size_t len = strlen(examples[i].raw);
        unsigned long long first = part1(examples[i].raw, len);
        if (first != examples[i].first) {
            printf("part 1 example %zu -> %llu (want %llu)\n", i, first, examples[i].first);
            failed = 1;
        }

        unsigned long long second = 0;
        if (!part2(examples[i].raw, len, &second) || second != examples[i].second) {
            printf("part 2 example %zu -> %llu (want %llu)\n", i, second, examples[i].second);
            failed = 1;
        }
    }

    puts(failed ? "WRONG" : "ok");
    return failed;
}

int main(int argc, char **argv)
{
    init_tables();

    if (argc > 1 && strcmp(argv[1], "--help") == 0) {
        puts("usage: day09 [--check | --bench]");
        return 0;
    }

    if (argc > 1 && strcmp(argv[1], "--check") == 0) {
        return check();
    }

    static char buf[MAX_BYTES];
    FILE *handle = fopen("inputs/day09.txt", "rb");
    if (handle == NULL) {
        perror("inputs/day09.txt");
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
        /* `clock_gettime` here ticks in whole microseconds, so time a batch of
         * solves and divide: a single one reads 0 otherwise. */
        const int batch = 100;
        double best = 1e9;
        for (int run = 0; run < 5; run++) {
            struct timespec started;
            struct timespec finished;
            clock_gettime(CLOCK_MONOTONIC, &started);
            for (int i = 0; i < batch; i++) {
                part1(buf, len);
            }
            clock_gettime(CLOCK_MONOTONIC, &finished);
            double took = ((double)(finished.tv_sec - started.tv_sec) * 1e3
                           + (double)(finished.tv_nsec - started.tv_nsec) / 1e6)
                          / batch;
            if (took < best) {
                best = took;
            }
        }
        printf("best %.1f µs per solve (part 1)\n", best * 1e3);

        unsigned long long answer = 0;
        best = 1e9;
        for (int run = 0; run < 3; run++) {
            struct timespec started;
            struct timespec finished;
            clock_gettime(CLOCK_MONOTONIC, &started);
            part2(buf, len, &answer);
            clock_gettime(CLOCK_MONOTONIC, &finished);
            double took = (double)(finished.tv_sec - started.tv_sec) * 1e3
                          + (double)(finished.tv_nsec - started.tv_nsec) / 1e6;
            if (took < best) {
                best = took;
            }
        }
        printf("best %.1f µs per solve (part 2)\n", best * 1e3);
        return 0;
    }

    unsigned long long first = part1(buf, len);
    unsigned long long second = 0;
    if (!part2(buf, len, &second)) {
        fputs("the mainboard cannot be repaired into a single loop\n", stderr);
        return 1;
    }

    printf("day 09  part 1: %llu  part 2: %llu\n", first, second);
    return 0;
}
