//! TypeScript tests (specs/detection/languages/typescript.md).

// Tests may panic (BUILD-003).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use test_detection::{Language, Test};

fn found(path: &str, source: &str) -> Vec<(String, usize)> {
    let tests = Language::TypeScript.detect_tests(path, source).unwrap();
    tests
        .into_iter()
        .map(|test| (test.name, test.line))
        .collect()
}

fn names(source: &str) -> Vec<String> {
    let found = found("src/a.test.ts", source);
    found.into_iter().map(|(name, _)| name).collect()
}

#[test]
fn detect_012_detects_vitest_test_of_a_page() {
    let source = "import { test } from \"vitest\";\n\ntest(\"UI-032: the report starts with status, commit and the numbers\", () => {});\n";
    let tests = Language::TypeScript
        .detect_tests("src/pages/ScanPage.test.tsx", source)
        .unwrap();
    let expected = Test {
        name: "UI-032: the report starts with status, commit and the numbers".into(),
        file: "src/pages/ScanPage.test.tsx".into(),
        line: 3,
    };
    assert_eq!(tests, [expected]);
}

#[test]
fn detect_012_detects_it_and_test_inside_describe_blocks() {
    let source = "describe(\"chat\", () => {\n  it('CHAT-001 starts', async () => {});\n  describe(\"inner\", () => {\n    test.skip(`CHAT-002 waits`, () => {});\n  });\n});\n";
    assert_eq!(
        found("src/chat.test.ts", source),
        [
            ("CHAT-001 starts".to_string(), 2),
            ("CHAT-002 waits".to_string(), 4)
        ]
    );
}

#[test]
fn detect_012_detects_tests_at_any_depth() {
    let source = "function suite(name: string) {\n  if (name) {\n    for (const x of [1]) {\n      test(\"A-001 deep\", () => {\n        it(\"A-002 nested in a test\", () => {});\n      });\n    }\n  }\n}\nexport default { run: () => it(\"A-003 in an object\", () => {}) };\n";
    assert_eq!(
        names(source),
        ["A-001 deep", "A-002 nested in a test", "A-003 in an object"]
    );
}

#[test]
fn detect_012_unescapes_the_name() {
    let source =
        "test('A-001 it\\'s \\u0041', () => {});\ntest(\"A-002 \\\"quoted\\\"\", () => {});\n";
    assert_eq!(names(source), ["A-001 it's A", "A-002 \"quoted\""]);
}

#[test]
fn detect_012_other_functions_are_no_tests() {
    let source = "describe(\"A-001\", () => {});\nsuite(\"A-002\", () => {});\nspecify(\"A-003\", () => {});\nfoo.test(\"A-004\");\nfoo.it(\"A-005\");\nnew test(\"A-006\");\n";
    assert_eq!(names(source), Vec::<String>::new());
}

#[test]
fn detect_013_detects_variants_of_it_and_test() {
    let source = "it.only(\"A-001\", () => {});\ntest.skip(\"A-002\", () => {});\ntest.todo(\"A-003\");\ntest.concurrent(\"A-004\", async () => {});\nit.skip(\"A-005\", () => {});\ntest.fails(\"A-006\", () => {});\n";
    assert_eq!(
        names(source),
        ["A-001", "A-002", "A-003", "A-004", "A-005", "A-006"]
    );
}

#[test]
fn detect_013_variants_of_variants_and_computed_members_are_not_detected() {
    let source =
        "test.skip.each([1])(\"A-001 %i\", () => {});\ntest[\"skip\"](\"A-002\", () => {});\n";
    assert_eq!(names(source), Vec::<String>::new());
}

#[test]
fn detect_014_ignores_names_that_are_no_literal() {
    let source = "const name = \"CHAT-004\";\ntest(name, () => {});\ntest(`CHAT-005 ${name}`, () => {});\ntest(\"CHAT-\" + \"006\", () => {});\ntest.each([[1]])(\"CHAT-007 %i\", () => {});\nit(String(\"CHAT-008\"), () => {});\ntest();\n";
    assert_eq!(names(source), Vec::<String>::new());
}

#[test]
fn detect_014_detects_template_literal_without_substitutions() {
    assert_eq!(names("test(`A-001 plain`, () => {});"), ["A-001 plain"]);
}

#[test]
fn detect_014_names_with_lone_surrogates_are_not_detected() {
    let source = "test(\"A-001 \\uD800\", () => {});\ntest(\"A-002\", () => {});\n";
    assert_eq!(names(source), ["A-002"]);
}

#[test]
fn detect_015_ts_files_have_no_jsx_and_tsx_files_have_it() {
    let generic_arrow =
        "const id = <T,>(x: T) => x;\nconst cast = <string>id(\"\");\ntest(\"A-001\", () => {});\n";
    assert_eq!(names(generic_arrow), ["A-001"]);
    let jsx = "test(\"A-002\", () => {\n  render(<Page title=\"x\" />);\n});\n";
    assert_eq!(found("src/Page.test.tsx", jsx), [("A-002".to_string(), 1)]);
    assert!(
        Language::TypeScript
            .detect_tests("src/Page.test.ts", jsx)
            .is_err()
    );
}

#[test]
fn detect_015_module_extensions_and_unknown_extensions_are_typescript() {
    for path in ["src/a.test.mts", "src/a.test.cts", "src/a.test"] {
        let source = "const id = <T,>(x: T): T => x;\ntest(\"A-001\", () => {});\n";
        assert_eq!(found(path, source), [("A-001".to_string(), 2)], "{path}");
    }
}

#[test]
fn detect_031_detects_the_focused_and_skipped_forms_of_jest_and_mocha() {
    let source = "fit(\"A-001\", () => {});\nxit(\"A-002\", () => {});\nxtest(\"A-003\", () => {});\nfit.failing(\"A-004\", () => {});\nxit.each([1])(\"A-005 %i\", () => {});\nxdescribe(\"A-006\", () => {});\n";
    assert_eq!(names(source), ["A-001", "A-002", "A-003", "A-004"]);
}
