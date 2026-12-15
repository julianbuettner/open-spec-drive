//! Coverage of specs by tests and lint rules (COVER-009, COVER-010, COVER-011). An open
//! spec is not warned about either way: with tests, it is between the failing test and the
//! code that makes it pass.

use super::Mapping;
use crate::{Diagnostic, Spec, Status, Verification, rules};

/// Computed coverage of a spec; never stored in spec files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coverage {
    /// At least one test or lint rule is mapped to the spec.
    Covered,
    Uncovered,
    /// Only humans verify the spec, whatever tests are named after it.
    Review,
}

pub fn coverage_of(spec: &Spec, mapping: &Mapping) -> Coverage {
    if spec.verification == Some(Verification::Review) {
        Coverage::Review
    } else if mapping.items_of(&spec.id).is_empty() {
        Coverage::Uncovered
    } else {
        Coverage::Covered
    }
}

/// Mapping errors plus coverage warnings, sorted by file and line.
pub fn check(specs: &[Spec], mapping: &Mapping) -> Vec<Diagnostic> {
    let mut diagnostics = mapping.diagnostics.clone();
    diagnostics.extend(specs.iter().filter_map(|spec| check_spec(spec, mapping)));
    diagnostics.sort();
    diagnostics
}

fn check_spec(spec: &Spec, mapping: &Mapping) -> Option<Diagnostic> {
    let mapped = mapping.items_of(&spec.id).len();
    let automated = matches!(
        spec.verification,
        Some(Verification::Test | Verification::Lint)
    );
    let name = &spec.id;
    let line = Some(spec.line);
    match spec.status {
        Some(Status::Implemented) if automated && mapped == 0 => {
            let message =
                format!("implemented spec `{name}` has no test or lint rule named after it");
            Some(Diagnostic::warning(
                rules::COVERAGE_GAPS,
                &spec.file,
                line,
                message,
            ))
        }
        Some(Status::Planned) if mapped > 0 => {
            let message = format!(
                "planned spec `{name}` already has {mapped} test(s) or lint rule(s); should it be `open` or `implemented`?"
            );
            Some(Diagnostic::warning(
                rules::PLANNED_SPECS_WITH_TESTS,
                &spec.file,
                line,
                message,
            ))
        }
        _ => None,
    }
}
