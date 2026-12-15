//! Lint rules (specs/detection/lint-rules.md).

// Tests may panic (BUILD-003).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use test_detection::{Language, LintRule};

const CLIPPY_TOML: &str = r#"too-many-lines-threshold = 40
disallowed-methods = [
  "std::env::set_var",
  { path = "std::process::exit", reason = "RT-001: exit only from main" },
]
disallowed-macros = [{ path = "std::dbg", reason = "RT-002: no debug output" }]
"#;

fn rules(content: &str) -> Vec<LintRule> {
    Language::Rust
        .detect_lint_rules("clippy.toml", content)
        .unwrap()
}

#[test]
fn detect_016_rust_lint_config_is_clippy_toml_and_typescript_and_csharp_have_none() {
    assert_eq!(Language::Rust.lint_config_file(), Some("clippy.toml"));
    assert_eq!(Language::TypeScript.lint_config_file(), None);
    assert_eq!(Language::CSharp.lint_config_file(), None);
}

#[test]
fn detect_016_typescript_and_csharp_have_no_lint_rules() {
    for language in [Language::TypeScript, Language::CSharp] {
        let rules = language
            .detect_lint_rules("clippy.toml", CLIPPY_TOML)
            .unwrap();
        assert_eq!(rules, []);
    }
    let banned = "T:System.DateTime;RT-004: use the clock\n";
    let rules = Language::CSharp
        .detect_lint_rules("BannedSymbols.txt", banned)
        .unwrap();
    assert_eq!(rules, []);
}

#[test]
fn detect_017_detects_forbidden_method_with_reason_file_and_line() {
    let rules = rules(CLIPPY_TOML);
    let expected = LintRule {
        name: "disallowed-methods `std::process::exit`".into(),
        reason: "RT-001: exit only from main".into(),
        file: "clippy.toml".into(),
        line: 4,
    };
    assert_eq!(rules[1], expected);
}

#[test]
fn detect_017_detects_methods_types_and_macros() {
    let content = r#"disallowed-macros = ["std::dbg"]
disallowed-types = [{ path = "std::rc::Rc", reason = "RT-009: no Rc" }]
disallowed-methods = ["std::thread::sleep"]
"#;
    let found: Vec<(String, usize)> = rules(content)
        .into_iter()
        .map(|rule| (rule.name, rule.line))
        .collect();
    let expected = [
        ("disallowed-methods `std::thread::sleep`", 3),
        ("disallowed-types `std::rc::Rc`", 2),
        ("disallowed-macros `std::dbg`", 1),
    ];
    assert_eq!(found, expected.map(|(name, line)| (name.to_string(), line)));
}

#[test]
fn detect_017_line_of_an_entry_on_several_lines_is_its_first() {
    let content = "disallowed-types = [\n  {\n    path = \"std::rc::Rc\",\n    reason = \"RT-009: no Rc\",\n  },\n]\n";
    assert_eq!(rules(content)[0].line, 2);
}

#[test]
fn detect_018_rule_without_reason_has_an_empty_reason() {
    let rules = rules(CLIPPY_TOML);
    assert_eq!(rules.len(), 3);
    assert_eq!(rules[0].name, "disallowed-methods `std::env::set_var`");
    assert_eq!(rules[0].reason, "");
    let table = self::rules("disallowed-methods = [{ path = \"std::process::abort\" }]");
    assert_eq!(table[0].reason, "");
}

#[test]
fn detect_019_ignores_other_keys() {
    let content = r#"msrv = "1.100"
too-many-lines-threshold = 40
allow-unwrap-in-tests = true
disallowed-names = ["foo"]
disallowed-methods = [
  { path = "std::fs::remove_dir_all", reason = "RT-003: no deletes", replacement = "trash::delete", allow-invalid = true },
]
"#;
    let rules = rules(content);
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].reason, "RT-003: no deletes");
}

#[test]
fn detect_019_config_without_forbidden_items_has_no_rules() {
    assert_eq!(rules(""), []);
    assert_eq!(rules("too-many-lines-threshold = 40\n"), []);
}
