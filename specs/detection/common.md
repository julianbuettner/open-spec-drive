# Languages and frameworks

## DETECT-001 The library MUST list the languages it supports, Rust, TypeScript and C#, each with the test frameworks whose tests it detects and how a test of each framework starts.
- Status: implemented
- Verification: test

A program shows its users what a code root can hold without reading the library's code.
The frameworks of Rust are libtest (`#[test]`), rstest (`#[rstest]`) and Tokio (`#[tokio::test]`); those of TypeScript are Vitest, Jest and Mocha; those of C# are xUnit (`[Fact]`), NUnit (`[Test]`) and MSTest (`[TestMethod]`).

## DETECT-002 A language MUST be named `rust`, `typescript` or `csharp` in configuration, the same name the library reports for it.
- Status: implemented
- Verification: test

The `spec` command reads the language of each code root from `specs/config.toml`, such as `{ path = "frontend", language = "typescript" }`.

## DETECT-003 A detected test MUST carry its name, the path of its file as given and the line of its name, but not its framework.
- Status: implemented
- Verification: test

The frameworks of one language write their tests the same way, so the source does not tell them apart, and mapping a test to a spec needs only its name.
Lines count from 1.

### Scenario: Call on several lines
- WHEN a TypeScript file has `test(` in line 1 and the name `"AUTH-003 locks"` in line 2
- THEN the test is detected in line 2

## DETECT-004 The tests of many files of one language MUST be listable in one call that skips the files that are no source files of the language.
- Status: implemented
- Verification: test

A program reads all files of a code root at once, among them lint configs and documentation, and wants all tests of its language.

## DETECT-005 Every language MUST be detected behind the same functions, so that adding a language adds a variant of the language type and a module of its own without changing the callers.
- Status: implemented
- Verification: review
- Kind: technical

The crate `spec-core` maps names to specs the same way for every language; only detection knows the syntax of a language.
C# was added this way.

## DETECT-006 The library MUST NOT read files, the environment or the network; callers pass each file's path and content.
- Status: implemented
- Verification: review
- Kind: technical

Programs read repositories from disk, from archives or from git commits; a library without I/O serves them all and is tested without files.

## DETECT-007 Detection MUST read a syntax tree of each source file instead of matching its text.
- Status: implemented
- Verification: review
- Kind: technical

A test name also appears in comments, in strings and in helper functions that are no tests; only a syntax tree tells a call, a definition and a comment apart, and it reports the line of the name.

## DETECT-008 A name in a comment, in a string or on a function that is no test MUST NOT be detected as a test.
- Status: implemented
- Verification: test
- Depends on: DETECT-007

### Scenario: Name in a string
- WHEN a TypeScript file contains `const text = 'test("A-003", () => {})'`
- THEN no test is detected
