//! Detection in the example projects, read from disk without their toolchains
//! (specs/detection/examples.md).

// Tests may panic (BUILD-003).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod example;

use example::{EXAMPLES, Example, ExpectedTest, examples_dir};
use test_detection::{Language, Test};

fn expected_tests(example: &Example) -> Vec<Test> {
    let tests = example.expected.tests.iter();
    tests
        .map(|test| Test {
            name: test.name.clone(),
            file: test.file.clone(),
            line: test.line,
        })
        .collect()
}

fn assert_detects_the_expected_tests(language: Language, framework: &str) {
    let example = Example::read(language, framework);
    assert_eq!(example.detect(), expected_tests(&example), "{framework}");
}

#[test]
fn detect_033_every_framework_has_an_example() {
    for language in Language::ALL {
        for framework in language.frameworks() {
            let folder = framework.name().to_lowercase();
            let dir = examples_dir().join(language.name()).join(&folder);
            assert!(dir.join("expected.toml").is_file(), "{}", dir.display());
            let listed = EXAMPLES
                .iter()
                .any(|(l, f, _)| *l == language && *f == folder);
            assert!(listed, "{folder} is missing in EXAMPLES");
        }
    }
    let frameworks = Language::ALL.map(|language| language.frameworks().len());
    assert_eq!(EXAMPLES.len(), frameworks.iter().sum::<usize>());
}

#[test]
fn detect_034_detects_the_tests_of_the_libtest_example() {
    assert_detects_the_expected_tests(Language::Rust, "libtest");
}

#[test]
fn detect_034_detects_the_tests_of_the_rstest_example() {
    assert_detects_the_expected_tests(Language::Rust, "rstest");
}

#[test]
fn detect_034_detects_the_tests_of_the_tokio_example() {
    assert_detects_the_expected_tests(Language::Rust, "tokio");
}

#[test]
fn detect_034_detects_the_tests_of_the_vitest_example() {
    assert_detects_the_expected_tests(Language::TypeScript, "vitest");
}

#[test]
fn detect_034_detects_the_tests_of_the_jest_example() {
    assert_detects_the_expected_tests(Language::TypeScript, "jest");
}

#[test]
fn detect_034_detects_the_tests_of_the_mocha_example() {
    assert_detects_the_expected_tests(Language::TypeScript, "mocha");
}

#[test]
fn detect_034_detects_the_tests_of_the_xunit_example() {
    assert_detects_the_expected_tests(Language::CSharp, "xunit");
}

#[test]
fn detect_034_detects_the_tests_of_the_nunit_example() {
    assert_detects_the_expected_tests(Language::CSharp, "nunit");
}

#[test]
fn detect_034_detects_the_tests_of_the_mstest_example() {
    assert_detects_the_expected_tests(Language::CSharp, "mstest");
}

/// A runner name ends in the detected name, or for a C# test with a display name in that
/// display name, which the runner lists in place of the method's name (DETECT-042).
#[test]
fn detect_036_runner_names_end_in_the_detected_name() {
    for (language, framework, naming) in EXAMPLES {
        let example = Example::read(language, framework);
        for test in &example.expected.tests {
            assert!(!test.runner.is_empty(), "{framework}: {}", test.name);
            let display_name = test.display_name.as_deref();
            assert!(display_name.is_none() || language == Language::CSharp);
            for runner in &test.runner {
                let renamed = display_name.is_some_and(|d| naming.is_runner_name_of(runner, d));
                assert!(
                    naming.is_runner_name_of(runner, &test.name) || renamed,
                    "{framework}: `{runner}` is no runner name of `{}`",
                    test.name
                );
            }
        }
    }
}

/// The one test of an example's `expected.toml` named `name`.
fn expected_test(language: Language, framework: &str, name: &str) -> ExpectedTest {
    let example = Example::read(language, framework);
    let tests = example.expected.tests.into_iter();
    let mut matching: Vec<_> = tests.filter(|t| t.name == name).collect();
    assert_eq!(matching.len(), 1, "{framework}: {name}");
    matching.remove(0)
}

fn runner_names(language: Language, framework: &str, name: &str) -> Vec<String> {
    expected_test(language, framework, name).runner
}

#[test]
fn detect_036_names_carry_no_module_path_or_block_titles() {
    assert_eq!(
        runner_names(Language::Rust, "libtest", "two_modules_deep"),
        ["tests::nested::deeper::two_modules_deep"]
    );
    assert_eq!(
        runner_names(Language::TypeScript, "vitest", "takes off a percentage"),
        ["cart > discount > takes off a percentage"]
    );
    assert_eq!(
        runner_names(
            Language::TypeScript,
            "mocha",
            "leaves the item on the stack"
        ),
        ["stack peek leaves the item on the stack"]
    );
    assert_eq!(
        runner_names(Language::CSharp, "xunit", "Auth_007_StaysLocked"),
        ["Auth.Tests.AccountTests+WhenLocked+AndAskedAgain.Auth_007_StaysLocked"]
    );
    assert_eq!(
        runner_names(Language::CSharp, "nunit", "Temp_002_ReadsTheSensor"),
        ["Thermo.Tests.TemperatureTests.Temp_002_ReadsTheSensor"]
    );
}

#[test]
fn detect_037_parameterised_tests_are_detected_once() {
    assert_eq!(
        runner_names(Language::Rust, "rstest", "converts"),
        [
            "tests::converts::case_1",
            "tests::converts::case_2_boiling",
            "tests::converts::case_3"
        ]
    );
    assert_eq!(
        runner_names(Language::Rust, "rstest", "freezes_at_or_below_zero"),
        [
            "tests::freezes_at_or_below_zero::celsius_1__10",
            "tests::freezes_at_or_below_zero::celsius_2_0"
        ]
    );
    assert_eq!(
        runner_names(Language::TypeScript, "vitest", "formats the total"),
        ["in EUR > formats the total", "in USD > formats the total"]
    );
    assert_eq!(
        runner_names(Language::CSharp, "xunit", "RejectsAWrongPassword"),
        [
            "Auth.Tests.AccountTests.RejectsAWrongPassword(attempt: \"\")",
            "Auth.Tests.AccountTests.RejectsAWrongPassword(attempt: \"Secret\")"
        ]
    );
    assert_eq!(
        runner_names(Language::CSharp, "nunit", "Freezes"),
        [
            "Thermo.Tests.TemperatureTests.Freezes(-10.0d)",
            "Thermo.Tests.TemperatureTests.Freezes(0.0d)"
        ]
    );
    assert_eq!(
        runner_names(Language::CSharp, "mstest", "RejectsAnInvalidCount"),
        [
            "Inventory.Tests.StockTests.RejectsAnInvalidCount (0)",
            "Inventory.Tests.StockTests.RejectsAnInvalidCount (-1)"
        ]
    );
}

#[test]
fn detect_042_a_csharp_test_keeps_its_method_name_beside_a_display_name() {
    let test = expected_test(Language::CSharp, "xunit", "StartsOpen");
    assert_eq!(test.display_name.as_deref(), Some("a new account is open"));
    assert_eq!(
        test.runner,
        ["Auth.Tests.AccountTests.a new account is open"]
    );
    let test = expected_test(Language::CSharp, "nunit", "Converts");
    let display_name = "the scales meet at minus forty";
    assert_eq!(test.display_name.as_deref(), Some(display_name));
    assert_eq!(
        test.runner,
        [
            "Thermo.Tests.TemperatureTests.Converts(0,32)",
            "Thermo.Tests.TemperatureTests.Converts(100,212)",
            "Thermo.Tests.TemperatureTests.the scales meet at minus forty"
        ]
    );
}

/// A test of an abstract base class is detected once, in the base class's file, and the
/// runner lists it once for each class that derives from it.
#[test]
fn detect_044_inherited_tests_are_detected_once() {
    let test = expected_test(Language::CSharp, "xunit", "FindsASavedAccount");
    assert_eq!(test.file, "AccountStoreTests.cs");
    assert_eq!(
        test.runner,
        [
            "Auth.Tests.MemoryAccountStoreTests.FindsASavedAccount",
            "Auth.Tests.SortedAccountStoreTests.FindsASavedAccount"
        ]
    );
    let test = expected_test(Language::CSharp, "mstest", "LoadsTheSavedStock");
    assert_eq!(test.file, "StockStoreTests.cs");
    assert_eq!(
        test.runner,
        [
            "Inventory.Tests.MemoryStockStoreTests.LoadsTheSavedStock",
            "Inventory.Tests.LatestStockStoreTests.LoadsTheSavedStock"
        ]
    );
}
