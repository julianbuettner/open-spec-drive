# open-spec-drive

The open part of SpecDrive: the format of specifications ("specs") that live as Markdown files next to the code, and the `spec` command that validates them and maps tests and lint rules to them.
This repository is public: it names no closed repository, its specs or its internals.

- `crates/test-detection`: finds tests and lint rules in Rust, TypeScript and C# without compiling; no I/O. Its README describes the API, the example projects and how to add a language.
- `crates/spec-core`: parses and validates specs, maps tests and lint rules to them; no I/O. Other programs depend on it at a tag of this repository, so its public functions are an API.
- `crates/spec-cli`: the `spec` command; reads the repository from disk and prints the result.

## This repository is spec-driven

- The requirements are the specs under `specs/`. Their format is specified in `specs/spec-format/`; the domains are listed in `specs/config.toml`.
- The heading of a spec is its ID and its statement; the rationale is the paragraphs below the fields. A spec with `Kind: technical` needs a rationale.
- Every folder under `specs/` has an `index.md` with a title and a description and no specs; every other file has a title and specs and no other text.
- Every production behavior has a spec. Read the relevant specs before changing code.
- Order per feature: spec with status `open` → test named after the spec ID (red) → code (green) → spec status `implemented`.
- Test names start with the spec ID: `fn format_008_rejects_duplicate_id()`.
- Never change the meaning of a spec without asking. New specs get the next free ID of their domain; IDs are never reused.
- Refer to a spec by its ID alone, in specs, code and commit messages (FORMAT-038).

## Code principles

- Simple over general: solve today's problem directly; no speculative abstractions or clever macros.
- One level of abstraction per function: it either coordinates named steps or does one concrete step.
- Files below ~300 lines, never above 500 (BUILD-001). Functions up to ~40 lines (BUILD-002).
- Pure core, I/O at the edge: only `spec-cli` reads files (BUILD-004, DETECT-006).
- No `unwrap()` or `expect()` outside tests (BUILD-003); `thiserror` in libraries, `anyhow` only in the binary (BUILD-005).
- Few, widely used dependencies; each non-trivial one gets a spec (BUILD-006).
- Names explain what; comments explain why. Everything committed is in English.

## Commands

- Build: `cargo build`; test: `cargo test`; format: `cargo fmt`; lint: `cargo clippy --all-targets -- -D warnings`
- Specs: `cargo spec validate`, `cargo spec check`, `cargo spec tests FORMAT-012`
- Detection against the real test runners of the examples, with Node.js, aube and the .NET SDK from `mise.toml`: `mise run ci:runners`
- All checks of CI (`.github/workflows/ci.yml`): `mise run ci`

A release is a tag `vX.Y.Z` on `main` with the same version in `Cargo.toml`.
