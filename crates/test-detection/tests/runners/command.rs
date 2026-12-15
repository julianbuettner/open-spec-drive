//! Running a runner's command in an example and finding where it puts its output.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, PoisonError};

/// Runs `program` with `args` in `dir` and returns its standard output; panics with its
/// error output if it fails.
pub fn run(dir: &Path, program: &str, args: &[&str]) -> String {
    let output = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap_or_else(|error| panic!("cannot run {program}: {error}"));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "{program} {} failed in {}:\n{stdout}\n{}",
        args.join(" "),
        dir.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    stdout
}

/// A folder of this test's own below the build folder, for the runners' output and the
/// build of the Rust examples.
pub fn scratch_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Installs the packages of a TypeScript example from its lockfile, one example at a time: a
/// parallel install once failed with "File exists" in the cache that all of them share.
pub fn install_packages(dir: &Path) {
    static INSTALL: Mutex<()> = Mutex::new(());
    let _guard = INSTALL.lock().unwrap_or_else(PoisonError::into_inner);
    run(dir, "aube", &["install", "--frozen-lockfile"]);
}

/// `file` relative to the example in `dir`, as detection names it.
pub fn relative_file(dir: &Path, file: &str) -> String {
    let dir = dir.canonicalize().unwrap();
    let file = Path::new(file).canonicalize().unwrap();
    let relative = file.strip_prefix(&dir).unwrap();
    relative.to_string_lossy().replace('\\', "/")
}
