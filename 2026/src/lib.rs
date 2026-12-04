use std::{fs, path::PathBuf, process::Command};

const YEAR: u32 = 2026;

fn input_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("inputs/{name}.txt"))
}

/// Reads `inputs/{name}.txt`, e.g. `read_input("d1")` or `read_input("d1test")`.
pub fn read_input(name: &str) -> String {
    let path = input_path(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Downloads the day's input to `inputs/d{day}.txt` unless it already exists.
/// Session cookie comes from $SESSION or SESSION= in the repo-root .env (same as the Python utils).
pub fn fetch_input(day: u32) {
    let path = input_path(&format!("d{day}"));
    if path.exists() {
        return;
    }
    let session = std::env::var("SESSION").ok().or_else(|| {
        let env = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../.env")).ok()?;
        env.lines()
            .find_map(|l| l.strip_prefix("SESSION="))
            .map(|s| s.trim().trim_matches('"').to_string())
    });
    let session = session.expect("SESSION not set in env or .env");
    println!("Fetching input for day {day}...");
    // shortcut: shells out to curl to avoid an HTTP crate dependency; swap for ureq if curl is ever missing.
    let out = Command::new("curl")
        .args(["-sS", "--fail-with-body", "-H", &format!("Cookie: session={session}")])
        .arg(format!("https://adventofcode.com/{YEAR}/day/{day}/input"))
        .output()
        .expect("failed to run curl");
    if !out.status.success() {
        panic!("Error fetching input for day {day}: {}{}", String::from_utf8_lossy(&out.stderr), String::from_utf8_lossy(&out.stdout).trim());
    }
    fs::write(&path, out.stdout).unwrap();
    println!("Input for day {day} saved to {}.\n", path.display());
}
