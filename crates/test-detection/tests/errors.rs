//! Errors (specs/detection/errors.md).

use test_detection::{Error, ErrorKind, Language};

#[test]
fn detect_022_unparsable_rust_file_gives_an_error_instead_of_tests() {
    let source = "#[test]\nfn a_001() {}\n\nfn (";
    let error = Language::Rust
        .detect_tests("src/broken.rs", source)
        .unwrap_err();
    assert_eq!(error.file, "src/broken.rs");
    assert_eq!(error.line, Some(4));
    assert!(
        error
            .message
            .starts_with("cannot parse the file, so its tests are not detected: "),
        "{}",
        error.message
    );
}

#[test]
fn detect_022_unparsable_typescript_file_gives_an_error_instead_of_tests() {
    let error = Language::TypeScript
        .detect_tests("src/broken.test.ts", "test(\"CHAT-001\", () => {")
        .unwrap_err();
    assert_eq!(
        (error.file.as_str(), error.line),
        ("src/broken.test.ts", Some(1))
    );
    assert!(
        error
            .message
            .starts_with("cannot parse the file, so its tests are not detected: ")
    );
}

#[test]
fn detect_022_error_names_the_line_of_the_syntax_error() {
    let source = "test(\"A-001\", () => {});\n\nconst x = ;\n";
    let error = Language::TypeScript
        .detect_tests("src/a.test.ts", source)
        .unwrap_err();
    assert_eq!(error.line, Some(3));
}

#[test]
fn detect_022_unparsable_csharp_file_gives_an_error_instead_of_tests() {
    let source = "public class T\n{\n    [Fact]\n    public void A_001() { }\n\n    public void B() { var x = ; }\n}\n";
    let error = Language::CSharp
        .detect_tests("tests/Broken.cs", source)
        .unwrap_err();
    assert_eq!(
        (error.file.as_str(), error.line),
        ("tests/Broken.cs", Some(6))
    );
    assert!(
        error
            .message
            .starts_with("cannot parse the file, so its tests are not detected: "),
        "{}",
        error.message
    );
}

#[test]
fn detect_022_csharp_error_names_the_line_of_a_missing_token() {
    let source =
        "public class T\n{\n    [Fact]\n    public void A()\n    {\n        Foo()\n    }\n}\n";
    let error = Language::CSharp.detect_tests("T.cs", source).unwrap_err();
    assert_eq!(error.line, Some(6), "{}", error.message);
}

#[test]
fn detect_022_csharp_error_names_the_line_inside_an_unclosed_class() {
    let source =
        "public class T\n{\n    [Fact]\n    public void A()\n    {\n        Foo(;\n    }\n";
    let error = Language::CSharp.detect_tests("T.cs", source).unwrap_err();
    assert_eq!(error.line, Some(6), "{}", error.message);
}

#[test]
fn detect_023_invalid_toml_gives_an_error_with_its_line() {
    let content =
        "too-many-lines-threshold = 40\ndisallowed-methods = [\n  { path = \"x\", reason = },\n]\n";
    let error = Language::Rust
        .detect_lint_rules("crates/a/clippy.toml", content)
        .unwrap_err();
    assert_eq!(
        (error.file.as_str(), error.line),
        ("crates/a/clippy.toml", Some(3))
    );
    assert!(
        error.message.starts_with("cannot read the lint rules: "),
        "{}",
        error.message
    );
}

#[test]
fn detect_023_entries_of_the_wrong_shape_give_an_error() {
    for content in [
        "disallowed-methods = \"std::process::exit\"\n",
        "disallowed-methods = [{ reason = \"RT-001: no path\" }]\n",
        "disallowed-methods = [42]\n",
    ] {
        let error = Language::Rust
            .detect_lint_rules("clippy.toml", content)
            .unwrap_err();
        assert_eq!(error.line, Some(1), "{content}");
    }
}

#[test]
fn detect_024_error_tells_kind_and_language() {
    let rust = Language::Rust.detect_tests("a.rs", "fn (").unwrap_err();
    let typescript = Language::TypeScript
        .detect_tests("a.ts", "test(")
        .unwrap_err();
    let csharp = Language::CSharp
        .detect_tests("a.cs", "class {")
        .unwrap_err();
    let lint = Language::Rust
        .detect_lint_rules("clippy.toml", "x = ")
        .unwrap_err();
    let kinds = [rust, typescript, csharp, lint].map(|error| (error.kind, error.language));
    assert_eq!(
        kinds,
        [
            (ErrorKind::UnparsableSource, Language::Rust),
            (ErrorKind::UnparsableSource, Language::TypeScript),
            (ErrorKind::UnparsableSource, Language::CSharp),
            (ErrorKind::UnreadableLintConfig, Language::Rust),
        ]
    );
}

#[test]
fn detect_024_error_displays_file_line_and_message() {
    let error = Error {
        kind: ErrorKind::UnparsableSource,
        language: Language::Rust,
        file: "src/a.rs".into(),
        line: Some(3),
        message: "cannot parse the file".into(),
    };
    assert_eq!(error.to_string(), "src/a.rs:3: cannot parse the file");
    let without_line = Error {
        line: None,
        ..error
    };
    assert_eq!(without_line.to_string(), "src/a.rs: cannot parse the file");
}

#[test]
fn detect_025_unparsable_file_does_not_stop_the_others() {
    let files = [
        ("src/a.rs", "#[test]\nfn a_001() {}\n"),
        ("src/broken.rs", "fn ("),
        ("src/b.rs", "#[test]\nfn a_002() {}\n"),
    ];
    let results: Vec<Result<String, String>> = Language::Rust
        .detect_tests_in(files)
        .map(|result| result.map(|test| test.name).map_err(|error| error.file))
        .collect();
    assert_eq!(
        results,
        [
            Ok("a_001".to_string()),
            Err("src/broken.rs".to_string()),
            Ok("a_002".to_string())
        ]
    );
}
