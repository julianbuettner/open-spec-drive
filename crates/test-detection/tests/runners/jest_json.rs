//! Vitest and Jest run the tests and report each, skipped, todo and unfocused ones too,
//! in the same JSON format (DETECT-038). `vitest list` would leave out skipped tests and
//! parse the files statically instead of running them.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::Listed;
use crate::command::{install_packages, relative_file, run, scratch_dir};
use crate::example::Example;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Report {
    test_results: Vec<FileResult>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileResult {
    /// The absolute path of the file.
    name: String,
    assertion_results: Vec<TestResult>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TestResult {
    /// The titles of the enclosing `describe` blocks, outermost first.
    ancestor_titles: Vec<String>,
    title: String,
}

pub fn list_vitest(example: &Example) -> Vec<Listed> {
    let output = output_file(example);
    let output_arg = format!("--outputFile={}", output.display());
    let command = ["exec", "vitest", "run", "--reporter=json", &output_arg];
    run_and_read(example, &command, &output)
}

pub fn list_jest(example: &Example) -> Vec<Listed> {
    let output = output_file(example);
    let output_arg = format!("--outputFile={}", output.display());
    let command = ["exec", "jest", "--ci", "--json", &output_arg];
    run_and_read(example, &command, &output)
}

fn output_file(example: &Example) -> PathBuf {
    scratch_dir("runners").join(format!("{}.json", example.framework))
}

/// Installs the example's packages, runs the runner with aube and reads its report.
fn run_and_read(example: &Example, command: &[&str], output: &Path) -> Vec<Listed> {
    install_packages(&example.dir);
    run(&example.dir, "aube", command);
    let report = serde_json::from_str(&fs::read_to_string(output).unwrap()).unwrap();
    listing(example, report)
}

/// Names a test the way Vitest prints it: its blocks and its title, joined by ` > `.
fn listing(example: &Example, report: Report) -> Vec<Listed> {
    let mut listed = Vec::new();
    for file in report.test_results {
        let path = relative_file(&example.dir, &file.name);
        for test in file.assertion_results {
            let mut titles = test.ancestor_titles;
            titles.push(test.title);
            let (file, name) = (Some(path.clone()), titles.join(" > "));
            listed.push(Listed { file, name });
        }
    }
    listed
}
