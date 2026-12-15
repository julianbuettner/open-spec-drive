# Rust tests

## DETECT-009 A Rust function MUST be detected as a test if it has an attribute whose last path segment is `test` or `rstest`.
- Status: implemented
- Verification: test

The attributes of libtest, rstest and Tokio end in these names, and so do those of other crates, such as `#[sqlx::test]`.
`#[test_case(…)]` ends in `test_case` and is not detected.

### Scenario: Async test
- WHEN a source file contains `#[tokio::test] async fn chat_001_starts()`
- THEN the test `chat_001_starts` is detected

## DETECT-010 Rust tests MUST be detected at the top of a file and in inline modules at any depth, but not in function bodies, `impl` blocks or traits.
- Status: implemented
- Verification: test

The test harness runs no test functions from function bodies, and an associated function cannot be a test.
A module in a file of its own, `mod tests;`, is detected when its file is passed.

## DETECT-011 Detection of Rust tests MUST NOT expand macros, so a test that a macro call generates is not detected.
- Status: implemented
- Verification: test
- Depends on: DETECT-007

Expanding macros needs the compiler and the project's dependencies, which detection does without.
A test written by a macro has a name only after expansion.

## DETECT-032 A doc test MUST NOT be detected as a test.
- Status: implemented
- Verification: test
- Depends on: DETECT-008

A doc test is a code block in a doc comment, which `cargo test` runs under a name made of its file, item and line, such as `src/lib.rs - add (line 8)`; it has no name of its own that could carry a spec ID.
