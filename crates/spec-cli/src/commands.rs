//! The subcommands: read the repository, run the pure core, print the result.

use std::path::Path;

use anyhow::{Context, Result, bail};
use spec_core::files::is_index_file;
use spec_core::{Diagnostic, ItemKind, Mapping, Placeholders, Validation, map_to_specs};

use crate::repository;

pub enum Outcome {
    Passed,
    Failed,
}

/// `spec validate`: the format rules (FORMAT-023).
pub fn validate(root: &Path, allow_placeholders: bool) -> Result<Outcome> {
    let sources = repository::read_spec_sources(root)?;
    let placeholders = match allow_placeholders {
        true => Placeholders::Allowed,
        false => Placeholders::Rejected,
    };
    let validation = spec_core::validate(&sources, placeholders);
    print_diagnostics(&validation.diagnostics);
    let files = sources
        .markdown
        .iter()
        .filter(|file| !is_index_file(&file.path))
        .count();
    eprintln!(
        "{} specs in {files} files: {}",
        validation.specs.len(),
        counts(&validation.diagnostics)
    );
    Ok(outcome(&validation.diagnostics))
}

/// `spec check`: unknown IDs, lint rules and coverage.
pub fn check(root: &Path) -> Result<Outcome> {
    let (validation, mapping) = map(root)?;
    let diagnostics = spec_core::check(&validation.specs, &mapping);
    print_diagnostics(&diagnostics);
    let mapped: usize = mapping.by_spec.values().map(Vec::len).sum();
    let specs = mapping.by_spec.len();
    eprintln!(
        "{mapped} tests and lint rules mapped to {specs} specs: {}",
        counts(&diagnostics)
    );
    Ok(outcome(&diagnostics))
}

/// `spec tests <ID>`: the tests and lint rules of one spec (COVER-013).
pub fn tests(root: &Path, id: &str) -> Result<Outcome> {
    let id = id.to_ascii_uppercase();
    let (validation, mapping) = map(root)?;
    let Some(spec) = validation.specs.iter().find(|spec| spec.id == id) else {
        bail!("there is no spec with the ID `{id}`");
    };
    println!("{} {}", spec.id, spec.statement);
    let items = mapping.items_of(&id);
    for item in items {
        let kind = match item.kind {
            ItemKind::Test => "test",
            ItemKind::Lint => "lint",
        };
        println!("{}:{}: {kind} {}", item.file, item.line, item.name);
    }
    if items.is_empty() {
        eprintln!("no tests or lint rules are named after {}", spec.id);
    }
    Ok(Outcome::Passed)
}

fn map(root: &Path) -> Result<(Validation, Mapping)> {
    let sources = repository::read_spec_sources(root)?;
    let validation = spec_core::validate(&sources, Placeholders::Allowed);
    let config = validation
        .config
        .as_ref()
        .context("specs/config.toml is invalid; `spec validate` shows why")?;
    let detected = repository::detect_code(root, config)?;
    let mapping = map_to_specs(&validation.specs, &config.prefixes(), &detected);
    Ok((validation, mapping))
}

/// FORMAT-037.
fn print_diagnostics(diagnostics: &[Diagnostic]) {
    for line in spec_core::report_lines(diagnostics) {
        println!("{line}");
    }
}

fn counts(diagnostics: &[Diagnostic]) -> String {
    let errors = diagnostics.iter().filter(|d| d.is_error()).count();
    let warnings = diagnostics.len() - errors;
    format!("{errors} errors, {warnings} warnings")
}

fn outcome(diagnostics: &[Diagnostic]) -> Outcome {
    match diagnostics.iter().any(Diagnostic::is_error) {
        true => Outcome::Failed,
        false => Outcome::Passed,
    }
}
