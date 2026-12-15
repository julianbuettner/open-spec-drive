//! Rules for the fields and the rationale of a spec block (FORMAT-011, FORMAT-012,
//! FORMAT-013, FORMAT-020, FORMAT-032, FORMAT-035).

use std::collections::HashSet;

use crate::spec_file::{KIND_TECHNICAL, SCAN_EXCLUDED, SpecBlock, SpecFile};
use crate::{Diagnostic, Status, Verification, rules};

const KNOWN_FIELDS: [&str; 6] = [
    "Status",
    "Verification",
    "Kind",
    "Depends on",
    "Replaces",
    "Scan",
];
/// The field the rationale was before it became the paragraphs below the fields.
const RATIONALE_FIELD: &str = "Rationale";
const KIND_BUSINESS: &str = "business";

pub(super) fn check(file: &SpecFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for spec in &file.specs {
        diagnostics.extend(check_names(file, spec));
        diagnostics.extend(check_status(file, spec));
        diagnostics.extend(check_verification(file, spec));
        diagnostics.extend(check_scan(file, spec));
        diagnostics.extend(check_kind(file, spec));
        diagnostics.extend(check_rationale(file, spec));
        diagnostics.extend(check_removed(file, spec));
    }
    diagnostics
}

fn check_names(file: &SpecFile, spec: &SpecBlock) -> Vec<Diagnostic> {
    let mut seen = HashSet::new();
    let mut diagnostics = Vec::new();
    for field in &spec.fields {
        let message = if field.name == RATIONALE_FIELD {
            "the rationale is no field; write it as paragraphs below the fields".to_string()
        } else if !KNOWN_FIELDS.contains(&field.name.as_str()) {
            format!(
                "unknown field `{}`; fields are {}",
                field.name,
                KNOWN_FIELDS.join(", ")
            )
        } else if !seen.insert(field.name.as_str()) {
            format!("field `{}` is given twice", field.name)
        } else {
            continue;
        };
        let line = Some(field.line);
        diagnostics.push(Diagnostic::error(
            rules::BLOCK_STRUCTURE,
            &file.path,
            line,
            message,
        ));
    }
    diagnostics
}

fn check_status(file: &SpecFile, spec: &SpecBlock) -> Option<Diagnostic> {
    let allowed = "`planned`, `open`, `implemented` or `removed`";
    check_value(file, spec, "Status", allowed, |value| {
        Status::parse(value).is_some()
    })
}

fn check_verification(file: &SpecFile, spec: &SpecBlock) -> Option<Diagnostic> {
    let allowed = "`test`, `lint` or `review`";
    check_value(file, spec, "Verification", allowed, |value| {
        Verification::parse(value).is_some()
    })
}

/// The field `Scan` is optional and has one value.
fn check_scan(file: &SpecFile, spec: &SpecBlock) -> Option<Diagnostic> {
    let field = spec.field("Scan")?;
    if field.value == SCAN_EXCLUDED {
        return None;
    }
    let message = format!(
        "unknown Scan `{}`; the only value is `{SCAN_EXCLUDED}`",
        field.value
    );
    Some(Diagnostic::error(
        rules::SCAN_FIELD,
        &file.path,
        Some(field.line),
        message,
    ))
}

/// The field `Kind` is optional; a spec without it is a business spec.
fn check_kind(file: &SpecFile, spec: &SpecBlock) -> Option<Diagnostic> {
    let field = spec.field("Kind")?;
    if [KIND_BUSINESS, KIND_TECHNICAL].contains(&field.value.as_str()) {
        return None;
    }
    let message = format!(
        "unknown Kind `{}`; allowed are `{KIND_BUSINESS}` or `{KIND_TECHNICAL}`",
        field.value
    );
    Some(Diagnostic::error(
        rules::KIND_FIELD,
        &file.path,
        Some(field.line),
        message,
    ))
}

fn check_value(
    file: &SpecFile,
    spec: &SpecBlock,
    name: &str,
    allowed: &str,
    is_valid: impl Fn(&str) -> bool,
) -> Option<Diagnostic> {
    let (line, message) = match spec.field(name) {
        None => (spec.line, format!("missing field `{name}` with {allowed}")),
        Some(field) if !is_valid(&field.value) => (
            field.line,
            format!("unknown {name} `{}`; allowed are {allowed}", field.value),
        ),
        Some(_) => return None,
    };
    Some(Diagnostic::error(
        rules::REQUIRED_FIELDS,
        &file.path,
        Some(line),
        message,
    ))
}

fn check_rationale(file: &SpecFile, spec: &SpecBlock) -> Option<Diagnostic> {
    let message = "specs with `Kind: technical` need a rationale below their fields";
    (spec.is_technical() && !spec.has_rationale())
        .then(|| Diagnostic::error(rules::RATIONALE, &file.path, Some(spec.line), message))
}

fn check_removed(file: &SpecFile, spec: &SpecBlock) -> Option<Diagnostic> {
    let message = "a removed spec needs a rationale below its fields that says why it was removed";
    let removed = spec.status() == Some(Status::Removed);
    (removed && !spec.has_rationale())
        .then(|| Diagnostic::error(rules::REMOVED_SPECS, &file.path, Some(spec.line), message))
}
