//! Maps names to specs: a test or lint rule belongs to the spec with the longest ID
//! that starts its name, ignoring case, with `-` or `_` as separators (COVER-001).

use std::collections::{BTreeMap, HashSet};

use super::Detected;
use crate::{Diagnostic, Spec, rules};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Test,
    Lint,
}

/// A test or lint rule mapped to a spec.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MappedItem {
    pub kind: ItemKind,
    pub name: String,
    pub file: String,
    pub line: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Mapping {
    pub by_spec: BTreeMap<String, Vec<MappedItem>>,
    /// Names that look like spec IDs but are none, and unreadable files.
    pub diagnostics: Vec<Diagnostic>,
}

/// How the start of a name relates to the spec IDs.
#[derive(Debug, PartialEq, Eq)]
enum NameMatch {
    Spec(String),
    UnknownId(String),
    Unrelated,
}

impl Mapping {
    pub fn items_of(&self, id: &str) -> &[MappedItem] {
        self.by_spec.get(id).map_or(&[], Vec::as_slice)
    }

    fn add(&mut self, id: String, item: MappedItem) {
        self.by_spec.entry(id).or_default().push(item);
    }
}

pub fn map_to_specs(specs: &[Spec], prefixes: &[&str], detected: &Detected) -> Mapping {
    let ids: HashSet<&str> = specs.iter().map(|spec| spec.id.as_str()).collect();
    let mut mapping = Mapping {
        diagnostics: detected.diagnostics.clone(),
        ..Mapping::default()
    };
    for test in &detected.tests {
        let item = MappedItem {
            kind: ItemKind::Test,
            name: test.name.clone(),
            file: test.file.clone(),
            line: test.line,
        };
        match match_name(&test.name, prefixes, &ids) {
            NameMatch::Spec(id) => mapping.add(id, item),
            NameMatch::UnknownId(id) => mapping.diagnostics.push(unknown_test_id(&item, &id)),
            NameMatch::Unrelated => {}
        }
    }
    for rule in &detected.lint_rules {
        let item = MappedItem {
            kind: ItemKind::Lint,
            name: rule.name.clone(),
            file: rule.file.clone(),
            line: rule.line,
        };
        match match_name(&rule.reason, prefixes, &ids) {
            NameMatch::Spec(id) => mapping.add(id, item),
            NameMatch::UnknownId(start) => {
                mapping.diagnostics.push(unknown_lint_id(&item, &start));
            }
            NameMatch::Unrelated => {}
        }
    }
    mapping
}

fn match_name(name: &str, prefixes: &[&str], ids: &HashSet<&str>) -> NameMatch {
    let name = name.to_ascii_uppercase().replace('_', "-");
    let longest = ids
        .iter()
        .filter(|id| starts_with_id(&name, id))
        .max_by_key(|id| id.len());
    if let Some(id) = longest {
        return NameMatch::Spec((*id).to_string());
    }
    let Some((prefix, rest)) = name.split_once('-') else {
        return NameMatch::Unrelated;
    };
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    if !prefixes.contains(&prefix) || digits.is_empty() {
        return NameMatch::Unrelated;
    }
    NameMatch::UnknownId(format!("{prefix}-{digits}"))
}

/// Whether the name is the ID or continues after it with something that is no part
/// of an ID, so that `AUTH-0031` does not start with `AUTH-003`.
fn starts_with_id(name: &str, id: &str) -> bool {
    let after = name.strip_prefix(id).map(|rest| rest.chars().next());
    matches!(after, Some(None)) || matches!(after, Some(Some(ch)) if !ch.is_ascii_alphanumeric())
}

fn unknown_test_id(item: &MappedItem, id: &str) -> Diagnostic {
    let message = format!(
        "test `{}` is named after `{id}`, which does not exist",
        item.name
    );
    Diagnostic::error(rules::UNKNOWN_IDS, &item.file, Some(item.line), message)
}

fn unknown_lint_id(item: &MappedItem, start: &str) -> Diagnostic {
    let message = format!(
        "the reason of {} starts with `{start}`, which is no existing spec ID",
        item.name
    );
    Diagnostic::error(
        rules::UNKNOWN_IDS_IN_LINT_RULES,
        &item.file,
        Some(item.line),
        message,
    )
}
