//! `specs/config.toml`: the domains with their prefixes, and the code roots.

use serde::Deserialize;
use toml::Spanned;

use crate::lines::LineIndex;
use crate::{Diagnostic, Language, SourceFile, rules};

const SPECS_PREFIX: &str = "specs/";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub domains: Vec<Domain>,
    pub code_roots: Vec<CodeRoot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Domain {
    pub prefix: String,
    /// The path of the domain's folder below `specs/`, such as `shop/auth`.
    pub folder: String,
    /// Line of the domain's entry in the config file.
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodeRoot {
    pub path: String,
    pub language: Language,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    domains: Vec<Spanned<RawDomain>>,
    #[serde(default)]
    code_roots: Vec<CodeRoot>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDomain {
    prefix: String,
    folder: String,
}

impl Domain {
    /// Whether the folder, given by its path below `specs/`, is the domain's folder or
    /// one below it.
    fn contains(&self, folder: &str) -> bool {
        folder
            .strip_prefix(self.folder.as_str())
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }
}

impl Config {
    /// The domain whose folder is at the path, such as `specs/shop/auth`.
    pub fn domain_at(&self, folder_path: &str) -> Option<&Domain> {
        let folder = folder_path.strip_prefix(SPECS_PREFIX)?;
        self.domains.iter().find(|domain| domain.folder == folder)
    }

    /// The domain a spec file belongs to: the one whose folder is the nearest above the
    /// file (FORMAT-034); `None` for a file outside every domain folder.
    pub fn domain_of_file(&self, path: &str) -> Option<&Domain> {
        let (folder, _name) = path.strip_prefix(SPECS_PREFIX)?.rsplit_once('/')?;
        self.domains
            .iter()
            .filter(|domain| domain.contains(folder))
            .max_by_key(|domain| domain.folder.len())
    }

    pub fn prefixes(&self) -> Vec<&str> {
        self.domains
            .iter()
            .map(|domain| domain.prefix.as_str())
            .collect()
    }
}

/// Parses the config file. Errors are reported against FORMAT-005, with the line of the
/// faulty value.
pub fn parse_config(file: &SourceFile) -> Result<Config, Diagnostic> {
    let lines = LineIndex::new(&file.content);
    let raw: RawConfig = toml::from_str(&file.content).map_err(|error| {
        let line = error.span().map(|span| lines.line(span.start));
        let message = error.message().to_string();
        Diagnostic::error(rules::DOMAINS_IN_CONFIG, &file.path, line, message)
    })?;
    let domains = raw
        .domains
        .into_iter()
        .map(|entry| {
            let line = lines.line(entry.span().start);
            let RawDomain { prefix, folder } = entry.into_inner();
            Domain {
                prefix,
                folder,
                line,
            }
        })
        .collect();
    Ok(Config {
        domains,
        code_roots: raw.code_roots,
    })
}
