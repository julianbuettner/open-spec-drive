//! Lint rules in `clippy.toml`: entries of `disallowed-methods`, `disallowed-types` and
//! `disallowed-macros` (DETECT-017, DETECT-018, DETECT-019).

use serde::Deserialize;
use toml::Spanned;

use crate::lines::LineIndex;
use crate::{Error, ErrorKind, Language, LintRule};

pub(crate) const CONFIG_FILE: &str = "clippy.toml";

/// Only the lists of forbidden items; serde ignores every other key.
#[derive(Deserialize)]
struct ClippyConfig {
    #[serde(default, rename = "disallowed-methods")]
    methods: Vec<Spanned<Disallowed>>,
    #[serde(default, rename = "disallowed-types")]
    types: Vec<Spanned<Disallowed>>,
    #[serde(default, rename = "disallowed-macros")]
    macros: Vec<Spanned<Disallowed>>,
}

/// Clippy accepts a bare path or a table with a path, an optional reason and further
/// keys such as `replacement`, which are ignored.
#[derive(Deserialize)]
#[serde(untagged)]
enum Disallowed {
    Path(String),
    Detailed {
        path: String,
        reason: Option<String>,
    },
}

pub(crate) fn detect_lint_rules(path: &str, content: &str) -> Result<Vec<LintRule>, Error> {
    let lines = LineIndex::new(content);
    let config: ClippyConfig = toml::from_str(content).map_err(|error| Error {
        kind: ErrorKind::UnreadableLintConfig,
        language: Language::Rust,
        file: path.to_string(),
        line: error.span().map(|span| lines.line(span.start)),
        message: format!("cannot read the lint rules: {}", error.message()),
    })?;
    let groups = [
        ("disallowed-methods", config.methods),
        ("disallowed-types", config.types),
        ("disallowed-macros", config.macros),
    ];
    let rules = groups
        .into_iter()
        .flat_map(|(key, entries)| entries.into_iter().map(move |entry| (key, entry)));
    Ok(rules
        .map(|(key, entry)| lint_rule(path, &lines, key, entry))
        .collect())
}

fn lint_rule(path: &str, lines: &LineIndex, key: &str, entry: Spanned<Disallowed>) -> LintRule {
    let line = lines.line(entry.span().start);
    let (forbidden, reason) = match entry.into_inner() {
        Disallowed::Path(forbidden) => (forbidden, None),
        Disallowed::Detailed { path, reason } => (path, reason),
    };
    LintRule {
        name: format!("{key} `{forbidden}`"),
        reason: reason.unwrap_or_default(),
        file: path.to_string(),
        line,
    }
}
