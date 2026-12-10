/* Day 10 in C: robots, shelters and one broadcast instruction at a time.
 *
 * Same rule as the other four implementations — the whole process, reading
 * inputs/day10.txt from the repository root, printing the same line — because a
 * comparison that quietly excludes file I/O or start-up compares nothing.
 *
 * Same algorithms as the Rust version: BFS distances plus a subset DP for part 1,
 * one automaton per crystal-isolated maze plus A* for part 2. What is C here, and
 * not Rust with different punctuation:
 *
 *   - The grid is one static `char` array in BSS, a region at a time. There is no
 *     allocation while parsing, and no struct-of-strings to walk: `grid[y][x]`
 *     is a byte because the puzzle input is ASCII.
 *   - Part 1's DP is a fixed `unsigned long long dp[1 << MAX_ROBOTS]`. The input
 *     has twelve robots, so 4096 states are touched; the array is sized for the
 *     rule this repository cares about rather than for this one input.
 *   - The A* open list is a hand-written binary heap that grows with `realloc`,
 *     and the visited table is open addressing over a static key/value array.
 *     Both are a page of code, which is the honest price of no library.
 *   - `unsigned short` holds a local state index: a component here is at most
 *     1151 cells, well inside 65535, and halving the transition table matters
 *     more than the theoretical 65k-cell component that never occurs.
 *
 * Build: cc -std=c11 -O3 -march=native -Wall -Wextra -o target/day10 c/day10.c
 */

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define MAX_BYTES (1u << 20)
#define MAX_H 128
#define MAX_W 160
#define MAX_CELLS (MAX_H * MAX_W)
#define MAX_ROBOTS 20
#define MAX_COMPONENTS 16

#define UNREACHABLE (1ULL << 60)

/* Up, down, left, right — the order every automaton is indexed by. */
static const int STEP_X[4] = {0, 0, -1, 1};
static const int STEP_Y[4] = {-1, 1, 0, 0};

static char grid[MAX_H][MAX_W];

/* ------------------------------------------------------------------ */
/* Parsing: a cursor over the input that hands back one region at a time. */

typedef struct {
    const char *buf;
    size_t len;
    size_t pos;
} Cursor;

/* One line, without its newline or a trailing carriage return. -1 is end. */
static int read_line(Cursor *cursor, const char **line)
{
    if (cursor->pos >= cursor->len) {
        return -1;
    }

    size_t start = cursor->pos;
    size_t end = start;
    while (end < cursor->len && cursor->buf[end] != '\n') {
        end++;
    }

    size_t length = end - start;
    if (length > 0 && cursor->buf[start + length - 1] == '\r') {
        length--;
    }

    *line = cursor->buf + start;
    cursor->pos = end < cursor->len ? end + 1 : end;
    return (int)length;
}

/* Fill `grid` with the next non-empty block of lines. 0 means no region left. */
static int next_region(Cursor *cursor, int *height, int *width)
{
    const char *line;
    int length;

    do {
        length = read_line(cursor, &line);
    } while (length == 0);
    if (length < 0) {
        return 0;
    }

    *width = length > MAX_W ? MAX_W : length;
    *height = 0;

    for (;;) {
        if (*height >= MAX_H) {
            fputs("region is taller than MAX_H\n", stderr);
            exit(1);
        }

        /* Pad a short row with `#`: the same bargain day 9 made, so a paste that
         * lost a trailing `.` cannot shear every later row. */
        for (int x = 0; x < *width; x++) {
            grid[*height][x] = x < length ? line[x] : '#';
        }
        (*height)++;

        length = read_line(cursor, &line);
        if (length <= 0) {
            break;
        }
    }

    return 1;
}

static int walkable(int y, int x)
{
    return grid[y][x] != '#';
}

/* ------------------------------------------------------------------ */
/* Part 1: shortest distances, then the cheapest robot/shelter pairing. */

static int popcount(unsigned mask)
{
    int count = 0;
    while (mask != 0) {
        mask &= mask - 1;
        count++;
    }
    return count;
}

static int robot_x[MAX_ROBOTS], robot_y[MAX_ROBOTS];
static int shelter_x[MAX_ROBOTS], shelter_y[MAX_ROBOTS];

static int distance[MAX_CELLS];
static int queue_cells[MAX_CELLS];

static unsigned long long cost[MAX_ROBOTS][MAX_ROBOTS];
static unsigned long long dp[1ull << MAX_ROBOTS];

static unsigned long long part1_region(int height, int width)
{
    int robots = 0;
    int shelters = 0;

    for (int y = 0; y < height; y++) {
        for (int x = 0; x < width; x++) {
            if (grid[y][x] == '@') {
                robot_x[robots] = x;
                robot_y[robots] = y;
                robots++;
            } else if (grid[y][x] == 'S') {
                shelter_x[shelters] = x;
                shelter_y[shelters] = y;
                shelters++;
            }
        }
    }
    if (robots != shelters || robots == 0 || robots > MAX_ROBOTS) {
        fputs("a region does not have matching robot and shelter counts\n", stderr);
        exit(1);
    }

    for (int i = 0; i < robots; i++) {
        for (int cell = 0; cell < height * width; cell++) {
            distance[cell] = -1;
        }

        int start = robot_y[i] * width + robot_x[i];
        distance[start] = 0;
        queue_cells[0] = start;
        int head = 0;
        int tail = 1;

        while (head < tail) {
            int cell = queue_cells[head++];
            int x = cell % width;
            int y = cell / width;

            for (int direction = 0; direction < 4; direction++) {
                int nx = x + STEP_X[direction];
                int ny = y + STEP_Y[direction];
                if (nx < 0 || ny < 0 || nx >= width || ny >= height || !walkable(ny, nx)) {
                    continue;
                }
                int next = ny * width + nx;
                if (distance[next] == -1) {
                    distance[next] = distance[cell] + 1;
                    queue_cells[tail++] = next;
                }
            }
        }

        for (int j = 0; j < shelters; j++) {
            int steps = distance[shelter_y[j] * width + shelter_x[j]];
            cost[i][j] = steps < 0 ? UNREACHABLE : (unsigned long long)steps;
        }
    }

    /* best[mask] is the cost of filling the shelters in mask with the first
     * popcount(mask) robots. One forward pass: every transition adds a shelter,
     * so a mask is a source before it can be a target. */
    unsigned full = 1u << robots;
    for (unsigned mask = 0; mask < full; mask++) {
        dp[mask] = UNREACHABLE;
    }
    dp[0] = 0;

    for (unsigned mask = 0; mask < full; mask++) {
        int robot = popcount(mask);
        if (robot == robots || dp[mask] == UNREACHABLE) {
            continue;
        }
        for (int shelter = 0; shelter < robots; shelter++) {
            if (mask & (1u << shelter)) {
                continue;
            }
            unsigned next = mask | (1u << shelter);
            unsigned long long total = dp[mask] + cost[robot][shelter];
            if (total < dp[next]) {
                dp[next] = total;
            }
        }
    }

    return dp[full - 1];
}

/* ------------------------------------------------------------------ */
/* Part 2: one automaton per isolated robot, then A* over their product. */

static int comp_size[MAX_COMPONENTS];
static int comp_start[MAX_COMPONENTS];
static int comp_goal[MAX_COMPONENTS];
static unsigned short comp_trans[MAX_COMPONENTS][4 * MAX_CELLS];
static unsigned short comp_dist[MAX_COMPONENTS][MAX_CELLS];

static unsigned char visited[MAX_CELLS];
static int local_index[MAX_CELLS];
static int members[MAX_CELLS];
static int fill_stack[MAX_CELLS];
static int fill_queue[MAX_CELLS];

static int build_automata(int height, int width, int *count)
{
    int cells = height * width;
    for (int cell = 0; cell < cells; cell++) {
        visited[cell] = 0;
    }

    int comps = 0;
    for (int seed = 0; seed < cells; seed++) {
        int sx = seed % width;
        int sy = seed / width;
        if (!walkable(sy, sx) || visited[seed]) {
            continue;
        }
        if (comps >= MAX_COMPONENTS) {
            fputs("more components than MAX_COMPONENTS\n", stderr);
            exit(1);
        }

        int size = 0;
        int top = 0;
        fill_stack[top++] = seed;
        visited[seed] = 1;

        while (top > 0) {
            int cell = fill_stack[--top];
            members[size++] = cell;
            int x = cell % width;
            int y = cell / width;

            for (int direction = 0; direction < 4; direction++) {
                int nx = x + STEP_X[direction];
                int ny = y + STEP_Y[direction];
                if (nx < 0 || ny < 0 || nx >= width || ny >= height || !walkable(ny, nx)) {
                    continue;
                }
                int next = ny * width + nx;
                if (!visited[next]) {
                    visited[next] = 1;
                    fill_stack[top++] = next;
                }
            }
        }

        /* Absolute cell -> local state. Only the members are reset; the rest of
         * the table can stay whatever it was, because no lookup escapes the
         * component. */
        for (int i = 0; i < size; i++) {
            local_index[members[i]] = i;
        }

        int start = -1;
        int goal = -1;
        for (int i = 0; i < size; i++) {
            int cell = members[i];
            char cell_char = grid[cell / width][cell % width];
            if (cell_char == '@') {
                start = i;
            } else if (cell_char == 'S') {
                goal = i;
            }
        }
        if (start < 0 || goal < 0) {
            fputs("a component without exactly one robot and one shelter\n", stderr);
            exit(1);
        }

        for (int i = 0; i < size; i++) {
            int cell = members[i];
            int x = cell % width;
            int y = cell / width;
            for (int direction = 0; direction < 4; direction++) {
                int nx = x + STEP_X[direction];
                int ny = y + STEP_Y[direction];
                int next;
                if (nx >= 0 && ny >= 0 && nx < width && ny < height && walkable(ny, nx)) {
                    next = local_index[ny * width + nx];
                } else {
                    next = i; /* A blocked instruction is a wait. */
                }
                comp_trans[comps][i * 4 + direction] = (unsigned short)next;
            }
        }

        for (int i = 0; i < size; i++) {
            comp_dist[comps][i] = 0xffff;
        }
        comp_dist[comps][goal] = 0;
        fill_queue[0] = goal;
        int head = 0;
        int tail = 1;
        while (head < tail) {
            int state = fill_queue[head++];
            int cell = members[state];
            int x = cell % width;
            int y = cell / width;
            for (int direction = 0; direction < 4; direction++) {
                int nx = x + STEP_X[direction];
                int ny = y + STEP_Y[direction];
                if (nx < 0 || ny < 0 || nx >= width || ny >= height || !walkable(ny, nx)) {
                    continue;
                }
                int next = local_index[ny * width + nx];
                if (comp_dist[comps][next] == 0xffff) {
                    comp_dist[comps][next] = (unsigned short)(comp_dist[comps][state] + 1);
                    fill_queue[tail++] = next;
                }
            }
        }

        comp_size[comps] = size;
        comp_start[comps] = start;
        comp_goal[comps] = goal;
        comps++;
    }

    *count = comps;
    return comps;
}

/* ---- open addressing: packed state -> best g ---- */

#define HASH_BITS 21
#define HASH_SIZE (1u << HASH_BITS)
#define HASH_MASK (HASH_SIZE - 1)
#define HASH_EMPTY UINT64_MAX

static uint64_t hash_key[HASH_SIZE];
static uint32_t hash_value[HASH_SIZE];

static uint64_t mix(uint64_t value)
{
    value += 0x9e3779b97f4a7c15ULL;
    value = (value ^ (value >> 30)) * 0xbf58476d1ce4e5b9ULL;
    value = (value ^ (value >> 27)) * 0x94d049bb133111ebULL;
    return value ^ (value >> 31);
}

static void hash_reset(void)
{
    memset(hash_key, 0xff, sizeof hash_key);
}

static int hash_get(uint64_t key, uint32_t *value)
{
    size_t slot = (size_t)mix(key) & HASH_MASK;
    while (hash_key[slot] != HASH_EMPTY) {
        if (hash_key[slot] == key) {
            *value = hash_value[slot];
            return 1;
        }
        slot = (slot + 1) & HASH_MASK;
    }
    return 0;
}

static void hash_put(uint64_t key, uint32_t value)
{
    size_t slot = (size_t)mix(key) & HASH_MASK;
    while (hash_key[slot] != HASH_EMPTY && hash_key[slot] != key) {
        slot = (slot + 1) & HASH_MASK;
    }
    hash_key[slot] = key;
    hash_value[slot] = value;
}

/* ---- binary heap, smallest f first ---- */

typedef struct {
    uint32_t f;
    uint32_t g;
    uint64_t key;
} Node;

static Node *heap_nodes;
static size_t heap_length;
static size_t heap_capacity;

static int node_before(Node a, Node b)
{
    if (a.f != b.f) {
        return a.f < b.f;
    }
    if (a.g != b.g) {
        return a.g < b.g;
    }
    return a.key < b.key;
}

static void heap_push(Node node)
{
    if (heap_length == heap_capacity) {
        size_t grown = heap_capacity == 0 ? 1024 : heap_capacity * 2;
        Node *bigger = realloc(heap_nodes, grown * sizeof *bigger);
        if (bigger == NULL) {
            fputs("out of memory for the open list\n", stderr);
            exit(1);
        }
        heap_nodes = bigger;
        heap_capacity = grown;
    }

    size_t at = heap_length++;
    heap_nodes[at] = node;
    while (at > 0) {
        size_t parent = (at - 1) / 2;
        if (!node_before(heap_nodes[at], heap_nodes[parent])) {
            break;
        }
        Node swap = heap_nodes[at];
        heap_nodes[at] = heap_nodes[parent];
        heap_nodes[parent] = swap;
        at = parent;
    }
}

static Node heap_pop(void)
{
    Node top = heap_nodes[0];
    heap_length--;
    if (heap_length > 0) {
        heap_nodes[0] = heap_nodes[heap_length];
        size_t at = 0;
        for (;;) {
            size_t left = at * 2 + 1;
            size_t right = left + 1;
            size_t smallest = at;
            if (left < heap_length && node_before(heap_nodes[left], heap_nodes[smallest])) {
                smallest = left;
            }
            if (right < heap_length && node_before(heap_nodes[right], heap_nodes[smallest])) {
                smallest = right;
            }
            if (smallest == at) {
                break;
            }
            Node swap = heap_nodes[at];
            heap_nodes[at] = heap_nodes[smallest];
            heap_nodes[smallest] = swap;
            at = smallest;
        }
    }
    return top;
}

static int bits_for(int states)
{
    int bits = 0;
    for (int size = states - 1; size > 0; size >>= 1) {
        bits++;
    }
    return bits;
}

static int shifts[MAX_COMPONENTS];
static uint64_t masks[MAX_COMPONENTS];

static int state_of(uint64_t key, int index)
{
    return (int)((key >> shifts[index]) & masks[index]);
}

static uint32_t heuristic(uint64_t key, int comps)
{
    uint32_t worst = 0;
    for (int i = 0; i < comps; i++) {
        uint32_t distance = comp_dist[i][state_of(key, i)];
        if (distance > worst) {
            worst = distance;
        }
    }
    return worst;
}

static uint64_t broadcast(int comps)
{
    int shift = 0;
    for (int i = 0; i < comps; i++) {
        int bits = bits_for(comp_size[i]);
        shifts[i] = shift;
        masks[i] = bits == 0 ? 0 : (1ULL << bits) - 1;
        shift += bits;
    }
    if (shift > 64) {
        fputs("the product state does not fit in a uint64\n", stderr);
        exit(1);
    }

    uint64_t start = 0;
    uint64_t goal = 0;
    for (int i = 0; i < comps; i++) {
        start |= (uint64_t)comp_start[i] << shifts[i];
        goal |= (uint64_t)comp_goal[i] << shifts[i];
    }

    hash_reset();
    heap_length = 0;
    hash_put(start, 0);
    heap_push((Node){heuristic(start, comps), 0, start});

    while (heap_length > 0) {
        Node here = heap_pop();
        uint32_t known;
        if (!hash_get(here.key, &known) || known != here.g) {
            continue;
        }
        if (here.key == goal) {
            return here.g;
        }

        uint64_t next[4] = {0, 0, 0, 0};
        uint32_t floor[4] = {0, 0, 0, 0};
        for (int i = 0; i < comps; i++) {
            int from = state_of(here.key, i) * 4;
            for (int direction = 0; direction < 4; direction++) {
                int to = comp_trans[i][from + direction];
                next[direction] |= (uint64_t)to << shifts[i];
                if (comp_dist[i][to] > floor[direction]) {
                    floor[direction] = comp_dist[i][to];
                }
            }
        }

        uint32_t spent = here.g + 1;
        for (int direction = 0; direction < 4; direction++) {
            if (hash_get(next[direction], &known) && known <= spent) {
                continue;
            }
            hash_put(next[direction], spent);
            heap_push((Node){spent + floor[direction], spent, next[direction]});
        }
    }

    fputs("no broadcast word parks every robot\n", stderr);
    exit(1);
}

static unsigned long long part2_region(int height, int width)
{
    int comps = 0;
    build_automata(height, width, &comps);
    return broadcast(comps);
}

/* ------------------------------------------------------------------ */

static unsigned long long part1_all(const char *buf, size_t len)
{
    Cursor cursor = {buf, len, 0};
    int height;
    int width;
    unsigned long long product = 1;

    while (next_region(&cursor, &height, &width)) {
        product *= part1_region(height, width);
    }
    return product;
}

static unsigned long long part2_all(const char *buf, size_t len)
{
    Cursor cursor = {buf, len, 0};
    int height;
    int width;
    unsigned long long product = 1;

    while (next_region(&cursor, &height, &width)) {
        product *= part2_region(height, width);
    }
    return product;
}

/* The three worked regions, with both parts' totals from the puzzle. */
static const char example[] =
    "###################\n"
    "#@#...#@....#@....#\n"
    "#.#.#.#.###.#.#####\n"
    "#...#.#.#.#.#.#...#\n"
    "#.#####.#.#.#.#.#.#\n"
    "#....S#...#S#...#S#\n"
    "###################\n"
    "\n"
    "#########################\n"
    "#@..#.#@....#@..#.#@....#\n"
    "#.###.#.#####.#.#.#####.#\n"
    "#.....#.#...#.#.#.#.#...#\n"
    "#####.#.#.###.###.#.#.###\n"
    "#....S#....S#....S#....S#\n"
    "#########################\n"
    "\n"
    "#########################\n"
    "#@..#...#@....#.#@......#\n"
    "#.#.#.#.#.#####.#.#.#####\n"
    "#.#...#.#.#.....#.#.....#\n"
    "#.#######.#.###.#.#####.#\n"
    "#...#...#.#...#.#.#...#.#\n"
    "#.#.#.###.###.#.#.###.#.#\n"
    "#.#....S#.....#S#...#..S#\n"
    "#########################\n";

static int check(void)
{
    static const unsigned long long want[3][2] = {
        {28, 21},
        {36, 16},
        {48, 34},
    };

    Cursor cursor = {example, sizeof example - 1, 0};
    int height;
    int width;
    int region = 0;
    int problems = 0;
    unsigned long long first = 1;
    unsigned long long second = 1;

    while (next_region(&cursor, &height, &width)) {
        unsigned long long a = part1_region(height, width);
        unsigned long long b = part2_region(height, width);
        first *= a;
        second *= b;

        if (region < 3 && (a != want[region][0] || b != want[region][1])) {
            printf("region %d -> %llu, %llu (want %llu, %llu)\n",
                   region + 1, a, b, want[region][0], want[region][1]);
            problems++;
        }
        region++;
    }

    if (first != 48384) {
        printf("part 1 example -> %llu (want 48384)\n", first);
        problems++;
    }
    if (second != 11424) {
        printf("part 2 example -> %llu (want 11424)\n", second);
        problems++;
    }

    if (problems == 0) {
        puts("ok");
    }
    return problems == 0 ? 0 : 1;
}

static double now_us(void)
{
    struct timespec value;
    clock_gettime(CLOCK_MONOTONIC, &value);
    return (double)value.tv_sec * 1e6 + (double)value.tv_nsec / 1e3;
}

int main(int argc, char **argv)
{
    if (argc > 1 && strcmp(argv[1], "--help") == 0) {
        puts("usage: day10 [--check | --bench]");
        return 0;
    }

    if (argc > 1 && strcmp(argv[1], "--check") == 0) {
        return check();
    }

    static char buf[MAX_BYTES];
    FILE *handle = fopen("inputs/day10.txt", "rb");
    if (handle == NULL) {
        perror("inputs/day10.txt");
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
        /* Part 1 is microseconds and `clock_gettime` only resolves whole ones,
         * so time a batch and divide. Part 2 is milliseconds and can be timed
         * one solve at a time. The volatile sink stops clang from deciding the
         * solves do nothing and hoisting them out of the loop. */
        static volatile unsigned long long sink;
        const int batch = 20;
        double best = 1e9;
        for (int run = 0; run < 5; run++) {
            double started = now_us();
            for (int i = 0; i < batch; i++) {
                sink += part1_all(buf, len);
            }
            double took = (now_us() - started) / batch;
            if (took < best) {
                best = took;
            }
        }
        printf("best %.1f µs per solve (part 1)\n", best);

        best = 1e9;
        for (int run = 0; run < 5; run++) {
            double started = now_us();
            sink += part2_all(buf, len);
            double took = now_us() - started;
            if (took < best) {
                best = took;
            }
        }
        printf("best %.1f µs per solve (part 2)\n", best);
        return 0;
    }

    unsigned long long first = part1_all(buf, len);
    unsigned long long second = part2_all(buf, len);
    printf("day 10  part 1: %llu  part 2: %llu\n", first, second);

    free(heap_nodes);
    return 0;
}
