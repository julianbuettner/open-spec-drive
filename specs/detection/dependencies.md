# Dependencies

## DETECT-026 Rust source files MUST be parsed with `syn`.
- Status: implemented
- Verification: review
- Kind: technical

`syn` is the standard parser for Rust source outside the compiler and actively maintained; with the `proc-macro2` feature `span-locations` it reports line numbers, so tests are found without compiling.

## DETECT-027 TypeScript source files MUST be parsed with `oxc_parser`.
- Status: implemented
- Verification: review
- Kind: technical

`oxc_parser` reads TypeScript and TSX in Rust, without a C compiler or Node.js, is used by oxlint and Rolldown and actively maintained; `oxc_ast_visit` walks its syntax tree to every call, also inside `describe` blocks.
It is released often with breaking changes, which only this library has to follow.

## DETECT-028 TOML files MUST be read with `toml`.
- Status: implemented
- Verification: review
- Kind: technical

`toml` is the TOML implementation Cargo uses and actively maintained; its `Spanned` values give the line of every rule in `clippy.toml`, and its errors the line of the problem.

## DETECT-029 Configuration MUST be deserialized with `serde`.
- Status: implemented
- Verification: review
- Kind: technical

`serde` is the standard for serialization in Rust; `toml` reads `clippy.toml` through it, and programs read the language of a code root from their own configuration with it.

## DETECT-030 Errors MUST be defined with `thiserror`.
- Status: implemented
- Verification: review
- Kind: technical

`thiserror` derives `std::error::Error` and `Display` without code of its own in the error type, is widely used and actively maintained; a library has no use for `anyhow`, which hides the kind of an error from its caller.

## DETECT-039 The comparison with the test runners MUST read their JSON output with `serde_json`.
- Status: implemented
- Verification: review
- Kind: technical

`serde_json` is the standard JSON implementation of serde, widely used and actively maintained; only the tests depend on it, not the library.

## DETECT-040 C# source files MUST be parsed with `tree-sitter` and the grammar `tree-sitter-c-sharp`.
- Status: implemented
- Verification: review
- Kind: technical

There is no maintained parser for C# written in Rust; the tree-sitter grammar of C# is maintained by the tree-sitter project and used by editors and GitHub, and its nodes carry line numbers.
The grammar is C code that cargo compiles, so building the library needs a C compiler.
tree-sitter recovers from syntax errors and marks them in the tree with error and missing nodes; detection looks for them to report a file that does not parse (DETECT-022).
tree-sitter parses every branch of an `#if` directive, so code whose parts are split across branches, such as a method head that differs per target framework, does not parse and gives an error.
