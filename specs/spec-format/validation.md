# Validation

## FORMAT-022 The spec chat, the server and CI MUST use the same validator code.
- Status: removed
- Verification: review

Removed because it is about the platform that uses the validator and is specified there; the validator stays usable by every program, as it does no I/O (BUILD-004).

## FORMAT-023 The validator MUST report every format deviation with file, line and violated rule, and exit with an error.
- Status: implemented
- Verification: test

### Scenario: Two errors in one file
- WHEN a file has an unknown status in line 4 and an unknown reference in line 12
- THEN both errors are reported with their line numbers

## FORMAT-036 The validator MUST name the ID of the spec for every deviation inside a spec block.
- Status: implemented
- Verification: test

With a line number alone, an agent corrected the neighbouring spec; the ID says which spec is meant.

## FORMAT-037 The `spec` command MUST print a deviation that occurs more than 3 times with the same rule and message once, followed by its files, each with all its lines.
- Status: implemented
- Verification: test
- Depends on: FORMAT-023

A repository from before a format change has the same deviation in hundreds of specs; a line for each hides the other errors and fills the context of the agent that reads them.

### Scenario: An outdated status in 276 specs
- WHEN 276 specs in 42 files have the unknown status `active`
- THEN the message is printed once with the number 276, followed by 42 lines, each a file with its line numbers

## FORMAT-024 Without `--allow-placeholders`, `spec validate` MUST reject the placeholders `NEW-<n>` and `[OPEN: …]`.
- Status: implemented
- Verification: test

### Scenario: Placeholder while a spec is written
- WHEN a spec has the ID `NEW-1` and `spec validate --allow-placeholders` runs
- THEN validation passes
