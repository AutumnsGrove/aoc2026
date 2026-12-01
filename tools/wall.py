#!/usr/bin/env python3
"""Time a command from the outside, the way the rule means it.

    tools/wall.py [-n RUNS] [--csv] -- command [args...]

Spawns the command RUNS times, timing each run from just before the fork to
just after the exit, and reports the best and the median in microseconds.

Best-of-N, not an average: on a laptop the fastest run is the one the
scheduler and the thermal governor interfered with least. The average is
mostly a measurement of the interference.

The harness's own start-up is never part of a number: the clock starts after
this interpreter is already running, and the child is what gets measured.
"""

import statistics
import subprocess
import sys
import time

DEFAULT_RUNS = 20


def usage(message: str | None = None) -> None:
    if message:
        print(f"wall.py: {message}", file=sys.stderr)
    print(__doc__.strip(), file=sys.stderr)
    raise SystemExit(2)


def parse_args(argv: list[str]) -> tuple[int, bool, list[str]]:
    runs, as_csv, rest = DEFAULT_RUNS, False, list(argv)

    while rest:
        flag = rest.pop(0)
        if flag == "--":
            return runs, as_csv, rest
        if flag == "-n":
            if not rest:
                usage("-n needs a number")
            runs = int(rest.pop(0))
        elif flag == "--csv":
            as_csv = True
        else:
            return runs, as_csv, [flag, *rest]

    return runs, as_csv, []


def measure(runs: int, command: list[str]) -> tuple[float, float]:
    times = []
    for _ in range(runs):
        started = time.perf_counter()
        result = subprocess.run(
            command,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            check=False,
        )
        times.append((time.perf_counter() - started) * 1e6)
        if result.returncode != 0:
            raise SystemExit(f"wall.py: {' '.join(command)} exited {result.returncode}")

    times.sort()
    return times[0], statistics.median(times)


def main(argv: list[str]) -> int:
    runs, as_csv, command = parse_args(argv)
    if not command:
        usage("nothing to run")

    best, median = measure(runs, command)

    if as_csv:
        print(f"{best:.1f},{median:.1f}")
    else:
        print(f"best {best:9.1f} µs   median {median:9.1f} µs")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
