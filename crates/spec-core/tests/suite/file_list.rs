//! A repository given as a file list, as read from an archive or a git commit.

use spec_core::files::{is_relevant_file, spec_sources};
use spec_core::{Placeholders, detect_code, map_to_specs, validate};

use crate::support::{CONFIG, INDEX, LOGIN, VALID, source_file};

const CONFIG_WITH_CODE: &str = r#"
code_roots = [{ path = ".", language = "rust" }]
"#;

const TESTS: &str = "
#[test]
fn auth_001_signs_in() {}
";

#[test]
fn specs_and_tests_come_from_the_file_list() {
    let config = format!("{CONFIG_WITH_CODE}{CONFIG}");
    let files = [
        source_file("specs/config.toml", &config),
        source_file(LOGIN, VALID),
        source_file("specs/index.md", INDEX),
        source_file("specs/shop/index.md", INDEX),
        source_file("specs/shop/auth/index.md", INDEX),
        source_file("src/lib.rs", TESTS),
        source_file("target/debug/build.rs", TESTS),
        source_file(".hidden/lib.rs", TESTS),
    ];
    let sources = spec_sources(&files).unwrap();
    let validation = validate(&sources, Placeholders::Rejected);
    assert_eq!(validation.diagnostics, []);
    let config = validation.config.as_ref().unwrap();
    let detected = detect_code(&files, config);
    let mapping = map_to_specs(&validation.specs, &config.prefixes(), &detected);
    let tests: Vec<&str> = mapping
        .items_of("AUTH-001")
        .iter()
        .map(|item| item.file.as_str())
        .collect();
    assert_eq!(tests, ["src/lib.rs"]);
}

#[test]
fn without_config_there_are_no_specs() {
    assert!(spec_sources(&[source_file(LOGIN, VALID)]).is_none());
}

#[test]
fn only_specs_and_code_are_read() {
    assert!(is_relevant_file("specs/shop/auth/login.md"));
    assert!(is_relevant_file("crates/core/src/lib.rs"));
    assert!(is_relevant_file("clippy.toml"));
    assert!(!is_relevant_file("assets/logo.png"));
}
