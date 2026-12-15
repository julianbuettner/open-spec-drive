//! Rules for what a folder below `specs/` contains (FORMAT-027, FORMAT-030).

use std::collections::HashSet;

use crate::files::{INDEX_FILE, SPECS_FOLDER};
use crate::{Diagnostic, Entry, rules};

pub(super) fn check(entries: &[Entry]) -> Vec<Diagnostic> {
    let files: HashSet<&str> = paths(entries, false).collect();
    let folders: Vec<&str> = std::iter::once(SPECS_FOLDER)
        .chain(paths(entries, true))
        .collect();
    let missing_index = folders
        .iter()
        .filter(|folder| !files.contains(format!("{folder}/{INDEX_FILE}").as_str()))
        .map(|folder| missing_index(folder));
    let same_name = folders
        .iter()
        .filter(|folder| files.contains(format!("{folder}.md").as_str()))
        .map(|folder| same_name(folder));
    missing_index.chain(same_name).collect()
}

fn paths(entries: &[Entry], folders: bool) -> impl Iterator<Item = &str> {
    entries
        .iter()
        .filter(move |entry| entry.is_dir == folders)
        .map(|entry| entry.path.as_str())
}

fn missing_index(folder: &str) -> Diagnostic {
    let message = format!("folder has no `{INDEX_FILE}` with its title and description");
    Diagnostic::error(rules::INDEX_FILES, folder, None, message)
}

fn same_name(folder: &str) -> Diagnostic {
    let message = format!("`{folder}.md` and the folder `{folder}/` have the same name");
    Diagnostic::error(rules::SAME_NAME, folder, None, message)
}
