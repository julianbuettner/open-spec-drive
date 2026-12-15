//! `cargo test -- --list`: every test of every target, ignored ones and doc tests too,
//! named by its module path (DETECT-038).

use crate::Listed;
use crate::command::{run, scratch_dir};
use crate::example::Example;

pub fn list(example: &Example) -> Vec<Listed> {
    // A build folder of their own, since the examples are no members of this package.
    let target_dir = scratch_dir("examples");
    let target_dir = target_dir.to_str().unwrap();
    let command = ["test", "--locked", "--quiet", "--target-dir", target_dir];
    let output = run(
        &example.dir,
        "cargo",
        &[&command[..], &["--", "--list"]].concat(),
    );
    parse(&output)
}

/// One line per test, `tests::adds: test`; benchmarks end in `: benchmark`, summaries
/// such as `12 tests, 0 benchmarks` have no colon.
fn parse(output: &str) -> Vec<Listed> {
    let tests = output
        .lines()
        .filter_map(|line| line.strip_suffix(": test"));
    tests
        .map(|name| Listed {
            file: None,
            name: name.to_string(),
        })
        .collect()
}
