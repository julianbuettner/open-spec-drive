use crate::support::{rule_ids, source_file};
use spec_core::{
    Config, Coverage, Detected, ItemKind, LintRule, Spec, Status, Test, Verification, check,
    coverage_of, detect_code, map_to_specs, parse_config,
};

const PREFIXES: [&str; 3] = ["AUTH", "RT", "CHAT"];

fn spec(id: &str, status: Status, verification: Verification) -> Spec {
    Spec {
        id: id.to_string(),
        statement: "Users MUST sign in.".to_string(),
        file: "specs/shop/auth/login.md".to_string(),
        line: 3,
        status: Some(status),
        verification: Some(verification),
        scan_excluded: false,
        technical: false,
        rationale: None,
        text: format!("## {id} Users MUST sign in."),
    }
}

fn tests_named(names: &[&str]) -> Detected {
    let tests = names
        .iter()
        .map(|name| Test {
            name: name.to_string(),
            file: "src/lib.rs".to_string(),
            line: 7,
        })
        .collect();
    Detected {
        tests,
        ..Detected::default()
    }
}

/// A config with one code root of the language at the path.
fn code_root(path: &str, language: &str) -> Config {
    let config = format!(
        "domains = []\ncode_roots = [{{ path = \"{path}\", language = \"{language}\" }}]\n"
    );
    parse_config(&source_file("specs/config.toml", &config)).unwrap()
}

/// What detection finds in the files, given as path and content.
fn detect(config: &Config, files: &[(&str, &str)]) -> Detected {
    let files: Vec<_> = files
        .iter()
        .map(|(path, content)| source_file(path, content))
        .collect();
    detect_code(&files, config)
}

/// The lint rules of a `clippy.toml` at the top of a Rust code root.
fn rules_from(clippy_toml: &str) -> Detected {
    detect(&code_root(".", "rust"), &[("clippy.toml", clippy_toml)])
}

fn check_with(specs: &[Spec], detected: &Detected) -> Vec<spec_core::Diagnostic> {
    check(specs, &map_to_specs(specs, &PREFIXES, detected))
}

#[test]
fn cover_001_maps_rust_test_name() {
    let specs = [spec("AUTH-003", Status::Implemented, Verification::Test)];
    let mapping = map_to_specs(
        &specs,
        &PREFIXES,
        &tests_named(&["auth_003_locks_after_5_fails"]),
    );
    let names: Vec<&str> = mapping
        .items_of("AUTH-003")
        .iter()
        .map(|item| item.name.as_str())
        .collect();
    assert_eq!(names, ["auth_003_locks_after_5_fails"]);
}

#[test]
fn cover_001_ignores_case_and_accepts_hyphen() {
    let specs = [spec("AUTH-003", Status::Implemented, Verification::Test)];
    let detected = tests_named(&[
        "Auth_003_locks",
        "AUTH-003: locks after 5 fails",
        "authx_003",
        "auth003",
    ]);
    let mapping = map_to_specs(&specs, &PREFIXES, &detected);
    assert_eq!(mapping.items_of("AUTH-003").len(), 2);
}

#[test]
fn cover_003_detects_tests_in_a_rust_code_root() {
    let source = "#[tokio::test]\nasync fn chat_001_starts() {}\n";
    let detected = detect(&code_root(".", "rust"), &[("src/chat.rs", source)]);
    assert_eq!(
        detected.tests,
        [Test {
            name: "chat_001_starts".into(),
            file: "src/chat.rs".into(),
            line: 2
        }]
    );
}

#[test]
fn cover_003_warns_about_unparsable_file_and_detects_the_others() {
    let files = [
        ("src/broken.rs", "fn ("),
        ("src/chat.rs", "#[test]\nfn chat_001_starts() {}\n"),
    ];
    let detected = detect(&code_root(".", "rust"), &files);
    assert_eq!(rule_ids(&detected.diagnostics), ["COVER-003"]);
    let diagnostic = &detected.diagnostics[0];
    assert!(!diagnostic.is_error());
    assert_eq!(diagnostic.file, "src/broken.rs");
    assert!(
        diagnostic
            .message
            .starts_with("cannot parse the file, so its tests are not detected"),
        "{}",
        diagnostic.message
    );
    assert_eq!(detected.tests[0].name, "chat_001_starts");
}

#[test]
fn cover_014_detects_vitest_test_of_a_page() {
    let source = "import { test } from \"vitest\";\n\ntest(\"UI-032: the report starts with status, commit and the numbers\", () => {});\n";
    let detected = detect(
        &code_root("frontend", "typescript"),
        &[("frontend/src/pages/ScanPage.test.tsx", source)],
    );
    assert_eq!(
        detected.tests,
        [Test {
            name: "UI-032: the report starts with status, commit and the numbers".into(),
            file: "frontend/src/pages/ScanPage.test.tsx".into(),
            line: 3
        }]
    );
}

#[test]
fn cover_014_detects_it_and_test_inside_describe_blocks() {
    let source = "describe(\"chat\", () => {\n  it('CHAT-001 starts', async () => {});\n  describe(\"inner\", () => {\n    test(\"CHAT-002 waits\", () => {});\n  });\n});\n";
    let detected = detect(
        &code_root(".", "typescript"),
        &[("src/chat.test.ts", source)],
    );
    let found: Vec<(&str, usize)> = detected
        .tests
        .iter()
        .map(|test| (test.name.as_str(), test.line))
        .collect();
    assert_eq!(found, [("CHAT-001 starts", 2), ("CHAT-002 waits", 4)]);
}

#[test]
fn cover_014_warns_about_unparsable_file() {
    let files = [("src/broken.test.ts", "test(\"CHAT-001\", () => {")];
    let detected = detect(&code_root(".", "typescript"), &files);
    assert_eq!(rule_ids(&detected.diagnostics), ["COVER-014"]);
    assert!(!detected.diagnostics[0].is_error());
    assert_eq!(detected.diagnostics[0].line, Some(1));
    assert_eq!(detected.tests, []);
}

#[test]
fn cover_014_typescript_code_root_skips_build_output() {
    let files = [
        ("frontend/src/a.test.ts", "test(\"CHAT-001 a\", () => {});"),
        ("frontend/dist/a.test.js", "test(\"CHAT-002 b\", () => {});"),
        ("frontend/dist/b.test.ts", "test(\"CHAT-003 c\", () => {});"),
        (
            "frontend/node_modules/x/c.test.ts",
            "test(\"CHAT-004 d\", () => {});",
        ),
    ];
    let detected = detect(&code_root("frontend", "typescript"), &files);
    let names: Vec<&str> = detected
        .tests
        .iter()
        .map(|test| test.name.as_str())
        .collect();
    assert_eq!(names, ["CHAT-001 a"]);
}

#[test]
fn cover_016_detects_xunit_test_and_maps_it() {
    let source = "public class AccountTests\n{\n    [Fact]\n    public async Task Auth_003_LocksAfterThreeAttempts() { }\n}\n";
    let detected = detect(
        &code_root("backend", "csharp"),
        &[("backend/tests/AccountTests.cs", source)],
    );
    assert_eq!(
        detected.tests,
        [Test {
            name: "Auth_003_LocksAfterThreeAttempts".into(),
            file: "backend/tests/AccountTests.cs".into(),
            line: 4
        }]
    );
    let specs = [spec("AUTH-003", Status::Implemented, Verification::Test)];
    let mapping = map_to_specs(&specs, &PREFIXES, &detected);
    assert_eq!(mapping.items_of("AUTH-003").len(), 1);
}

#[test]
fn cover_016_warns_about_unparsable_file() {
    let files = [(
        "Tests.cs",
        "public class Tests\n{\n    [Fact]\n    public void Auth_001_Starts(\n}\n",
    )];
    let detected = detect(&code_root(".", "csharp"), &files);
    assert_eq!(rule_ids(&detected.diagnostics), ["COVER-016"]);
    assert!(!detected.diagnostics[0].is_error());
    assert_eq!(detected.tests, []);
}

#[test]
fn cover_016_csharp_code_root_skips_build_output() {
    let test = "class T { [Fact] public void Chat_001_A() { } }";
    let files = [
        ("Tests/T.cs", test),
        ("Tests/bin/Debug/T.cs", test),
        ("Tests/obj/T.cs", test),
    ];
    let detected = detect(&code_root(".", "csharp"), &files);
    let files: Vec<&str> = detected.tests.iter().map(|t| t.file.as_str()).collect();
    assert_eq!(files, ["Tests/T.cs"]);
}

#[test]
fn cover_005_fails_for_unknown_id() {
    let specs = [spec("AUTH-003", Status::Implemented, Verification::Test)];
    let diagnostics = check_with(
        &specs,
        &tests_named(&["auth_003_locks", "auth_401_unauthorized"]),
    );
    assert_eq!(rule_ids(&diagnostics), ["COVER-005"]);
    assert!(diagnostics[0].is_error());
    assert!(diagnostics[0].message.contains("AUTH-401"));
}

#[test]
fn cover_005_fails_for_missing_digit() {
    let specs = [spec("AUTH-003", Status::Implemented, Verification::Test)];
    let diagnostics = check_with(
        &specs,
        &tests_named(&["auth_003_locks", "auth_03_locks", "auth_0031_x"]),
    );
    assert_eq!(rule_ids(&diagnostics), ["COVER-005", "COVER-005"]);
}

#[test]
fn cover_005_ignores_prefix_without_number() {
    let specs = [spec("AUTH-003", Status::Implemented, Verification::Test)];
    let diagnostics = check_with(
        &specs,
        &tests_named(&["auth_003_locks", "auth_signs_in", "other_01"]),
    );
    assert_eq!(diagnostics, vec![]);
}

#[test]
fn cover_001_longest_id_wins() {
    let specs = ["AUTH-003", "AUTH-003-A", "AUTH-LOGIN-1"]
        .map(|id| spec(id, Status::Implemented, Verification::Test));
    let detected = tests_named(&["auth_003_a_locks", "auth_003_locks", "auth_login_1_opens"]);
    let mapping = map_to_specs(&specs, &PREFIXES, &detected);
    let names = |id: &str| -> Vec<String> {
        let items = mapping.items_of(id).iter();
        items.map(|item| item.name.clone()).collect()
    };
    assert_eq!(names("AUTH-003-A"), ["auth_003_a_locks"]);
    assert_eq!(names("AUTH-003"), ["auth_003_locks"]);
    assert_eq!(names("AUTH-LOGIN-1"), ["auth_login_1_opens"]);
    assert_eq!(mapping.diagnostics, vec![]);
}

const CLIPPY_TOML: &str = r#"too-many-lines-threshold = 40
disallowed-methods = [
  "std::env::set_var",
  { path = "std::process::exit", reason = "RT-001: exit only from main" },
]
disallowed-macros = [{ path = "std::dbg", reason = "RT-002: no debug output" }]
"#;

#[test]
fn cover_007_maps_forbidden_method() {
    let specs = [
        spec("RT-001", Status::Implemented, Verification::Lint),
        spec("RT-002", Status::Implemented, Verification::Lint),
    ];
    let mapping = map_to_specs(&specs, &PREFIXES, &rules_from(CLIPPY_TOML));
    let items = mapping.items_of("RT-001");
    assert_eq!(items.len(), 1);
    assert_eq!(
        (items[0].kind, items[0].name.as_str()),
        (ItemKind::Lint, "disallowed-methods `std::process::exit`")
    );
    assert_eq!((items[0].file.as_str(), items[0].line), ("clippy.toml", 4));
    assert_eq!(
        mapping.items_of("RT-002")[0].name,
        "disallowed-macros `std::dbg`"
    );
}

#[test]
fn cover_007_fails_for_unreadable_lint_config() {
    let detected = rules_from("too-many-lines-threshold = 40\ndisallowed-methods = 3\n");
    assert_eq!(rule_ids(&detected.diagnostics), ["COVER-007"]);
    let diagnostic = &detected.diagnostics[0];
    assert!(diagnostic.is_error());
    assert_eq!(
        (diagnostic.file.as_str(), diagnostic.line),
        ("clippy.toml", Some(2))
    );
    assert!(
        diagnostic.message.starts_with("cannot read the lint rules"),
        "{}",
        diagnostic.message
    );
    assert_eq!(detected.lint_rules, []);
}

#[test]
fn cover_008_fails_for_unknown_id_in_reason() {
    let specs = [spec("RT-001", Status::Implemented, Verification::Lint)];
    let toml = r#"disallowed-types = [{ path = "std::rc::Rc", reason = "RT-009: no Rc" }, { path = "std::cell::Cell", reason = "RT-09: no Cell" }]"#;
    let diagnostics = check_with(&specs, &rules_from(&format!("{CLIPPY_TOML}{toml}\n")));
    assert_eq!(rule_ids(&diagnostics), ["COVER-008"; 3]);
    let messages: Vec<&str> = diagnostics.iter().map(|d| d.message.as_str()).collect();
    assert!(
        messages.iter().any(|m| m.contains("`RT-009`"))
            && messages.iter().any(|m| m.contains("`RT-09`"))
    );
}

#[test]
fn cover_009_warns_about_implemented_spec_without_test() {
    let specs = [
        spec("AUTH-001", Status::Implemented, Verification::Test),
        spec("AUTH-002", Status::Implemented, Verification::Review),
        spec("AUTH-003", Status::Planned, Verification::Test),
        spec("AUTH-004", Status::Open, Verification::Lint),
    ];
    let diagnostics = check_with(&specs, &Detected::default());
    assert_eq!(rule_ids(&diagnostics), ["COVER-009"]);
    assert!(!diagnostics[0].is_error());
    assert!(
        diagnostics[0]
            .message
            .contains("implemented spec `AUTH-001`")
    );
}

#[test]
fn cover_010_warns_about_planned_spec_with_test() {
    let specs = [spec("AUTH-003", Status::Planned, Verification::Test)];
    let diagnostics = check_with(&specs, &tests_named(&["auth_003_locks"]));
    assert_eq!(rule_ids(&diagnostics), ["COVER-010"]);
    assert!(!diagnostics[0].is_error());
}

#[test]
fn cover_010_open_spec_with_test_gives_no_warning() {
    let specs = [spec("AUTH-003", Status::Open, Verification::Test)];
    let diagnostics = check_with(&specs, &tests_named(&["auth_003_locks_after_5_fails"]));
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn cover_011_review_spec_is_never_covered() {
    let specs = [
        spec("AUTH-004", Status::Implemented, Verification::Review),
        spec("AUTH-005", Status::Implemented, Verification::Test),
    ];
    let mapping = map_to_specs(
        &specs,
        &PREFIXES,
        &tests_named(&["auth_004_reviewed", "auth_005_tested"]),
    );
    assert_eq!(coverage_of(&specs[0], &mapping), Coverage::Review);
    assert_eq!(coverage_of(&specs[1], &mapping), Coverage::Covered);
}

#[test]
fn lint_rule_without_reason_is_not_mapped() {
    let rules: Vec<LintRule> = rules_from(CLIPPY_TOML).lint_rules;
    assert_eq!(rules[0].reason, "");
    assert_eq!(rules.len(), 3);
}
