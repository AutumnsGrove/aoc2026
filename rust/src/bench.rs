//! Timing helpers.
//!
//! Best-of-N rather than an average: on a laptop the fastest run of a function is
//! the one where the scheduler, the thermal governor and the neighbour's WiFi
//! interfered least. The average mostly measures the interference.

use std::hint::black_box;
use std::time::{Duration, Instant};

/// Run `f` `iters` times and return the fastest duration, plus the last answer.
///
/// `black_box` stops the optimiser from noticing that a pure function's result
/// is never used and deleting the whole computation. Without it, a benchmark can
/// happily report that your solution takes zero nanoseconds.
pub fn best<F, T>(iters: u32, mut f: F) -> (Duration, T)
where
    F: FnMut() -> T,
{
    let mut fastest = Duration::MAX;
    let mut answer = None;

    for _ in 0..iters.max(1) {
        let started = Instant::now();
        let value = black_box(f());
        let took = started.elapsed();

        if took < fastest {
            fastest = took;
        }
        answer = Some(value);
    }

    (fastest, answer.expect("ran at least once"))
}

/// Time the real binary from the outside: spawn it, solve, print, exit.
///
/// This is the same measurement `/usr/bin/time -p` takes, except the parent has
/// a monotonic nanosecond clock, so it can see a two-millisecond run that
/// `/usr/bin/time -p` rounds to `0.00`. The child's own timing is not trusted
/// here on purpose: the point of the rule is that the clock sits outside the
/// code being judged.
///
/// `current_exe` is the running binary, so this never hardcodes a path and
/// works the same under `cargo run` and from a built artefact.
pub fn wall(runs: u32, args: &[&str]) -> Result<(Duration, Duration), String> {
    let exe = std::env::current_exe().map_err(|err| format!("cannot find own binary: {err}"))?;
    let mut times = Vec::with_capacity(runs.max(1) as usize);

    for _ in 0..runs.max(1) {
        let started = Instant::now();
        let status = std::process::Command::new(&exe)
            .args(args)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map_err(|err| format!("cannot run {}: {err}", exe.display()))?;
        let took = started.elapsed();

        if !status.success() {
            return Err(format!("`{}` exited {status}", args.join(" ")));
        }
        times.push(took);
    }

    times.sort();
    Ok((times[0], times[times.len() / 2]))
}

/// A duration short enough to read at a glance, in whichever unit fits.
pub fn format(duration: Duration) -> String {
    let nanos = duration.as_nanos();

    if nanos < 1_000 {
        format!("{nanos} ns")
    } else if nanos < 1_000_000 {
        format!("{:.2} µs", nanos as f64 / 1e3)
    } else if nanos < 1_000_000_000 {
        format!("{:.2} ms", nanos as f64 / 1e6)
    } else {
        format!("{:.3} s", nanos as f64 / 1e9)
    }
}
