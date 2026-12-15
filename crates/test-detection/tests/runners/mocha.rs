//! Mocha lists its tests with `--dry-run` and its JSON reporter, skipped and pending
//! ones too, one file at a time: a focused test hides the tests of every other file of a
//! run (DETECT-038).

use std::fs;

use serde::Deserialize;

use crate::Listed;
use crate::command::{install_packages, relative_file, run};
use crate::example::Example;

/// The folder of the example's test files, `test/*.test.ts` as in its `package.json`.
const TEST_FOLDER: &str = "test";
const TEST_FILE_SUFFIX: &str = ".test.ts";

#[derive(Deserialize)]
struct Report {
    tests: Vec<TestResult>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TestResult {
    /// The titles of the enclosing `describe` blocks and the test's own, joined by spaces.
    full_title: String,
    /// The absolute path of the file.
    file: String,
}

pub fn list(example: &Example) -> Vec<Listed> {
    install_packages(&example.dir);
    let mut listed = Vec::new();
    for file in test_files(example) {
        let args = ["exec", "mocha", "--dry-run", "--reporter", "json", &file];
        let output = run(&example.dir, "aube", &args);
        let report: Report = serde_json::from_str(&output).unwrap();
        listed.extend(report.tests.into_iter().map(|test| Listed {
            file: Some(relative_file(&example.dir, &test.file)),
            name: test.full_title,
        }));
    }
    listed
}

fn test_files(example: &Example) -> Vec<String> {
    let entries = fs::read_dir(example.dir.join(TEST_FOLDER)).unwrap();
    let names = entries.map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned());
    let mut files: Vec<String> = names
        .filter(|name| name.ends_with(TEST_FILE_SUFFIX))
        .map(|name| format!("{TEST_FOLDER}/{name}"))
        .collect();
    files.sort();
    files
}
