//! Rules for requirement keywords, synonyms and placeholders in prose (FORMAT-016,
//! FORMAT-017, FORMAT-024).

use crate::markdown::Prose;
use crate::spec_file::SpecFile;
use crate::validate::Placeholders;
use crate::words::{self, Found};
use crate::{Diagnostic, Rule, rules};

pub(super) fn check(file: &SpecFile, placeholders: Placeholders) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for prose in &file.other_prose {
        diagnostics.extend(check_outside_statements(file, prose));
    }
    for prose in all_prose(file) {
        diagnostics.extend(check_synonyms(file, prose));
        if placeholders == Placeholders::Rejected {
            diagnostics.extend(check_placeholders(file, prose));
        }
    }
    diagnostics
}

/// The number of `[OPEN: …]` markers in the file's prose.
pub(super) fn open_markers(file: &SpecFile) -> usize {
    all_prose(file)
        .map(|prose| words::open_markers(prose).len())
        .sum()
}

/// The prose outside the spec headings and that of the headings, which hold the
/// statements.
fn all_prose(file: &SpecFile) -> impl Iterator<Item = &Prose> {
    let headings = file.specs.iter().map(|spec| &spec.heading.prose);
    file.other_prose.iter().chain(headings)
}

fn check_outside_statements(file: &SpecFile, prose: &Prose) -> Vec<Diagnostic> {
    let message = |found: &Found| {
        format!(
            "`{}` outside a statement; write it in backticks",
            found.text
        )
    };
    report(
        file,
        rules::KEYWORDS_ONLY_IN_STATEMENTS,
        &words::keywords(prose),
        message,
    )
}

fn check_synonyms(file: &SpecFile, prose: &Prose) -> Vec<Diagnostic> {
    let message =
        |found: &Found| format!("`{}` is not allowed; use MUST, SHOULD or MAY", found.text);
    report(file, rules::NO_SYNONYMS, &words::synonyms(prose), message)
}

fn check_placeholders(file: &SpecFile, prose: &Prose) -> Vec<Diagnostic> {
    let message = |found: &Found| {
        format!(
            "placeholder `{}` is only allowed with `--allow-placeholders`",
            found.text
        )
    };
    report(
        file,
        rules::PLACEHOLDERS,
        &words::placeholders(prose),
        message,
    )
}

fn report(
    file: &SpecFile,
    rule: Rule,
    found: &[Found],
    message: impl Fn(&Found) -> String,
) -> Vec<Diagnostic> {
    found
        .iter()
        .map(|found| Diagnostic::error(rule, &file.path, Some(found.line), message(found)))
        .collect()
}
