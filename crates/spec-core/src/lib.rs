//! Parse and validate specs, and map tests and lint rules to spec IDs.
//!
//! Everything here is pure: callers read the files and pass their content in
//! (BUILD-004), so the same code runs in the `spec` command and in any other program.

mod config;
mod coverage;
mod diagnostic;
pub mod files;
mod index_file;
mod lines;
mod markdown;
mod report;
pub mod rules;
mod source;
mod spec;
mod spec_file;
mod validate;
mod words;

pub use config::{CodeRoot, Config, Domain, parse_config};
pub use coverage::{
    Coverage, Detected, ItemKind, Language, LintRule, MappedItem, Mapping, Test, check,
    code_root_base, coverage_of, detect_code, map_to_specs,
};
pub use diagnostic::{Diagnostic, Rule, Severity};
pub use report::report_lines;
pub use source::{Entry, SourceFile, SpecSources};
pub use spec::{Spec, Status, Verification};
pub use validate::{Placeholders, Validation, validate};
pub use words::is_placeholder_id;
