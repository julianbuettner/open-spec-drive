//! The specs whose rules the validator and the coverage check enforce.
//! Diagnostics name them by ID (FORMAT-038).

use crate::Rule;

const fn rule(id: &'static str) -> Rule {
    Rule { id }
}

pub const FOLDER_LAYOUT: Rule = rule("FORMAT-003");
pub const FILE_AND_FOLDER_NAMES: Rule = rule("FORMAT-004");
pub const DOMAINS_IN_CONFIG: Rule = rule("FORMAT-005");
pub const PREFIXES: Rule = rule("FORMAT-006");
pub const ID_FORMAT: Rule = rule("FORMAT-007");
pub const UNIQUE_IDS: Rule = rule("FORMAT-008");
pub const FILE_START: Rule = rule("FORMAT-010");
pub const BLOCK_STRUCTURE: Rule = rule("FORMAT-011");
pub const REQUIRED_FIELDS: Rule = rule("FORMAT-012");
pub const RATIONALE: Rule = rule("FORMAT-013");
pub const REFERENCES: Rule = rule("FORMAT-014");
pub const KEYWORDS_ONLY_IN_STATEMENTS: Rule = rule("FORMAT-016");
pub const NO_SYNONYMS: Rule = rule("FORMAT-017");
pub const SCENARIOS: Rule = rule("FORMAT-019");
pub const REMOVED_SPECS: Rule = rule("FORMAT-020");
pub const INDEX_FILES: Rule = rule("FORMAT-027");
pub const INDEX_CONTENT: Rule = rule("FORMAT-028");
pub const ONLY_SPECS: Rule = rule("FORMAT-029");
pub const SAME_NAME: Rule = rule("FORMAT-030");
pub const KIND_FIELD: Rule = rule("FORMAT-035");
pub const SCAN_FIELD: Rule = rule("FORMAT-032");
pub const PLACEHOLDERS: Rule = rule("FORMAT-024");
pub const CODE_ROOTS: Rule = rule("COVER-002");
pub const RUST_TEST_DETECTION: Rule = rule("COVER-003");
pub const TYPESCRIPT_TEST_DETECTION: Rule = rule("COVER-014");
pub const CSHARP_TEST_DETECTION: Rule = rule("COVER-016");
pub const UNKNOWN_IDS: Rule = rule("COVER-005");
pub const RUST_LINT_RULES: Rule = rule("COVER-007");
pub const UNKNOWN_IDS_IN_LINT_RULES: Rule = rule("COVER-008");
pub const COVERAGE_GAPS: Rule = rule("COVER-009");
pub const PLANNED_SPECS_WITH_TESTS: Rule = rule("COVER-010");

/// Every rule above, so a test can check that their specs exist.
pub const ALL: &[Rule] = &[
    FOLDER_LAYOUT,
    FILE_AND_FOLDER_NAMES,
    DOMAINS_IN_CONFIG,
    PREFIXES,
    ID_FORMAT,
    UNIQUE_IDS,
    FILE_START,
    BLOCK_STRUCTURE,
    REQUIRED_FIELDS,
    RATIONALE,
    REFERENCES,
    KEYWORDS_ONLY_IN_STATEMENTS,
    NO_SYNONYMS,
    SCENARIOS,
    REMOVED_SPECS,
    PLACEHOLDERS,
    INDEX_FILES,
    INDEX_CONTENT,
    ONLY_SPECS,
    SAME_NAME,
    SCAN_FIELD,
    KIND_FIELD,
    CODE_ROOTS,
    RUST_TEST_DETECTION,
    TYPESCRIPT_TEST_DETECTION,
    CSHARP_TEST_DETECTION,
    UNKNOWN_IDS,
    RUST_LINT_RULES,
    UNKNOWN_IDS_IN_LINT_RULES,
    COVERAGE_GAPS,
    PLANNED_SPECS_WITH_TESTS,
];
