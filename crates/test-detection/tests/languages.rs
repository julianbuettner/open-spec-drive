//! Languages, frameworks and the detection shared by all languages (specs/detection/common.md).

use serde::Deserialize;
use test_detection::{Language, Test};

fn framework_names(language: Language) -> Vec<&'static str> {
    language.frameworks().iter().map(|f| f.name()).collect()
}

#[test]
fn detect_001_lists_languages_with_their_frameworks() {
    assert_eq!(
        Language::ALL,
        [Language::Rust, Language::TypeScript, Language::CSharp]
    );
    assert_eq!(
        framework_names(Language::Rust),
        ["libtest", "rstest", "Tokio"]
    );
    assert_eq!(
        framework_names(Language::TypeScript),
        ["Vitest", "Jest", "Mocha"]
    );
    assert_eq!(
        framework_names(Language::CSharp),
        ["xUnit", "NUnit", "MSTest"]
    );
}

#[test]
fn detect_001_every_framework_shows_how_its_tests_start() {
    let examples: Vec<&str> = Language::Rust
        .frameworks()
        .iter()
        .map(|f| f.example())
        .collect();
    assert_eq!(examples, ["#[test]", "#[rstest]", "#[tokio::test]"]);
    for framework in Language::TypeScript.frameworks() {
        assert!(framework.example().starts_with("test(") || framework.example().starts_with("it("));
    }
    let examples: Vec<&str> = Language::CSharp
        .frameworks()
        .iter()
        .map(|f| f.example())
        .collect();
    assert_eq!(examples, ["[Fact]", "[Test]", "[TestMethod]"]);
}

#[derive(Deserialize)]
struct CodeRoot {
    language: Language,
}

#[test]
fn detect_002_config_names_the_language_as_the_crate_does() {
    for language in Language::ALL {
        let toml = format!("language = \"{}\"", language.name());
        let root: CodeRoot = toml::from_str(&toml).unwrap();
        assert_eq!(root.language, language);
    }
    assert_eq!(Language::Rust.name(), "rust");
    assert_eq!(Language::TypeScript.name(), "typescript");
    assert_eq!(Language::CSharp.name(), "csharp");
}

#[test]
fn detect_002_other_spellings_are_no_language() {
    for name in [
        "Rust",
        "TypeScript",
        "ts",
        "python",
        "CSharp",
        "c#",
        "cs",
        "c_sharp",
    ] {
        let toml = format!("language = \"{name}\"");
        assert!(toml::from_str::<CodeRoot>(&toml).is_err(), "{name}");
    }
}

#[test]
fn detect_003_a_test_has_name_file_and_line_of_its_name() {
    let source = "/// Locks the account.\n#[test]\n#[should_panic]\nfn auth_003_locks() {}\n";
    let tests = Language::Rust.detect_tests("src/auth.rs", source).unwrap();
    let expected = Test {
        name: "auth_003_locks".into(),
        file: "src/auth.rs".into(),
        line: 4,
    };
    assert_eq!(tests, [expected]);
}

#[test]
fn detect_003_typescript_test_on_several_lines_has_the_line_of_its_name() {
    let source = "test(\n  \"AUTH-003 locks\",\n  () => {},\n);\n";
    let tests = Language::TypeScript
        .detect_tests("src/auth.test.ts", source)
        .unwrap();
    assert_eq!(
        (tests[0].name.as_str(), tests[0].line),
        ("AUTH-003 locks", 2)
    );
}

#[test]
fn detect_003_line_numbers_count_windows_line_breaks_once() {
    let rust = Language::Rust
        .detect_tests("a.rs", "// x\r\n\r\n#[test]\r\nfn a_1() {}\r\n")
        .unwrap();
    let typescript = Language::TypeScript
        .detect_tests("a.test.ts", "// x\r\n\r\ntest(\"A-1\", () => {});\r\n")
        .unwrap();
    assert_eq!((rust[0].line, typescript[0].line), (4, 3));
}

#[test]
fn detect_004_lists_the_tests_of_many_files_and_skips_other_files() {
    let files = [
        ("src/a.rs", "#[test]\nfn a_001() {}\n"),
        ("README.md", "# not code"),
        ("web/a.test.ts", "test(\"A-002\", () => {});"),
        (
            "src/b.rs",
            "#[test]\nfn a_003() {}\n#[test]\nfn a_004() {}\n",
        ),
    ];
    let names: Vec<String> = Language::Rust
        .detect_tests_in(files)
        .map(|test| test.unwrap().name)
        .collect();
    assert_eq!(names, ["a_001", "a_003", "a_004"]);
}

#[test]
fn detect_004_takes_paths_and_contents_of_owned_files() {
    let files = [(
        String::from("src/a.test.tsx"),
        String::from("it(\"A-001\", () => <p/>);"),
    )];
    let pairs = files
        .iter()
        .map(|(path, content)| (path.as_str(), content.as_str()));
    let tests: Vec<Test> = Language::TypeScript
        .detect_tests_in(pairs)
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(tests[0].file, "src/a.test.tsx");
}

#[test]
fn detect_008_names_in_comments_strings_and_helpers_are_no_tests() {
    let rust = "// #[test] fn a_001() {}\n/// #[test]\nfn a_002_helper() {}\nconst NAME: &str = \"#[test] fn a_003() {}\";\n#[cfg(test)]\nfn a_004_test_only_helper() {}\n";
    assert_eq!(Language::Rust.detect_tests("src/a.rs", rust).unwrap(), []);
    let typescript = "// test(\"A-001\", () => {})\n/* it(\"A-002\") */\nconst text = 'test(\"A-003\", () => {})';\nexpect(\"A-004\").toBe(1);\n";
    let tests = Language::TypeScript
        .detect_tests("src/a.test.ts", typescript)
        .unwrap();
    assert_eq!(tests, []);
    let csharp = "// [Fact] public void A() { }\npublic class T\n{\n    public void B_Helper() { var text = \"[Test] public void C() { }\"; }\n}\n";
    let tests = Language::CSharp.detect_tests("T.cs", csharp).unwrap();
    assert_eq!(tests, []);
}

#[test]
fn detect_008_an_empty_file_has_no_tests() {
    for language in Language::ALL {
        assert_eq!(language.detect_tests("empty", "").unwrap(), []);
    }
}
