//! Finds every solution under src/puzzles/<site>/<event>/<puzzle>.rs and
//! generates the module list, so there is nothing to register by hand.
use std::{env, fs, path::Path, path::PathBuf};

fn entries(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    v.sort();
    v
}

fn main() {
    println!("cargo:rerun-if-changed=src/puzzles");
    println!("cargo:rerun-if-changed=build.rs");
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("src/puzzles");
    let (mut modules, mut arms) = (String::new(), String::new());
    for site in entries(&root) {
        for event in entries(&site) {
            for file in entries(&event).into_iter().filter(|f| f.extension().is_some_and(|x| x == "rs")) {
                let key = file.strip_prefix(&root).unwrap().with_extension("");
                let key = key.to_str().unwrap().replace('\\', "/");
                let name = format!("p_{}", key.replace('/', "_"));
                modules += &format!("#[path = {:?}]\nmod {name};\n", file.display().to_string());
                let parts = if key.starts_with("aoc/") { 2 } else { 3 };
                for part in 1..=parts {
                    arms += &format!("        ({key:?}, {part}) => Some({name}::part{part}),\n");
                }
            }
        }
    }
    let code = format!(
        "{modules}\npub fn lookup(puzzle: &str, part: u8) -> Option<fn(&str) -> String> {{\n    \
         match (puzzle, part) {{\n{arms}        _ => None,\n    }}\n}}\n"
    );
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("registry.rs"), code).unwrap();
}
