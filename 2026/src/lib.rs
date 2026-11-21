//! Shared helpers for the solutions in `src/bin/`. Days pull everything in with `use aoc::*;`.

use std::fmt::Display;
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;
use std::time::Instant;

/// Root of this crate, baked in at compile time, so input files are found
/// no matter which directory `cargo` is run from.
const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// Reads your puzzle input from `input/dayXX.txt`.
pub fn read_input(day: u8) -> String {
    read_file("input", &format!("day{day:02}"))
}

/// Reads the example from the puzzle text, `example_input/dayXX.txt`.
pub fn read_example(day: u8) -> String {
    read_file("example_input", &format!("day{day:02}"))
}

/// Reads `example_input/dayXX_N.txt`, for puzzles that give more than one example.
pub fn read_example_n(day: u8, n: u8) -> String {
    read_file("example_input", &format!("day{day:02}_{n}"))
}

fn read_file(dir: &str, name: &str) -> String {
    let path: PathBuf = [ROOT, dir, &format!("{name}.txt")].iter().collect();
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()));
    // Normalise Windows line endings and drop trailing newlines, but keep
    // trailing spaces: some puzzles (like 2025 day 6) depend on column alignment.
    let text = text.replace("\r\n", "\n");
    let text = text.trim_end_matches('\n');
    assert!(!text.is_empty(), "{} is empty, paste the puzzle text into it", path.display());
    text.to_string()
}

/// Runs one part of a puzzle and prints its answer and how long it took.
pub fn run<T: Display>(label: &str, solve: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = solve();
    let elapsed = start.elapsed();
    println!("{label}: {answer}  ({elapsed:.2?})");
}

/// Pulls every integer out of `s`, skipping whatever sits between them.
///
/// A `-` directly before a number counts as a minus sign unless it follows a digit,
/// so `"x=-5, y=3"` gives `[-5, 3]` while the range `"11-22"` gives `[11, 22]`.
/// With an unsigned `T`, the sign is ignored.
pub fn numbers<T: FromStr>(s: &str) -> Vec<T> {
    let bytes = s.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let digits_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        let negative = digits_start > 0
            && bytes[digits_start - 1] == b'-'
            && (digits_start < 2 || !bytes[digits_start - 2].is_ascii_digit());
        let start = if negative { digits_start - 1 } else { digits_start };
        if let Ok(n) = s[start..i].parse().or_else(|_| s[digits_start..i].parse()) {
            found.push(n);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_handles_signs_and_ranges() {
        assert_eq!(numbers::<i64>("p=0,4 v=3,-3"), [0, 4, 3, -3]);
        assert_eq!(numbers::<u64>("11-22,95-115"), [11, 22, 95, 115]);
        assert_eq!(numbers::<i32>("-7 - 8 a-9"), [-7, 8, -9]);
        assert_eq!(numbers::<u8>("x=-5"), [5]);
        assert!(numbers::<i32>("no digits").is_empty());
    }
}
