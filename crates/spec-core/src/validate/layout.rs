//! Rules for paths below `specs/` and for the config file (FORMAT-003, FORMAT-004,
//! FORMAT-005, FORMAT-006).

use std::collections::HashMap;

use crate::files::is_index_file;
use crate::{Config, Diagnostic, Entry, rules};

const SPECS_FOLDER: &str = "specs/";

pub(super) fn check_prefixes(config: &Config, config_path: &str) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut first_line: HashMap<&str, usize> = HashMap::new();
    for domain in &config.domains {
        let prefix = domain.prefix.as_str();
        let line = Some(domain.line);
        if !is_valid_prefix(prefix) {
            let message =
                format!("prefix `{prefix}` must consist of 2 to 8 uppercase ASCII letters");
            diagnostics.push(Diagnostic::error(
                rules::PREFIXES,
                config_path,
                line,
                message,
            ));
        }
        if let Some(first) = first_line.insert(prefix, domain.line) {
            let message = format!("prefix `{prefix}` is already used in line {first}");
            diagnostics.push(Diagnostic::error(
                rules::PREFIXES,
                config_path,
                line,
                message,
            ));
        }
    }
    diagnostics
}

fn is_valid_prefix(prefix: &str) -> bool {
    (2..=8).contains(&prefix.len()) && prefix.chars().all(|ch| ch.is_ascii_uppercase())
}

/// A folder listed twice would give its specs two prefixes.
pub(super) fn check_folders(config: &Config, config_path: &str) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut first_line: HashMap<&str, usize> = HashMap::new();
    for domain in &config.domains {
        let folder = domain.folder.as_str();
        if let Some(first) = first_line.insert(folder, domain.line) {
            let message = format!("folder `{folder}` is already listed in line {first}");
            diagnostics.push(Diagnostic::error(
                rules::DOMAINS_IN_CONFIG,
                config_path,
                Some(domain.line),
                message,
            ));
        }
    }
    diagnostics
}

pub(super) fn check_paths(entries: &[Entry], config: Option<&Config>) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for entry in entries {
        let Some(relative) = entry.path.strip_prefix(SPECS_FOLDER) else {
            continue;
        };
        let parts: Vec<&str> = relative.split('/').collect();
        diagnostics.extend(check_name(entry, &parts));
        let is_spec_file =
            !entry.is_dir && entry.path.ends_with(".md") && !is_index_file(&entry.path);
        if let (true, Some(config)) = (is_spec_file, config) {
            diagnostics.extend(check_spec_file_location(entry, config));
        }
    }
    diagnostics
}

fn check_name(entry: &Entry, parts: &[&str]) -> Option<Diagnostic> {
    let name = parts.last()?;
    let stem = match (entry.is_dir, name.rsplit_once('.')) {
        (false, Some((stem, _extension))) => stem,
        _ => name,
    };
    let valid = !stem.is_empty()
        && stem
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-');
    let message = format!("`{name}` may only use lowercase ASCII letters, digits and hyphens");
    (!valid).then(|| Diagnostic::error(rules::FILE_AND_FOLDER_NAMES, &entry.path, None, message))
}

fn check_spec_file_location(entry: &Entry, config: &Config) -> Option<Diagnostic> {
    if config.domain_of_file(&entry.path).is_some() {
        return None;
    }
    let message = "files with specs must be located in a domain folder or below one; \
                   `specs/config.toml` lists no domain for a folder of this file";
    Some(Diagnostic::error(
        rules::FOLDER_LAYOUT,
        &entry.path,
        None,
        message,
    ))
}
