//! Rules for spec IDs and references (FORMAT-007, FORMAT-008, FORMAT-014).

use std::collections::HashMap;

use crate::spec_file::{SpecBlock, SpecFile};
use crate::words::is_placeholder_id;
use crate::{Config, Diagnostic, rules};

const REFERENCE_FIELDS: [&str; 2] = ["Depends on", "Replaces"];

pub(super) fn check(files: &[SpecFile], config: Option<&Config>) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for file in files {
        let prefix = config
            .and_then(|config| config.domain_of_file(&file.path))
            .map(|domain| domain.prefix.as_str());
        for spec in &file.specs {
            diagnostics.extend(check_format(file, spec, prefix));
        }
    }
    let defined = defined_ids(files, &mut diagnostics);
    for file in files {
        for spec in &file.specs {
            diagnostics.extend(check_references(file, spec, &defined));
        }
    }
    diagnostics
}

fn check_format(file: &SpecFile, spec: &SpecBlock, prefix: Option<&str>) -> Option<Diagnostic> {
    if is_placeholder_id(&spec.id) {
        return None;
    }
    let (rule, message) = match spec.id.split_once('-') {
        // A heading without a statement was already reported by the parser.
        None if spec.statement.is_empty() => return None,
        None => {
            let message = format!(
                "`{}` is not a spec ID; a spec heading is `## <ID> <statement>`",
                spec.id
            );
            (rules::BLOCK_STRUCTURE, message)
        }
        Some((id_prefix, parts)) => (
            rules::ID_FORMAT,
            id_problem(&spec.id, id_prefix, parts, prefix)?,
        ),
    };
    Some(Diagnostic::error(
        rule,
        &file.path,
        Some(spec.line),
        message,
    ))
}

fn id_problem(
    id: &str,
    id_prefix: &str,
    parts: &str,
    domain_prefix: Option<&str>,
) -> Option<String> {
    let example = domain_prefix.unwrap_or("AUTH");
    if id_prefix.is_empty() || !id_prefix.chars().all(|ch| ch.is_ascii_uppercase()) {
        Some(format!(
            "`{id}` is not a valid spec ID like `{example}-003`"
        ))
    } else if domain_prefix.is_some_and(|prefix| prefix != id_prefix) {
        Some(format!(
            "`{id}` does not use the prefix `{example}` of its domain"
        ))
    } else if !parts.split('-').all(is_id_part) {
        Some(format!(
            "`{id}` must continue with parts of uppercase ASCII letters and digits, each led by \
             a hyphen, like `{id_prefix}-003` or `{id_prefix}-LOGIN-003`"
        ))
    } else {
        None
    }
}

fn is_id_part(part: &str) -> bool {
    let allowed = |ch: char| ch.is_ascii_uppercase() || ch.is_ascii_digit();
    !part.is_empty() && part.chars().all(allowed)
}

/// All IDs with the place of their first definition; reports duplicates.
fn defined_ids<'a>(
    files: &'a [SpecFile],
    diagnostics: &mut Vec<Diagnostic>,
) -> HashMap<&'a str, String> {
    let mut defined: HashMap<&str, String> = HashMap::new();
    for file in files {
        for spec in &file.specs {
            let place = format!("{}:{}", file.path, spec.line);
            if let Some(first) = defined.get(spec.id.as_str()) {
                let message = format!("ID `{}` is already used at {first}", spec.id);
                diagnostics.push(Diagnostic::error(
                    rules::UNIQUE_IDS,
                    &file.path,
                    Some(spec.line),
                    message,
                ));
            } else {
                defined.insert(&spec.id, place);
            }
        }
    }
    defined
}

fn check_references(
    file: &SpecFile,
    spec: &SpecBlock,
    defined: &HashMap<&str, String>,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for name in REFERENCE_FIELDS {
        let Some((line, ids)) = spec.references(name) else {
            continue;
        };
        for id in ids.into_iter().filter(|id| !defined.contains_key(id)) {
            let message = match id.is_empty() {
                true => format!("`{name}` must list spec IDs separated by commas"),
                false => format!("`{name}` refers to `{id}`, which does not exist"),
            };
            diagnostics.push(Diagnostic::error(
                rules::REFERENCES,
                &file.path,
                Some(line),
                message,
            ));
        }
    }
    diagnostics
}
