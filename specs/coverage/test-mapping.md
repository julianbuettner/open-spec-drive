# Test and lint mapping

## COVER-001 A test MUST be mapped to the spec with the longest ID that starts its name, ignoring case, with `-` or `_` as separators.
- Status: implemented
- Verification: test

### Scenario: Rust test name
- WHEN a Rust test is named `auth_003_locks_after_5_fails`
- THEN it is mapped to `AUTH-003`

### Scenario: Longest ID
- WHEN the specs `AUTH-003` and `AUTH-003-A` exist and a test is named `auth_003_a_locks`
- THEN it is mapped to `AUTH-003-A`

## COVER-002 The `spec` command MUST search tests and lint rules only in the code roots listed in `specs/config.toml`, each with a path and a language.
- Status: implemented
- Verification: test

### Scenario: Subdirectory of a monorepo
- WHEN `specs/config.toml` lists only the code root `backend` with language `rust`
- THEN tests in `backend/` are found and tests in `tools/` are not

## COVER-003 In a Rust code root, the `spec` command MUST detect tests by parsing the source files, as functions with an attribute whose last path segment is `test` or `rstest`.
- Status: implemented
- Verification: test

### Scenario: Async test
- WHEN a source file contains `#[tokio::test] async fn chat_001_starts()`
- THEN the test `chat_001_starts` is detected

## COVER-004 Test and lint detection SHOULD be implemented per language behind one interface, so that further languages can be added without changing the mapping.
- Status: implemented
- Verification: review

The interface is `Language` of the crate `test-detection` (DETECT-005).

## COVER-005 `spec check` MUST fail for a test whose name starts with a known prefix and a number but with no existing ID.
- Status: implemented
- Verification: test

### Scenario: Status code read as an ID
- WHEN a test is named `auth_401_unauthorized` and `AUTH-401` does not exist
- THEN `spec check` fails

### Scenario: Missing digit
- WHEN a test is named `auth_03_locks` and only `AUTH-003` exists
- THEN `spec check` fails

## COVER-006 Test names that nearly match an ID
- Status: removed
- Verification: test

IDs no longer have exactly three digits, so a number with fewer or more digits is an unknown ID, which COVER-005 covers.

## COVER-007 A rule in `disallowed-methods`, `disallowed-types` or `disallowed-macros` of a `clippy.toml` in a Rust code root MUST be mapped to the spec whose ID starts its `reason`.
- Status: implemented
- Verification: test

### Scenario: Forbidden method
- WHEN `clippy.toml` contains `{ path = "std::process::exit", reason = "RT-001: exit only from main" }`
- THEN the rule is mapped to `RT-001`

## COVER-008 `spec check` MUST fail for a lint rule whose `reason` starts with a known prefix and a number that is not an existing ID.
- Status: implemented
- Verification: test

## COVER-009 `spec check` MUST warn about an implemented spec with `Verification: test` or `lint` that has no mapped test or lint rule.
- Status: implemented
- Verification: test

## COVER-010 `spec check` MUST warn about a planned spec that has mapped tests or lint rules, because it is not supposed to be implemented yet or its status switch might have been forgotten.
- Status: implemented
- Verification: test

### Scenario: Open spec with a test
- WHEN the spec `AUTH-003` has the status `open` and the test `auth_003_locks_after_5_fails` exists
- THEN `spec check` gives no warning about `AUTH-003`

## COVER-011 Specs with `Verification: review` MUST never count as covered by tests or lint rules.
- Status: implemented
- Verification: test

## COVER-012 Spec files MUST NOT record which tests or lint rules exist for a spec.
- Status: implemented
- Verification: review

## COVER-013 `spec tests <ID>` MUST list the tests and lint rules mapped to the given spec, with file and line.
- Status: implemented
- Verification: test

## COVER-014 In a code root of the language `typescript`, the `spec` command MUST detect as a test every call of `it` or `test` whose first argument is a string literal, also inside a `describe` block.
- Status: implemented
- Verification: test
- Depends on: COVER-003, COVER-004

The popular runners Vitest, Jest and Mocha share the syntax: a test is a call of `it` or `test` in each of them.
A monorepo needs no new rule: a subfolder that holds a project is a code root of its own (COVER-002).

### Scenario: Vitest test of a page
- WHEN a `.test.tsx` file contains `test("UI-032: the report starts with status, commit and the numbers", () => {})`
- THEN the test `UI-032: the report starts with status, commit and the numbers` is detected with its file and line

## COVER-016 In a code root of the language `csharp`, the `spec` command MUST detect as a test every method with a test attribute of xUnit, NUnit or MSTest, named by the method.
- Status: implemented
- Verification: test
- Depends on: COVER-003, COVER-004

The attributes are `[Fact]` and `[Theory]` of xUnit, `[Test]`, `[TestCase]` and `[TestCaseSource]` of NUnit and `[TestMethod]` and `[DataTestMethod]` of MSTest (DETECT-041).
The name is the method's, also when an attribute gives the test a display name (DETECT-042); C# names tests in PascalCase, so a test carries its spec ID with `_` as separator, such as `Auth_003_LocksAfterThreeAttempts` (COVER-001).

### Scenario: xUnit test
- WHEN a source file contains `[Fact] public async Task Auth_003_LocksAfterThreeAttempts()`
- THEN the test `Auth_003_LocksAfterThreeAttempts` is detected and mapped to AUTH-003

## COVER-015 Test detection MUST read a syntax tree of the source file instead of matching its text.
- Status: implemented
- Verification: review
- Depends on: COVER-004
- Kind: technical

A test name appears in comments, in strings and in helper functions that are no tests; only a syntax tree tells a call, a definition and a comment apart, and it reports the line of the name.
A parser per language reads each language best: the crate `test-detection` parses Rust with `syn` (DETECT-026), TypeScript with `oxc_parser` (DETECT-027) and C# with tree-sitter (DETECT-040), since there is no C# parser written in Rust; its grammar is C code, so building the `spec` command needs a C compiler.
