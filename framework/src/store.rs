//! Files under inputs/, tests/ and solutions/.
use std::fs;
use std::path::{Path, PathBuf};

use crate::config::root;
use crate::html::Example;
use crate::id::{Puzzle, Site};

/// AoC has one input for both parts; Everybody Codes has one per part.
pub fn input_file(p: &Puzzle, part: u8) -> PathBuf {
    let name = match p.site {
        Site::Aoc => "input.txt".to_string(),
        Site::Ec => format!("part{part}.txt"),
    };
    root().join("inputs").join(p.dir()).join(name)
}

pub fn solution_file(p: &Puzzle) -> PathBuf {
    root().join("solutions/src/puzzles").join(p.dir()).with_extension("rs")
}

pub fn show(path: &Path) -> String {
    path.strip_prefix(root()).unwrap_or(path).display().to_string()
}

pub fn write(path: &Path, content: &str) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("cannot write {}: {e}", show(path));
    fs::create_dir_all(path.parent().unwrap()).map_err(fail)?;
    fs::write(path, content).map_err(fail)
}

/// Creates the solution file from the template unless it already exists.
pub fn scaffold(p: &Puzzle) -> Result<(), String> {
    fs::create_dir_all(root().join("tests").join(p.dir())).map_err(|e| e.to_string())?;
    let file = solution_file(p);
    if file.exists() {
        println!("kept {}", show(&file));
        return Ok(());
    }
    let template = fs::read_to_string(root().join("framework/templates/solution.rs"))
        .map_err(|e| format!("cannot read template: {e}"))?;
    let mut code = template.replace("{{title}}", &p.dir().display().to_string());
    for part in 1..=p.parts() {
        code += &format!("\npub fn part{part}(input: &str) -> String {{\n    todo!()\n}}\n");
    }
    write(&file, &code)?;
    println!("created {}", show(&file));
    Ok(())
}

pub fn save_examples(p: &Puzzle, examples: &[(u8, Example)], refresh: bool) -> Result<(), String> {
    let dir = root().join("tests").join(p.dir());
    for (part, example) in examples {
        let input = dir.join(format!("part{part}_site.in"));
        let output = dir.join(format!("part{part}_site.out"));
        if refresh || !input.exists() {
            write(&input, &format!("{}\n", example.input))?;
            println!("saved {}", show(&input));
        }
        match &example.answer {
            Some(answer) if refresh || !output.exists() => {
                write(&output, &format!("{answer}\n"))?;
                println!("saved {} (expected: {answer}, please check)", show(&output));
            }
            None if !output.exists() => {
                println!("no expected answer found, add {} yourself", show(&output));
            }
            _ => {}
        }
    }
    Ok(())
}
