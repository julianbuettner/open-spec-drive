//! Checks of this repository's own source files (BUILD-001).

// Tests may panic (BUILD-003).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::Path;

const MAX_LINES: usize = 500;
const SOURCE_EXTENSIONS: [&str; 3] = ["rs", "ts", "tsx"];
const SKIPPED_FOLDERS: [&str; 3] = ["target", "node_modules", "dist"];

/// Paths of the files with more than `MAX_LINES` lines, except generated files.
fn files_over_limit(files: &[(String, String)]) -> Vec<&str> {
    files
        .iter()
        .filter(|(_, content)| content.lines().count() > MAX_LINES && !is_generated(content))
        .map(|(path, _)| path.as_str())
        .collect()
}

/// Generated files carry the usual `@generated` marker near the top.
fn is_generated(content: &str) -> bool {
    content
        .lines()
        .take(5)
        .any(|line| line.contains("@generated"))
}

fn source_files(folder: &Path, files: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() && !name.starts_with('.') && !SKIPPED_FOLDERS.contains(&name.as_str()) {
            source_files(&path, files);
        } else if path
            .extension()
            .is_some_and(|ext| SOURCE_EXTENSIONS.iter().any(|e| ext == *e))
        {
            files.push((
                path.display().to_string(),
                fs::read_to_string(&path).unwrap(),
            ));
        }
    }
}

#[test]
fn build_001_long_file_fails_and_is_named() {
    let files = [
        ("src/long.rs".to_string(), "x\n".repeat(MAX_LINES + 1)),
        ("src/limit.ts".to_string(), "x\n".repeat(MAX_LINES)),
        (
            "src/generated.rs".to_string(),
            format!("// @generated\n{}", "x\n".repeat(MAX_LINES)),
        ),
    ];
    assert_eq!(files_over_limit(&files), ["src/long.rs"]);
}

#[test]
fn build_001_repository_files_stay_within_limit() {
    let mut files = Vec::new();
    source_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
        &mut files,
    );
    assert!(files.len() > 10, "found only {} source files", files.len());
    assert_eq!(files_over_limit(&files), Vec::<&str>::new());
}
