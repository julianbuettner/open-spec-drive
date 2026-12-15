# Lint rules

## DETECT-016 The lint config file of Rust MUST be `clippy.toml` at the top of a code root; TypeScript and C# MUST have no lint config file and no lint rules.
- Status: implemented
- Verification: test

The crate `spec-core` maps a lint rule to the spec whose ID starts its reason; ESLint configs are code, whose rules cannot be read without running it.
C# has a counterpart of `disallowed-methods` in the `BannedSymbols.txt` of the BannedApiAnalyzers, whose entries can carry a reason; it may be detected later.

## DETECT-017 Every entry of `disallowed-methods`, `disallowed-types` and `disallowed-macros` in `clippy.toml` MUST be detected as a lint rule with its name, its reason, its file and the line where it starts.
- Status: implemented
- Verification: test

The name says what the rule forbids, with its key and its path.
The rules of `disallowed-methods` come first, then those of `disallowed-types` and `disallowed-macros`, each in the order of the file.

### Scenario: Forbidden method
- WHEN line 4 of `clippy.toml` is the entry `{ path = "std::process::exit", reason = "RT-001: exit only from main" }` of `disallowed-methods`
- THEN the lint rule ``disallowed-methods `std::process::exit` `` with the reason `RT-001: exit only from main` is detected in line 4

## DETECT-018 An entry that is a bare path or a table without `reason` MUST be detected with an empty reason.
- Status: implemented
- Verification: test

## DETECT-019 Other keys of `clippy.toml`, and further keys of an entry such as `replacement`, MUST be ignored.
- Status: implemented
- Verification: test

`clippy.toml` holds many settings that forbid nothing, such as `too-many-lines-threshold`.
