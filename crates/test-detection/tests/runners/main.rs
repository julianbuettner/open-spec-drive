//! Detection against the test runners of the example projects (DETECT-035): each runner
//! lists the tests of its example, and every test it lists is either detected or named
//! in `expected.toml` with the spec that says why not.
//!
//! Ignored by default, since the runners need their toolchains: `cargo`, for TypeScript
//! Node.js and aube, for C# the .NET SDK (`mise run ci:runners`).

// Tests may panic (BUILD-003).
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../example/mod.rs"]
mod example;

mod cargo;
mod command;
mod dotnet;
mod jest_json;
mod mocha;

use example::{Example, UNDETECTED_BECAUSE};
use test_detection::{Language, Test};

/// A test as its runner lists it: the runner's name and, where the runner names it, the
/// file relative to the example.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub file: Option<String>,
    pub name: String,
}

/// What the runner should list: the runner's names of every detected test and the
/// tests that are not detected for a reason that a spec gives.
fn expected_listing(example: &Example) -> Vec<Listed> {
    let has_files = example.naming.has_files();
    let file = |file: &str| has_files.then(|| file.to_string());
    let mut listing = Vec::new();
    for test in &example.expected.tests {
        for name in &test.runner {
            let (file, name) = (file(&test.file), name.clone());
            listing.push(Listed { file, name });
        }
    }
    for undetected in &example.expected.undetected {
        assert!(
            UNDETECTED_BECAUSE.contains(&undetected.spec.as_str()),
            "{}: no spec says why `{}` is not detected",
            example.framework,
            undetected.runner
        );
        assert_eq!(
            undetected.file.is_some(),
            has_files,
            "{}",
            undetected.runner
        );
        let (file, name) = (undetected.file.clone(), undetected.runner.clone());
        listing.push(Listed { file, name });
    }
    listing
}

fn assert_agrees(language: Language, framework: &str, list: fn(&Example) -> Vec<Listed>) {
    let example = Example::read(language, framework);
    let expected_tests = example.expected.tests.iter().map(|test| Test {
        name: test.name.clone(),
        file: test.file.clone(),
        line: test.line,
    });
    assert_eq!(
        example.detect(),
        expected_tests.collect::<Vec<_>>(),
        "{framework}: detection"
    );
    let listed = list(&example);
    let expected = expected_listing(&example);
    let unexpected = without(&listed, &expected);
    let missing = without(&expected, &listed);
    assert!(
        unexpected.is_empty() && missing.is_empty(),
        "{framework}: listed by the runner, but neither detected nor undetected with a \
         reason: {unexpected:#?}\nexpected, but not listed by the runner: {missing:#?}"
    );
}

/// The tests of `tests` without one of each in `others`.
fn without(tests: &[Listed], others: &[Listed]) -> Vec<Listed> {
    let mut rest = tests.to_vec();
    for other in others {
        if let Some(index) = rest.iter().position(|test| test == other) {
            rest.remove(index);
        }
    }
    rest
}

#[test]
#[ignore = "needs cargo: mise run ci:runners"]
fn detect_035_libtest_example_agrees_with_cargo_test() {
    assert_agrees(Language::Rust, "libtest", cargo::list);
}

#[test]
#[ignore = "needs cargo: mise run ci:runners"]
fn detect_035_rstest_example_agrees_with_cargo_test() {
    assert_agrees(Language::Rust, "rstest", cargo::list);
}

#[test]
#[ignore = "needs cargo: mise run ci:runners"]
fn detect_035_tokio_example_agrees_with_cargo_test() {
    assert_agrees(Language::Rust, "tokio", cargo::list);
}

#[test]
#[ignore = "needs Node.js and aube: mise run ci:runners"]
fn detect_035_vitest_example_agrees_with_vitest() {
    assert_agrees(Language::TypeScript, "vitest", jest_json::list_vitest);
}

#[test]
#[ignore = "needs Node.js and aube: mise run ci:runners"]
fn detect_035_jest_example_agrees_with_jest() {
    assert_agrees(Language::TypeScript, "jest", jest_json::list_jest);
}

#[test]
#[ignore = "needs Node.js and aube: mise run ci:runners"]
fn detect_035_mocha_example_agrees_with_mocha() {
    assert_agrees(Language::TypeScript, "mocha", mocha::list);
}

#[test]
#[ignore = "needs the .NET SDK: mise run ci:runners"]
fn detect_035_xunit_example_agrees_with_xunit() {
    assert_agrees(Language::CSharp, "xunit", dotnet::list);
}

#[test]
#[ignore = "needs the .NET SDK: mise run ci:runners"]
fn detect_035_nunit_example_agrees_with_nunit() {
    assert_agrees(Language::CSharp, "nunit", dotnet::list);
}

#[test]
#[ignore = "needs the .NET SDK: mise run ci:runners"]
fn detect_035_mstest_example_agrees_with_mstest() {
    assert_agrees(Language::CSharp, "mstest", dotnet::list);
}
