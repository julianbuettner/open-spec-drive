# Code

## BUILD-001 Source files MUST NOT exceed 500 lines, except generated files.
- Status: implemented
- Verification: test
- Kind: technical

Long files hide structure; a hard limit forces splitting.

### Scenario: Long file
- WHEN a Rust or TypeScript source file has 501 lines
- THEN the file length test fails and names the file

## BUILD-002 Functions SHOULD NOT exceed 40 lines.
- Status: implemented
- Verification: review
- Kind: technical

Short functions show their single level of abstraction; clippy `too_many_lines` with threshold 40 enforces it.

## BUILD-003 Code outside tests MUST NOT call `unwrap()` or `expect()`.
- Status: implemented
- Verification: review
- Kind: technical

A panic in a library takes down the program that uses it; errors are handled or returned.

## BUILD-004 The crate `spec-core` MUST NOT read files, the environment or the network; callers pass each file's path and content.
- Status: implemented
- Verification: review
- Kind: technical

The `spec` command reads a repository from disk, another program reads it from an archive or a git commit; without I/O, both run the same validator, and it is tested without files.
The crate `test-detection` keeps the same rule (DETECT-006).

## BUILD-005 Library crates MUST define their errors with `thiserror`, and only binaries use `anyhow`.
- Status: implemented
- Verification: review
- Kind: technical

Typed errors let callers react; binaries only report.
