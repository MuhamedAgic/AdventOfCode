//! Runner and scaffolding for the days in src/bin/.

use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

const YEAR: u16 = 2026;
const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const TEMPLATE: &str = include_str!("../template/day.rs");
// Advent of Code asks automated tools to identify themselves. Consider adding
// a link to your repo or a way to contact you.
const USER_AGENT: &str = "advent_of_code_2026 rust template (input download via curl)";

const USAGE: &str = "\
usage:
  cargo run -- new <day>          create src/bin/dayXX.rs plus empty input files
  cargo run -- fetch <day>        download your input (needs AOC_SESSION)
  cargo run --release -- <day>    run one day
  cargo run --release             run every day in src/bin";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        [] => all_days().and_then(|days| run_days(&days)),
        ["new", day] => parse_day(day).and_then(scaffold),
        ["fetch", day] => parse_day(day).and_then(fetch),
        [day] => parse_day(day).and_then(|day| run_days(&[day])),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn parse_day(arg: &str) -> Result<u8, String> {
    match arg.parse() {
        Ok(day @ 1..=25) => Ok(day),
        _ => Err(format!("'{arg}' is not a day between 1 and 25\n\n{USAGE}")),
    }
}

fn bin_name(day: u8) -> String {
    format!("day{day:02}")
}

fn data_file(dir: &str, day: u8) -> PathBuf {
    Path::new(ROOT).join(dir).join(format!("day{day:02}.txt"))
}

/// Days that have a src/bin/dayXX.rs, in order.
fn all_days() -> Result<Vec<u8>, String> {
    let bin_dir = Path::new(ROOT).join("src/bin");
    let mut days: Vec<u8> = fs::read_dir(&bin_dir)
        .map(|entries| {
            entries
                .filter_map(|entry| {
                    let name = entry.ok()?.file_name().into_string().ok()?;
                    let number = name.strip_prefix("day")?.strip_suffix(".rs")?;
                    if number.len() != 2 {
                        return None;
                    }
                    number.parse().ok()
                })
                .collect()
        })
        .unwrap_or_default();
    days.sort_unstable();
    if days.is_empty() {
        return Err("No days yet. Start one with: cargo run -- new 1".to_string());
    }
    Ok(days)
}

/// Builds the given days with the same profile as this runner, then runs each binary.
fn run_days(days: &[u8]) -> Result<(), String> {
    let release = !cfg!(debug_assertions);
    let mut build = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    build.current_dir(ROOT).args(["build", "--quiet"]);
    if release {
        build.arg("--release");
    }
    for &day in days {
        build.args(["--bin", &bin_name(day)]);
    }
    let built = build.status().map_err(|e| format!("could not start cargo: {e}"))?;
    if !built.success() {
        return Err("Build failed.".to_string());
    }
    if !release {
        println!("(debug build; use `cargo run --release` for real timings)\n");
    }

    // The day binaries end up next to this runner, in target/debug or target/release.
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let target_dir = exe.parent().ok_or("runner has no parent directory")?;
    let mut failed = Vec::new();
    for &day in days {
        println!("Day {day:02}");
        let binary = target_dir.join(format!("{}{}", bin_name(day), env::consts::EXE_SUFFIX));
        let status = Command::new(&binary)
            .current_dir(ROOT)
            .status()
            .map_err(|e| format!("could not run {}: {e}", binary.display()))?;
        if !status.success() {
            failed.push(day);
        }
        println!();
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("Days that exited with an error: {failed:?}"))
    }
}

fn scaffold(day: u8) -> Result<(), String> {
    let source = Path::new(ROOT).join("src/bin").join(format!("{}.rs", bin_name(day)));
    if source.exists() {
        return Err(format!("{} already exists", source.display()));
    }
    write_file(&source, &TEMPLATE.replace("{{DAY}}", &day.to_string()))?;
    println!("Created {}", source.display());

    for dir in ["input", "example_input"] {
        let path = data_file(dir, day);
        if !path.exists() {
            write_file(&path, "")?;
            println!("Created {}", path.display());
        }
    }

    if env::var_os("AOC_SESSION").is_some() {
        if let Err(e) = fetch(day) {
            eprintln!("Could not download the input: {e}");
        }
    } else {
        println!("\nPaste your puzzle input into input/day{day:02}.txt (or set AOC_SESSION to download it).");
    }
    println!("Paste the example into example_input/day{day:02}.txt and put its answers in the tests.\n");
    println!("Test: cargo test --bin {}", bin_name(day));
    println!("Run:  cargo run --release --bin {}", bin_name(day));
    Ok(())
}

/// Downloads input/dayXX.txt using the session cookie in AOC_SESSION.
fn fetch(day: u8) -> Result<(), String> {
    let session = env::var("AOC_SESSION").map_err(|_| {
        "Set AOC_SESSION to the value of your `session` cookie on adventofcode.com.".to_string()
    })?;
    let path = data_file("input", day);
    if fs::metadata(&path).is_ok_and(|meta| meta.len() > 0) {
        return Err(format!("{} already has content, not overwriting it", path.display()));
    }

    let url = format!("https://adventofcode.com/{YEAR}/day/{day}/input");
    // The cookie goes in through stdin so it never shows up in the process list.
    let mut curl = Command::new("curl")
        .args(["--silent", "--show-error", "--fail", "--header", "@-"])
        .args(["--user-agent", USER_AGENT, &url])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("could not start curl: {e}"))?;
    curl.stdin
        .take()
        .expect("stdin is piped")
        .write_all(format!("Cookie: session={}\n", session.trim()).as_bytes())
        .map_err(|e| e.to_string())?;
    let output = curl.wait_with_output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "{}\nIs the puzzle unlocked yet, and is AOC_SESSION still valid?",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    write_file(&path, &String::from_utf8_lossy(&output.stdout))?;
    println!("Downloaded {}", path.display());
    Ok(())
}

fn write_file(path: &Path, contents: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    fs::write(path, contents).map_err(|e| format!("{}: {e}", path.display()))
}
