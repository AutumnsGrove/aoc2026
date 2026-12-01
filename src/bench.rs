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
