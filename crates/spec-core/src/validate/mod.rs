//! The validator: every FORMAT rule that a program can check.

mod fields;
mod folders;
mod ids;
mod keywords;
mod layout;
mod scenarios;

use crate::files::is_index_file;
use crate::index_file::parse_index_file;
use crate::spec_file::{SpecBlock, SpecFile, parse_spec_file};
use crate::{Config, Diagnostic, SourceFile, Spec, SpecSources, parse_config};

/// Whether `NEW-<n>` and `[OPEN: …]` are allowed (FORMAT-024): while specs
/// are written they are, in CI they are not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placeholders {
    Allowed,
    Rejected,
}

#[derive(Debug, Clone)]
pub struct Validation {
    /// `None` if the config file could not be read.
    pub config: Option<Config>,
    pub specs: Vec<Spec>,
    /// Sorted by file and line.
    pub diagnostics: Vec<Diagnostic>,
    /// `[OPEN: …]` markers in prose: how many questions the specs leave open.
    pub open_markers: usize,
}

impl Validation {
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(Diagnostic::is_error)
    }
}

pub fn validate(sources: &SpecSources, placeholders: Placeholders) -> Validation {
    let mut diagnostics = Vec::new();
    let config = parse_config(&sources.config)
        .map_err(|error| diagnostics.push(error))
        .ok();
    if let Some(config) = &config {
        diagnostics.extend(layout::check_prefixes(config, &sources.config.path));
        diagnostics.extend(layout::check_folders(config, &sources.config.path));
    }
    diagnostics.extend(layout::check_paths(&sources.entries, config.as_ref()));
    diagnostics.extend(folders::check(&sources.entries));
    let files: Vec<SpecFile> = sources.markdown.iter().map(parse_file).collect();
    let mut open_markers = 0;
    for file in &files {
        diagnostics.extend(file.diagnostics.iter().cloned());
        diagnostics.extend(fields::check(file));
        diagnostics.extend(scenarios::check(file));
        diagnostics.extend(keywords::check(file, placeholders));
        open_markers += keywords::open_markers(file);
    }
    diagnostics.extend(ids::check(&files, config.as_ref()));
    diagnostics.sort();
    let specs: Vec<Spec> = files
        .iter()
        .zip(&sources.markdown)
        .flat_map(|(file, source)| specs_of(file, &source.content))
        .collect();
    for diagnostic in &mut diagnostics {
        diagnostic.spec = spec_around(&specs, diagnostic);
    }
    Validation {
        config,
        specs,
        diagnostics,
        open_markers,
    }
}

/// An index file describes its folder; every other file lists specs.
fn parse_file(file: &SourceFile) -> SpecFile {
    if is_index_file(&file.path) {
        parse_index_file(file)
    } else {
        parse_spec_file(file)
    }
}

/// The ID of the spec whose block holds the finding's line (FORMAT-036): the last spec
/// of the file that starts at or before it.
fn spec_around(specs: &[Spec], diagnostic: &Diagnostic) -> Option<Box<str>> {
    let line = diagnostic.line?;
    specs
        .iter()
        .filter(|spec| spec.file == diagnostic.file && spec.line <= line)
        .max_by_key(|spec| spec.line)
        .map(|spec| spec.id.clone().into_boxed_str())
}

fn specs_of(file: &SpecFile, content: &str) -> Vec<Spec> {
    let lines: Vec<&str> = content.lines().collect();
    let ends = file
        .specs
        .iter()
        .skip(1)
        .map(|block| block.line - 1)
        .chain([lines.len()]);
    file.specs
        .iter()
        .zip(ends)
        .map(|(block, end)| Spec {
            id: block.id.clone(),
            statement: heading_statement(&lines, block.line),
            file: file.path.clone(),
            line: block.line,
            status: block.status(),
            verification: block.verification(),
            scan_excluded: block.scan_excluded(),
            technical: block.is_technical(),
            rationale: rationale_text(&lines, block, end),
            text: block_text(&lines, block.line, end),
        })
        .collect()
}

/// The source of the heading in line `line` after `## ` and the ID, so code spans keep
/// their backticks.
fn heading_statement(lines: &[&str], line: usize) -> String {
    let heading = lines
        .get(line.saturating_sub(1))
        .copied()
        .unwrap_or_default();
    let text = heading.trim_start_matches('#').trim_start();
    let statement = text
        .split_once(char::is_whitespace)
        .map_or("", |(_, rest)| rest);
    statement.trim().to_string()
}

/// The source of the rationale, from its first paragraph to the first scenario or the
/// end of the block.
fn rationale_text(lines: &[&str], block: &SpecBlock, end: usize) -> Option<String> {
    let first = block.rationale_line?;
    let last = block
        .scenarios
        .first()
        .map_or(end, |scenario| scenario.line - 1);
    Some(block_text(lines, first, last))
}

/// Lines `first..=last` (1-based), without the blank lines at the end.
fn block_text(lines: &[&str], first: usize, last: usize) -> String {
    let block = lines.get(first.saturating_sub(1)..last).unwrap_or_default();
    block.join("\n").trim_end().to_string()
}
