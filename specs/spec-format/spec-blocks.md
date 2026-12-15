# Spec blocks

## FORMAT-010 Every Markdown file under `specs/` MUST start with a level-1 heading.
- Status: implemented
- Verification: test

## FORMAT-011 Each spec MUST be a level-2 heading `## <ID> <statement>`, followed by its fields as a list, then its rationale as one or more paragraphs, if it has one, and then its scenarios, if it has any.
- Status: implemented
- Verification: test

A title next to the statement said the same in fewer words and had to be kept in step with it; the statement alone says what the spec demands.
The rationale says why the spec exists or gives the context it needs.

## FORMAT-012 Every spec MUST have the fields `Status` with `planned`, `open`, `implemented` or `removed` and `Verification` with `test`, `lint` or `review`.
- Status: implemented
- Verification: test

## FORMAT-032 A spec MAY have the field `Scan`, whose only value is `excluded`.
- Status: implemented
- Verification: test

In a spec scan, an agent checks the implemented specs against tests and code; the field takes a spec out of it, such as a principle that reading tests and code cannot settle.

## FORMAT-035 A spec MAY have the field `Kind` with `business` or `technical`; a spec without it is a business spec.
- Status: implemented
- Verification: test

## FORMAT-013 Every spec with `Kind: technical` MUST have a rationale.
- Status: implemented
- Verification: test

## FORMAT-014 The fields `Depends on` and `Replaces` MUST contain only existing spec IDs, separated by commas.
- Status: implemented
- Verification: test

## FORMAT-015 A statement has exactly one requirement keyword
- Status: removed
- Verification: test

Removed because a statement is no longer limited in the number of requirement keywords it contains.

## FORMAT-016 Requirement keywords MUST NOT appear outside the statements in the headings of specs, except in code spans and code blocks.
- Status: implemented
- Verification: test

## FORMAT-017 Spec files MUST NOT contain the words `SHALL`, `REQUIRED`, `RECOMMENDED` or `OPTIONAL` in uppercase outside code spans and code blocks.
- Status: implemented
- Verification: test

## FORMAT-018 The validator MUST ignore the content of code spans and fenced code blocks when it looks for spec blocks and requirement keywords.
- Status: implemented
- Verification: test

### Scenario: Example in a code block
- WHEN the explanatory text contains a fenced code block with an example spec block
- THEN the example is neither parsed as a spec
  nor counted for keywords

## FORMAT-019 A scenario MUST be a level-3 heading `### Scenario: <title>` followed by one or more `WHEN` lines and then one or more `THEN` lines.
- Status: implemented
- Verification: test

### Scenario: Spec without scenario
- WHEN a spec with `Verification: test` has no scenario
- THEN validation passes

### Scenario: Wrong order
- WHEN a scenario has a `THEN` line before its first `WHEN` line
- THEN validation fails

## FORMAT-020 A removed spec MUST keep its block with its statement, and its rationale MUST say why it was removed.
- Status: implemented
- Verification: test

The rationale can also keep why the spec was there before.

## FORMAT-021 Rationales and scenarios SHOULD have one sentence per line, so that diffs in merge requests stay readable.
- Status: implemented
- Verification: review

## FORMAT-025 A spec SHOULD have a scenario only where a concrete example shows something its statement leaves open, such as an edge case or a sample value.
- Status: implemented
- Verification: review
- Scan: excluded

## FORMAT-026 Titles are understandable on their own
- Status: removed
- Verification: review
- Scan: excluded

Removed because a spec has no title any more; its heading is its statement (FORMAT-011).

## FORMAT-038 A reference to another spec SHOULD name only its ID, not its statement.
- Status: implemented
- Verification: review

Statements are long, and a copy of one in another text goes stale when the spec changes; the ID stays.
