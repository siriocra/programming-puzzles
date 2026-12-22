mod aoc;
mod config;
mod ec;
mod html;
mod http;
mod id;
mod json;
mod store;

use std::fs;
use std::io::{self, Write};
use std::process::{Command, ExitCode};

use id::{Puzzle, Site};

const USAGE: &str = "usage: cargo puzzle <command> <aoc|ec> <year|sN> <puzzle> [part] [flags]

  new     aoc 2026 1       create the template, then download input and examples
  fetch   ec  s3 1         download again (after unlocking a part)  [--refresh]
  test    aoc 2026 1 [1]   run tests/ for the puzzle
  run     aoc 2026 1 [1]   solve your real input
  submit  ec 2025 4 2      test, solve and send the answer          [--yes] [--force]";

pub enum Outcome {
    Right(String),
    Wrong(String),
    Other(String),
}

fn main() -> ExitCode {
    match cli(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn cli(args: Vec<String>) -> Result<(), String> {
    let (flags, args): (Vec<String>, Vec<String>) = args.into_iter().partition(|a| a.starts_with("--"));
    if let Some(f) = flags.iter().find(|f| !["--yes", "--force", "--refresh"].contains(&f.as_str())) {
        return Err(format!("unknown flag {f}\n{USAGE}"));
    }
    let flag = |name: &str| flags.iter().any(|f| f == name);
    let [command, site, event, number, rest @ ..] = args.as_slice() else {
        return Err(USAGE.into());
    };
    let p = Puzzle::parse(site, event, number)?;
    let part = match rest {
        [] => None,
        [x] => Some(x.parse::<u8>().ok().filter(|n| (1..=p.parts()).contains(n)).ok_or("bad part")?),
        _ => return Err(USAGE.into()),
    };
    match command.as_str() {
        "new" => {
            store::scaffold(&p)?;
            fetch(&p, flag("--refresh")).map_err(|e| format!("template is ready, but fetch failed: {e}"))
        }
        "fetch" => fetch(&p, flag("--refresh")),
        "test" => test(&p, part),
        "run" => {
            for part in part.map_or((1..=p.parts()).collect(), |x| vec![x]) {
                match solve(&p, part) {
                    Ok(answer) => println!("part {part}: {answer}"),
                    Err(e) => println!("part {part}: {e}"),
                }
            }
            Ok(())
        }
        "submit" => submit(&p, part.ok_or("which part?")?, flag("--yes"), flag("--force")),
        _ => Err(USAGE.into()),
    }
}

fn fetch(p: &Puzzle, refresh: bool) -> Result<(), String> {
    let examples = match p.site {
        Site::Aoc => aoc::fetch(p)?,
        Site::Ec => ec::fetch(p)?,
    };
    store::save_examples(p, &examples, refresh)
}

/// The solutions crate is compiled and run as a separate program, so a broken
/// solution never stops you from fetching or scaffolding.
fn solutions(args: &[String]) -> Command {
    let mut c = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    c.current_dir(config::root())
        .args(["run", "--quiet", "--release", "--package", "solutions", "--"])
        .args(args);
    c
}

fn solution_args(mode: &str, p: &Puzzle) -> Vec<String> {
    vec![mode.to_string(), p.dir().display().to_string()]
}

fn test(p: &Puzzle, part: Option<u8>) -> Result<(), String> {
    let mut args = solution_args("test", p);
    args.extend(part.map(|x| x.to_string()));
    let status = solutions(&args).status().map_err(|e| e.to_string())?;
    status.success().then_some(()).ok_or_else(|| "tests failed".into())
}

fn solve(p: &Puzzle, part: u8) -> Result<String, String> {
    let input = store::input_file(p, part);
    if !input.exists() {
        return Err(format!("{} is missing, run fetch", store::show(&input)));
    }
    let mut args = solution_args("solve", p);
    args.extend([part.to_string(), input.display().to_string()]);
    let out = solutions(&args)
        .stderr(std::process::Stdio::inherit())
        .output()
        .map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let (debug, answer) = stdout.rsplit_once("\u{1}").unwrap_or((&stdout, ""));
    print!("{debug}");
    if !out.status.success() || answer.trim().is_empty() {
        return Err("no answer (not implemented, panicked or did not compile)".into());
    }
    Ok(answer.trim().to_string())
}

fn submit(p: &Puzzle, part: u8, yes: bool, force: bool) -> Result<(), String> {
    if !force {
        test(p, Some(part)).map_err(|e| format!("{e}; use --force to submit anyway"))?;
    }
    let answer = solve(p, part)?;
    let history = config::root().join("inputs").join(p.dir()).join("submissions.txt");
    let past = fs::read_to_string(&history).unwrap_or_default();
    if past.lines().any(|l| l == format!("{part}\twrong\t{answer}")) {
        return Err(format!("{answer} was already rejected for part {part}"));
    }
    if !yes {
        print!("Submit '{answer}' for {} part {part}? [y/N] ", p.dir().display());
        io::stdout().flush().ok();
        let mut line = String::new();
        io::stdin().read_line(&mut line).map_err(|e| e.to_string())?;
        if !line.trim().eq_ignore_ascii_case("y") {
            println!("not sent");
            return Ok(());
        }
    }
    let outcome = match p.site {
        Site::Aoc => aoc::submit(p, part, &answer)?,
        Site::Ec => ec::submit(p, part, &answer)?,
    };
    let (verdict, message) = match &outcome {
        Outcome::Right(m) => (Some("right"), m),
        Outcome::Wrong(m) => (Some("wrong"), m),
        Outcome::Other(m) => (None, m),
    };
    println!("{message}");
    if let Some(v) = verdict {
        store::write(&history, &format!("{past}{part}\t{v}\t{answer}\n"))?;
    }
    if matches!(outcome, Outcome::Right(_)) && part < p.parts() {
        println!("fetching the next part...");
        fetch(p, false)?;
    }
    Ok(())
}
