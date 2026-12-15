//! Rust tests (specs/detection/languages/rust.md).

// Tests may panic (BUILD-003).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use test_detection::{Language, Test};

fn found(source: &str) -> Vec<(String, usize)> {
    let tests = Language::Rust.detect_tests("src/lib.rs", source).unwrap();
    tests
        .into_iter()
        .map(|test| (test.name, test.line))
        .collect()
}

fn names(source: &str) -> Vec<String> {
    found(source).into_iter().map(|(name, _)| name).collect()
}

#[test]
fn detect_009_detects_async_tokio_test() {
    let tests = Language::Rust
        .detect_tests(
            "src/chat.rs",
            "#[tokio::test]\nasync fn chat_001_starts() {}\n",
        )
        .unwrap();
    let expected = Test {
        name: "chat_001_starts".into(),
        file: "src/chat.rs".into(),
        line: 2,
    };
    assert_eq!(tests, [expected]);
}

#[test]
fn detect_009_detects_every_attribute_whose_last_segment_is_test_or_rstest() {
    let source = "#[test]\nfn a_001() {}\n#[rstest]\nfn a_002(#[values(1, 2)] n: u8) {}\n#[rstest::rstest]\nfn a_003() {}\n#[tokio::test(flavor = \"multi_thread\")]\nasync fn a_004() {}\n#[sqlx::test]\nasync fn a_005(pool: PgPool) {}\n#[::core::prelude::v1::test]\nfn a_006() {}\n";
    assert_eq!(
        names(source),
        ["a_001", "a_002", "a_003", "a_004", "a_005", "a_006"]
    );
}

#[test]
fn detect_009_other_attributes_make_no_test() {
    let source = "#[test_case(1)]\nfn a_001(n: u8) {}\n#[my_test]\nfn a_002() {}\n#[bench]\nfn a_003() {}\n#[cfg(test)]\nfn a_004() {}\n#[test::other]\nfn a_005() {}\nfn a_006_no_attribute() {}\n";
    assert_eq!(names(source), Vec::<String>::new());
}

#[test]
fn detect_009_test_among_other_attributes_and_with_visibility() {
    let source = "#[ignore = \"slow\"]\n#[test]\n#[should_panic(expected = \"x\")]\npub(crate) fn a_001() {}\n#[test]\nunsafe fn a_002() {}\n";
    assert_eq!(
        found(source),
        [("a_001".to_string(), 4), ("a_002".to_string(), 6)]
    );
}

#[test]
fn detect_010_detects_tests_in_inline_modules_only_with_test_attributes() {
    let source = "fn chat_002_helper() {}\n#[cfg(test)]\nmod tests {\n    mod inner {\n        #[rstest]\n        fn chat_003_case() {}\n        #[test]\n        fn chat_004_plain() {}\n    }\n}\n";
    assert_eq!(
        found(source),
        [
            ("chat_003_case".to_string(), 6),
            ("chat_004_plain".to_string(), 8)
        ]
    );
}

#[test]
fn detect_010_keeps_the_order_of_the_file() {
    let source = "#[test]\nfn b_001() {}\nmod m {\n    #[test]\n    fn a_001() {}\n}\n#[test]\nfn c_001() {}\n";
    assert_eq!(names(source), ["b_001", "a_001", "c_001"]);
}

#[test]
fn detect_010_ignores_function_bodies_impl_blocks_and_module_files() {
    let source = "fn outer() {\n    #[test]\n    fn a_001_inner() {}\n}\nstruct S;\nimpl S {\n    #[test]\n    fn a_002_method() {}\n}\ntrait T {\n    #[test]\n    fn a_003_trait() {}\n}\n#[cfg(test)]\nmod tests;\n";
    assert_eq!(names(source), Vec::<String>::new());
}

#[test]
fn detect_011_tests_generated_by_macros_are_not_detected() {
    let source = "macro_rules! case {\n    ($name:ident) => {\n        #[test]\n        fn $name() {}\n    };\n}\ncase!(a_001_generated);\n#[test]\nfn a_002_written() {}\n";
    assert_eq!(names(source), ["a_002_written"]);
}

#[test]
fn detect_032_doc_tests_are_not_detected() {
    let source = "//! ```\n//! # #[test] fn a_001() {}\n//! ```\n\n/// ```\n/// #[test]\n/// fn a_002() {}\n/// assert_eq!(add(2, 3), 5);\n/// ```\npub fn add(a: u32, b: u32) -> u32 {\n    a + b\n}\n";
    assert_eq!(names(source), Vec::<String>::new());
}
