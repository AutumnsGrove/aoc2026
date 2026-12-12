/* Day 12 in C: the yardstick.
 *
 * Same rule as the other four implementations: the whole process, reading
 * inputs/day12.txt from the repository root, printing the same line as they do.
 * Same algorithm as the Rust version on purpose — each room type is summarised by
 * the distances between its four doorways, composed one level at a time from the
 * 19x19 grid of blocks below it — so diffing this file against
 * rust/src/days/day12.rs shows the two languages.
 *
 * Things that are C here, and not Rust with different punctuation:
 *
 *   - Every table is a `static` array sized by a `#define`, so a solve allocates
 *     nothing at all: 36 rooms of 19x19 bytes, the level matrices, the search
 *     distance array and the heap all live in BSS.
 *   - `doorway_distances` takes the floor plan as a `const unsigned char *` and
 *     returns distances through a `doors[4][4]` parameter, because C has no tuple
 *     to return and no `Vec` to hand back.
 *   - The priority queue is written out: two parallel arrays of (key, value) and
 *     a sift up/down each. C has no standard dictionary and `qsort` per level
 *     would cost more than the search it sorts for.
 *   - `unsigned long long` is the distance type, and `FAR` is a quarter of its
 *     range so that adding a level's worth of steps cannot wrap it.
 *   - A missing line from the file exits rather than returning an Option, because
 *     a truncated paste is not something a slab of static buffers can report.
 *
 * Build: cc -std=c11 -O3 -march=native -Wall -Wextra -o target/day12 c/day12.c
 */

#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define MAX_BYTES (1u << 20)
/* Rooms are 19x19 in both the schematic and its worked example is 5x5, so 32 is
 * room to spare rather than a measured size. */
#define MAX_SIDE 32
#define MAX_ROOMS 64
#define MAX_CELLS (MAX_SIDE * MAX_SIDE)
#define MAX_NODES (MAX_CELLS * 4)
#define MAX_HEAP (MAX_NODES * 8)

#define FAR (~0ull / 4)

/* The file on disk, and every buffer one solve needs. */
static char raw[MAX_BYTES];
static unsigned char name_index[128];
static unsigned char layouts[MAX_ROOMS][MAX_CELLS];
static unsigned char floors[MAX_ROOMS][MAX_CELLS];
static unsigned char layout_scratch[MAX_CELLS];
static unsigned char floor_scratch[MAX_CELLS];
static unsigned room_count;
static unsigned side;
static unsigned start;

/* The summary of a block: level[kind][from][to]. */
static unsigned long long level[MAX_ROOMS][4][4];
static unsigned long long above[MAX_ROOMS][4][4];

/* One room's floor, and one composed level's graph. */
static unsigned room_steps[MAX_CELLS];
static unsigned room_queue[MAX_CELLS];
static unsigned long long node_distance[MAX_NODES];

/* A binary min-heap of (key, value), value being a node index. */
static unsigned long long heap_key[MAX_HEAP];
static unsigned heap_value[MAX_HEAP];
static unsigned heap_size;

/* Where each doorway is on a grid, as a step. Indexed by side: up, down, left,
 * right — an order in which the opposite side is `door ^ 1`. */
static const int STEP[4][2] = {{-1, 0}, {1, 0}, {0, -1}, {0, 1}};

#define NO_LINE ((size_t)-1)

static volatile unsigned long long sink;

/* The next line of input, from *from and *length long. The newline and a trailing
 * \r are not part of it. Returns NO_LINE at the end of the file, which an empty
 * line (0) does not, so a blank separator is not mistaken for the end. */
static size_t next_line(const char *input, size_t len, size_t *at, size_t *from)
{
    if (*at >= len) {
        return NO_LINE;
    }

    size_t begin = *at;
    size_t end = begin;
    while (end < len && input[end] != '\n') {
        end++;
    }
    *at = end < len ? end + 1 : len;

    size_t length = end - begin;
    if (length > 0 && input[begin + length - 1] == '\r') {
        length--;
    }

    *from = begin;
    return length;
}

static size_t next_non_empty(const char *input, size_t len, size_t *at, size_t *from)
{
    for (;;) {
        size_t length = next_line(input, len, at, from);
        if (length == NO_LINE) {
            fputs("the schematic ends in the middle of a room\n", stderr);
            exit(1);
        }
        if (length != 0) {
            return length;
        }
    }
}

/* Read every room: a header, a blank line, the name grid, a blank line, the wall
 * diagram. The first block is what measures `side`, so its first row is read
 * before the number of rows is known. */
static void parse(const char *input, size_t len)
{
    memset(name_index, 0xff, sizeof name_index);
    room_count = 0;
    side = 0;

    size_t at = 0;
    size_t from;

    for (;;) {
        size_t length = next_line(input, len, &at, &from);
        if (length == NO_LINE) {
            break;
        }
        if (length < 7 || memcmp(input + from, "Room \"", 6) != 0) {
            continue;
        }
        unsigned char name = (unsigned char)input[from + 6];

        size_t got = 0;
        while (got == 0 || got < (size_t)side * side) {
            size_t row;
            size_t row_length = next_non_empty(input, len, &at, &row);
            if (side == 0) {
                side = (unsigned)row_length;
            }
            memcpy(layout_scratch + got, input + row, row_length);
            got += row_length;
        }

        got = 0;
        while (got == 0 || got < (size_t)side * side) {
            size_t row;
            size_t row_length = next_non_empty(input, len, &at, &row);
            memcpy(floor_scratch + got, input + row, row_length);
            got += row_length;
        }

        if (name_index[name] == 0xff) {
            name_index[name] = (unsigned char)room_count;
            memcpy(layouts[room_count], layout_scratch, (size_t)side * side);
            memcpy(floors[room_count], floor_scratch, (size_t)side * side);
            room_count++;
        }
    }

    start = name_index[(unsigned char)'T'];
}

static void heap_push(unsigned long long key, unsigned value)
{
    unsigned at = heap_size++;

    if (heap_size > MAX_HEAP) {
        fputs("heap overflow\n", stderr);
        exit(1);
    }

    while (at > 0) {
        unsigned parent = (at - 1) / 2;
        if (heap_key[parent] <= key) {
            break;
        }
        heap_key[at] = heap_key[parent];
        heap_value[at] = heap_value[parent];
        at = parent;
    }

    heap_key[at] = key;
    heap_value[at] = value;
}

static unsigned heap_pop(unsigned long long *key)
{
    *key = heap_key[0];

    unsigned value = heap_value[0];
    unsigned last = --heap_size;

    if (last > 0) {
        unsigned long long last_key = heap_key[last];
        unsigned last_value = heap_value[last];
        unsigned at = 0;

        for (;;) {
            unsigned child = 2 * at + 1;
            if (child >= last) {
                break;
            }
            if (child + 1 < last && heap_key[child + 1] < heap_key[child]) {
                child++;
            }
            if (heap_key[child] >= last_key) {
                break;
            }
            heap_key[at] = heap_key[child];
            heap_value[at] = heap_value[child];
            at = child;
        }

        heap_key[at] = last_key;
        heap_value[at] = last_value;
    }

    return value;
}

/* Distances between one mundane room's four doorways, from four breadth-first
 * searches over its floor. A doorway that cannot reach another stays `FAR`: most
 * rooms connect only two or three of their sides. */
static void doorway_distances(const unsigned char *floor, unsigned long long doors[4][4])
{
    unsigned middle = side / 2;
    unsigned doorway[4][2] = {
        {0, middle},
        {side - 1, middle},
        {middle, 0},
        {middle, side - 1},
    };

    for (unsigned from = 0; from < 4; from++) {
        unsigned cells = side * side;
        for (unsigned i = 0; i < cells; i++) {
            room_steps[i] = UINT_MAX;
        }

        unsigned head = 0;
        unsigned tail = 0;
        unsigned first = doorway[from][0] * side + doorway[from][1];
        room_steps[first] = 0;
        room_queue[tail++] = first;

        while (head < tail) {
            unsigned here = room_queue[head++];
            unsigned here_row = here / side;
            unsigned here_column = here % side;
            unsigned next_steps = room_steps[here] + 1;

            for (int d = 0; d < 4; d++) {
                int next_row = (int)here_row + STEP[d][0];
                int next_column = (int)here_column + STEP[d][1];
                if (next_row < 0 || next_column < 0 || next_row >= (int)side ||
                    next_column >= (int)side) {
                    continue;
                }
                unsigned next = (unsigned)next_row * side + (unsigned)next_column;
                if (floor[next] != '.' || room_steps[next] != UINT_MAX) {
                    continue;
                }
                room_steps[next] = next_steps;
                room_queue[tail++] = next;
            }
        }

        for (unsigned to = 0; to < 4; to++) {
            unsigned target = doorway[to][0] * side + doorway[to][1];
            doors[from][to] = room_steps[target] == UINT_MAX ? FAR : room_steps[target];
        }
    }
}

/* One level up: a shortest-path search over each room's side x side grid of
 * blocks, where walking inside a block costs what the level below says and
 * crossing a doorway costs one step. The block's own four doorways are the middle
 * child's, which is the middle of the middle row of the whole block. */
static void one_level_up(void)
{
    unsigned nodes = side * side * 4;
    unsigned middle = side / 2;
    unsigned doorway[4] = {
        middle * 4,                              /* up */
        ((side - 1) * side + middle) * 4 + 1,    /* down */
        (middle * side) * 4 + 2,                 /* left */
        (middle * side + side - 1) * 4 + 3,      /* right */
    };

    for (unsigned kind = 0; kind < room_count; kind++) {
        const unsigned char *layout = layouts[kind];

        for (unsigned from = 0; from < 4; from++) {
            for (unsigned i = 0; i < nodes; i++) {
                node_distance[i] = FAR;
            }
            heap_size = 0;

            unsigned source = doorway[from];
            node_distance[source] = 0;
            heap_push(0, source);

            while (heap_size > 0) {
                unsigned long long steps;
                unsigned node = heap_pop(&steps);
                if (steps > node_distance[node]) {
                    continue;
                }

                unsigned door = node % 4;
                unsigned cell = node / 4;
                unsigned row = cell / side;
                unsigned column = cell % side;
                const unsigned long long(*inside)[4] = level[name_index[layout[cell]]];

                for (unsigned to = 0; to < 4; to++) {
                    unsigned long long cost = inside[door][to];
                    if (cost == FAR) {
                        continue;
                    }
                    unsigned next = cell * 4 + to;
                    unsigned long long reached = steps + cost;
                    if (reached < node_distance[next]) {
                        node_distance[next] = reached;
                        heap_push(reached, next);
                    }
                }

                int next_row = (int)row + STEP[door][0];
                int next_column = (int)column + STEP[door][1];
                if (next_row < 0 || next_column < 0 || next_row >= (int)side ||
                    next_column >= (int)side) {
                    continue;
                }
                unsigned next =
                    ((unsigned)next_row * side + (unsigned)next_column) * 4 + (door ^ 1);
                unsigned long long reached = steps + 1;
                if (reached < node_distance[next]) {
                    node_distance[next] = reached;
                    heap_push(reached, next);
                }
            }

            for (unsigned to = 0; to < 4; to++) {
                above[kind][from][to] = node_distance[doorway[to]];
            }
        }
    }

    memcpy(level, above, sizeof level);
}

/* Fewest steps from the leftmost column to the rightmost, after `expansions`
 * recursive expansions of room T. No expansion at all is already level 2 — T's
 * name grid, deployed — so the number of composition steps is one more. */
static unsigned long long across(const char *input, size_t len, unsigned expansions)
{
    parse(input, len);

    for (unsigned kind = 0; kind < room_count; kind++) {
        doorway_distances(floors[kind], level[kind]);
    }

    for (unsigned e = 0; e <= expansions; e++) {
        one_level_up();
    }

    return level[start][2][3];
}

static unsigned long long part1(const char *input, size_t len)
{
    return across(input, len, 8);
}

/* The worked example, and both of its stated answers: 40 steps before any
 * recursive expansion, and 19 472 200 after eight. */
static const char EXAMPLE[] =
    "Room \"T\":\n\n92tt9\n2929t\nTTt2T\nttt29\n99t9t\n\n##.##\n##..#\n..#..\n#...#\n##.##\n"
    "\nRoom \"t\":\n\nt9tt9\n9t2tt\nt9t9t\ntt22t\n9tt29\n\n##.##\n##..#\n..#..\n#..##\n##.##\n"
    "\nRoom \"9\":\n\n92229\nttt9t\nt2ttt\nt9t29\n9tt9t\n\n##.##\n###.#\n..#..\n#.###\n##.##\n"
    "\nRoom \"2\":\n\n92299\n222t2\n222t2\n9t222\n29229\n\n##.##\n#..##\n..#..\n##..#\n##.##\n";

static int check(void)
{
    int failed = 0;

    unsigned long long steps = across(EXAMPLE, sizeof EXAMPLE - 1, 0);
    if (steps != 40) {
        printf("0 expansions -> %llu (want 40)\n", steps);
        failed = 1;
    }

    steps = across(EXAMPLE, sizeof EXAMPLE - 1, 8);
    if (steps != 19472200) {
        printf("8 expansions -> %llu (want 19472200)\n", steps);
        failed = 1;
    }

    if (side != 5 || room_count != 4) {
        printf("example parsed as side %u, %u rooms (want 5, 4)\n", side, room_count);
        failed = 1;
    }

    puts(failed ? "WRONG" : "ok");
    return failed;
}

static void report(const char *input, size_t len)
{
    /* Day 12 has no part 2: the puzzle's second page is the epilogue, with no
     * question in it, so an em dash goes where the other days print an answer. */
    printf("day 12  part 1: %llu  part 2: \xe2\x80\x94\n", part1(input, len));
}

static double best_us_per_solve(const char *input, size_t len)
{
    double best = -1.0;

    /* A solve is milliseconds, so one per measurement is plenty and 20 runs is
     * 300 ms of wall clock rather than a minute. */
    for (int run = 0; run < 20; run++) {
        struct timespec t0, t1;

        clock_gettime(CLOCK_MONOTONIC, &t0);
        sink = part1(input, len);
        clock_gettime(CLOCK_MONOTONIC, &t1);

        double us = (double)(t1.tv_sec - t0.tv_sec) * 1e6 +
                    (double)(t1.tv_nsec - t0.tv_nsec) / 1e3;

        if (best < 0.0 || us < best) {
            best = us;
        }
    }

    return best;
}

int main(int argc, char **argv)
{
    if (argc > 1 && strcmp(argv[1], "--help") == 0) {
        fputs("usage: day12 [--check | --bench]\n", stdout);
        return 0;
    }

    if (argc > 1 && strcmp(argv[1], "--check") == 0) {
        return check();
    }

    FILE *handle = fopen("inputs/day12.txt", "rb");
    if (handle == NULL) {
        perror("inputs/day12.txt");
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
        printf("best %.1f µs per solve (part 1)\n", best_us_per_solve(raw, len));
        return 0;
    }

    report(raw, len);
    return 0;
}
