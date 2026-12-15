# Examples and test runners

## DETECT-033 Every supported test framework MUST have an example project in `examples/<language>/<framework>/` of the crate `test-detection`, run by the framework's own runner, with the tests that detection finds in it checked in as `expected.toml`.
- Status: implemented
- Verification: test
- Depends on: DETECT-001

Detection guesses from the source what a test runner collects when it runs; a real project with the tricky shapes of its framework, such as nested modules and `describe` blocks, async, parameterised, skipped and focused tests, names in comments and strings and tests a macro writes, shows where the guess holds.
The folder names are the language's name and the framework's name in lower case, such as `examples/rust/tokio`.

## DETECT-034 Detection MUST find exactly the tests of an example's `expected.toml`, by name, file and line, in all files of the example outside the skipped folders.
- Status: implemented
- Verification: test
- Depends on: DETECT-033, DETECT-004, DETECT-021

The test reads the example's files from disk like a caller and needs no toolchain, so it runs with every `cargo test`.

## DETECT-035 For every example, detection MUST find each test that the framework's runner lists, except where DETECT-011, DETECT-012, DETECT-013, DETECT-014, DETECT-032 or DETECT-043 say that such a test is not detected, and nothing that the runner does not list.
- Status: implemented
- Verification: test
- Depends on: DETECT-033, DETECT-036, DETECT-037

The comparison needs the toolchains of all examples and is not part of a plain `cargo test`; `mise run ci` and the job `runners` run it.
Every test that the runner lists and detection does not find names the spec that says why in `expected.toml`.

## DETECT-036 Detection MUST give a test's own name, without the module path, the namespace and classes, or the titles of the enclosing `describe` blocks that the runners put before it.
- Status: implemented
- Verification: test
- Depends on: DETECT-003

The module path and the blocks come from the structure of a project, a spec ID from the name its author gave the test.
Runners name a test differently: `cargo test` by its module path, Vitest and Jest with the titles of the blocks separated by ` > `, Mocha with the titles separated by spaces, the .NET runners by namespace and class, such as `Shop.Tests.CartTests.AddsAnItem`.

### Scenario: Test in nested `describe` blocks
- WHEN Vitest lists the test `cart > discount > takes off a percentage`
- THEN detection finds the test `takes off a percentage`

## DETECT-037 A parameterised test MUST be detected once, although its runner lists it once per case.
- Status: implemented
- Verification: test
- Depends on: DETECT-036

rstest lists each `#[case]` and each combination of `#[values]` below the function's name, such as `converts::case_2_boiling`; Vitest and Jest list a test in a `describe.each` block once per row; the .NET runners list each row of xUnit's `[InlineData]`, NUnit's `[TestCase]` and MSTest's `[DataRow]` with its arguments, such as `Converts(celsius: 100)`.
The source holds one test, with one name for its spec.

## DETECT-038 The comparison MUST ask each runner for every test it collects, skipped, todo and unfocused ones included.
- Status: implemented
- Verification: review
- Kind: technical
- Depends on: DETECT-035

A runner that hides tests would hide differences too.
`cargo test -- --list` lists every test, ignored ones too; `vitest list` leaves out skipped tests and parses files statically, so Vitest and Jest run the tests and report each with its status through their JSON reporters; Mocha lists its tests with `--dry-run` and its JSON reporter, one file at a time, because a focused test hides the tests of every other file of a run.
