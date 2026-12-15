# Dependencies

## BUILD-006 Each non-trivial dependency MUST have a spec with a rationale.
- Status: implemented
- Verification: review
- Kind: technical

Each dependency is code to trust and to update.
The dependencies of the crate `test-detection` are specified next to the detection (DETECT-026 to DETECT-030, DETECT-039, DETECT-040).

## BUILD-007 Spec files MUST be parsed with `pulldown-cmark`.
- Status: implemented
- Verification: review
- Kind: technical

`pulldown-cmark` follows CommonMark, reports source offsets for line numbers and recognizes code blocks and code spans; it is widely used, for example by rustdoc and mdBook, and actively maintained.

## BUILD-008 `specs/config.toml` MUST be read with `toml` and `serde`.
- Status: implemented
- Verification: review
- Kind: technical

`toml` with `serde` is the TOML implementation Cargo uses and actively maintained; its `Spanned` values give line numbers for errors in `specs/config.toml`.

## BUILD-009 The `spec` command MUST parse its command-line arguments with `clap`.
- Status: implemented
- Verification: review
- Kind: technical

`clap` is the most widely used argument parser for Rust and actively maintained; its derive macros keep subcommands short and generate the help texts.
