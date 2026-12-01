//! Where puzzle inputs live.
//!
//! Advent of Code inputs are personal to an account, and the site asks that they
//! not be published, so `inputs/*.txt` is gitignored. That means a fresh clone
//! has no inputs and `all` fails loudly with a message saying where to put them,
//! which is the correct behaviour: silently solving nothing would be worse.

use std::path::PathBuf;

/// `inputs/dayNN.txt`, relative to the repository root.
pub fn path(day: u8) -> PathBuf {
    PathBuf::from(format!("inputs/day{day:02}.txt"))
}

/// Read a day's input as raw bytes, with a legible error if it is not there.
pub fn read(day: u8) -> Result<Vec<u8>, String> {
    let path = path(day);

    std::fs::read(&path).map_err(|err| {
        if err.kind() == std::io::ErrorKind::NotFound {
            format!(
                "{} is missing — save your day {day} input there first (see inputs/README.md)",
                path.display()
            )
        } else {
            format!("cannot read {}: {err}", path.display())
        }
    })
}
