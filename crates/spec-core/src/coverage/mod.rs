//! Maps tests and lint rules to specs by name, and checks coverage.
//!
//! The crate `test-detection` finds the tests and lint rules, each language
//! behind its [`Language`] (COVER-004); this module picks the files of the code roots,
//! reports what could not be read and maps the rest to specs.

mod check;
mod detect;
mod mapping;

pub use check::{Coverage, check, coverage_of};
pub use detect::{code_root_base, detect_code};
pub use mapping::{ItemKind, MappedItem, Mapping, map_to_specs};
pub use test_detection::{Language, LintRule, Test};

use crate::Diagnostic;

/// Everything found in the code roots.
#[derive(Debug, Clone, Default)]
pub struct Detected {
    pub tests: Vec<Test>,
    pub lint_rules: Vec<LintRule>,
    /// Files that could not be read as source code or lint config.
    pub diagnostics: Vec<Diagnostic>,
}
