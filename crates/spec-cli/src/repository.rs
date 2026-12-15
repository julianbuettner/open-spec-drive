//! Reads the repository from disk: the spec tree and the code roots.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use spec_core::files::{CONFIG_FILE, SPECS_FOLDER};
use spec_core::{Config, Detected, Diagnostic, Entry, SourceFile, SpecSources, rules};

pub fn read_spec_sources(root: &Path) -> Result<SpecSources> {
    let config = read_source(root, CONFIG_FILE)
        .context("run `spec` from the root of a repository with `specs/config.toml`")?;
    let entries = list_entries(root, SPECS_FOLDER, &|_| false)?;
    let markdown = entries
        .iter()
        .filter(|entry| !entry.is_dir && entry.path.ends_with(".md"))
        .map(|entry| read_source(root, &entry.path))
        .collect::<Result<_>>()?;
    Ok(SpecSources {
        config,
        entries,
        markdown,
    })
}

/// Tests and lint rules in all code roots of the config (COVER-002).
pub fn detect_code(root: &Path, config: &Config) -> Result<Detected> {
    let mut files = BTreeMap::new();
    let mut missing = Vec::new();
    for code_root in &config.code_roots {
        let base = spec_core::code_root_base(code_root);
        if !root.join(base).is_dir() {
            let message = format!("code root `{}` does not exist", code_root.path);
            missing.push(Diagnostic::error(
                rules::CODE_ROOTS,
                CONFIG_FILE,
                None,
                message,
            ));
            continue;
        }
        let skip = |name: &str| code_root.language.is_skipped_folder(name);
        let lint_config = code_root.language.lint_config_file();
        let lint_config = lint_config.map(|name| join(base, name));
        for entry in list_entries(root, base, &skip)? {
            let is_code = code_root.language.is_source_file(&entry.path)
                || Some(&entry.path) == lint_config.as_ref();
            if !entry.is_dir && is_code {
                files.insert(entry.path.clone(), read_source(root, &entry.path)?);
            }
        }
    }
    let files: Vec<SourceFile> = files.into_values().collect();
    let mut detected = spec_core::detect_code(&files, config);
    detected.diagnostics.extend(missing);
    Ok(detected)
}

/// All files and folders below `folder`, sorted, without hidden ones such
/// as `.git` and without folders for which `skip` returns true.
fn list_entries(root: &Path, folder: &str, skip: &dyn Fn(&str) -> bool) -> Result<Vec<Entry>> {
    let listing =
        fs::read_dir(root.join(folder)).with_context(|| format!("cannot list `{folder}`"))?;
    let mut children = listing.collect::<Result<Vec<_>, _>>()?;
    children.sort_by_key(fs::DirEntry::file_name);
    let mut entries = Vec::new();
    for child in children {
        let name = child.file_name().to_string_lossy().into_owned();
        let is_dir = child.file_type()?.is_dir();
        if name.starts_with('.') || (is_dir && skip(&name)) {
            continue;
        }
        let path = join(folder, &name);
        entries.push(Entry {
            path: path.clone(),
            is_dir,
        });
        if is_dir {
            entries.extend(list_entries(root, &path, skip)?);
        }
    }
    Ok(entries)
}

fn read_source(root: &Path, path: &str) -> Result<SourceFile> {
    let content =
        fs::read_to_string(root.join(path)).with_context(|| format!("cannot read `{path}`"))?;
    Ok(SourceFile {
        path: path.to_string(),
        content,
    })
}

fn join(folder: &str, name: &str) -> String {
    match folder {
        "" => name.to_string(),
        _ => format!("{folder}/{name}"),
    }
}
