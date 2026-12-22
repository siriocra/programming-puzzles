//! Runs solutions against input files and the cases in tests/.
use std::{fs, panic, path::Path, path::PathBuf};

include!(concat!(env!("OUT_DIR"), "/registry.rs"));

pub fn tests_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests")
}

#[derive(Default)]
pub struct Report {
    pub passed: u32,
    pub failed: u32,
    pub skipped: u32,
    pub known: u32,
}

fn is_todo(e: &(dyn std::any::Any + Send)) -> bool {
    let msg = e.downcast_ref::<&str>().copied().or(e.downcast_ref::<String>().map(String::as_str));
    msg.is_some_and(|m| m.starts_with("not yet implemented"))
}

/// Line endings and trailing newlines are normalised for tests and real inputs alike.
pub fn read_input(path: &Path) -> std::io::Result<String> {
    Ok(fs::read_to_string(path)?.replace("\r\n", "\n").trim_end_matches('\n').to_string())
}

/// Runs every `part*.in` / `.out` pair of one puzzle.
pub fn test_puzzle(puzzle: &str, only: Option<u8>, report: &mut Report) {
    let dir = tests_root().join(puzzle);
    let mut cases: Vec<PathBuf> = fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    cases.retain(|c| c.extension().is_some_and(|x| x == "in"));
    cases.sort();
    for case in cases {
        let name = case.file_stem().unwrap().to_string_lossy().into_owned();
        let Some(part) = name.strip_prefix("part").and_then(|r| r.chars().next()?.to_digit(10)) else {
            println!("FAIL {puzzle} {name}: file name must start with part1, part2 or part3");
            report.failed += 1;
            continue;
        };
        let part = part as u8;
        if only.is_some_and(|o| o != part) {
            continue;
        }
        let (Some(solve), Ok(input), Ok(expected)) =
            (lookup(puzzle, part), read_input(&case), read_input(&case.with_extension("out")))
        else {
            println!("skip {puzzle} {name}: no solution or no .out file");
            report.skipped += 1;
            continue;
        };
        // A `<name>.known` file says why a case is expected to fail.
        let known = read_input(&case.with_extension("known")).ok();
        match panic::catch_unwind(|| solve(&input)) {
            Ok(got) if got.trim() == expected.trim() => {
                let stale = if known.is_some() { " (passes now, delete its .known file)" } else { "" };
                println!("ok   {puzzle} {name}{stale}");
                report.passed += 1;
            }
            Ok(got) if known.is_some() => {
                let why = known.unwrap_or_default();
                println!("known {puzzle} {name}: expected {}, got {got} ({why})", expected.trim());
                report.known += 1;
            }
            Ok(got) => {
                println!("FAIL {puzzle} {name}: expected {}, got {got}", expected.trim());
                report.failed += 1;
            }
            Err(e) if is_todo(&*e) => {
                println!("skip {puzzle} {name}: not implemented yet");
                report.skipped += 1;
            }
            Err(_) => {
                println!("FAIL {puzzle} {name}: panicked");
                report.failed += 1;
            }
        }
    }
}
