//! `cargo test` runs every case in tests/.
use std::fs;

#[test]
fn all_cases() {
    let root = solutions::tests_root();
    let mut report = solutions::Report::default();
    let dirs = |p: std::path::PathBuf| {
        fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir())
    };
    for puzzle in dirs(root.clone()).flat_map(dirs).flat_map(dirs) {
        let key = puzzle.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
        solutions::test_puzzle(&key, None, &mut report);
    }
    assert_eq!(report.failed, 0, "some cases failed, see output above");
}
