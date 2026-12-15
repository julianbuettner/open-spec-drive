//! A repository given as a list of files, as read from an archive or a git commit.

use std::collections::BTreeSet;

use crate::{Entry, Language, SourceFile, SpecSources};

pub const SPECS_FOLDER: &str = "specs";
pub const CONFIG_FILE: &str = "specs/config.toml";
/// The file that describes its folder (FORMAT-027).
pub const INDEX_FILE: &str = "index.md";

/// Whether the path names a folder's index file, at any depth.
pub fn is_index_file(path: &str) -> bool {
    path.rsplit('/').next() == Some(INDEX_FILE)
}

/// Whether validation or the coverage check reads the file: everything below `specs/`,
/// source files and lint configs.
pub fn is_relevant_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    path.starts_with("specs/")
        || Language::ALL.iter().any(|language| {
            language.is_source_file(path) || Some(name) == language.lint_config_file()
        })
}

/// Whether a path has a hidden file or folder in it, such as `.git`; those are skipped.
pub fn is_hidden(path: &str) -> bool {
    path.split('/').any(|part| part.starts_with('.'))
}

/// The spec tree among the files; `None` if there is no `specs/config.toml`.
pub fn spec_sources(files: &[SourceFile]) -> Option<SpecSources> {
    let below_specs: Vec<&SourceFile> = files
        .iter()
        .filter(|file| file.path.starts_with("specs/") && !is_hidden(&file.path))
        .collect();
    let config = below_specs
        .iter()
        .find(|file| file.path == CONFIG_FILE)
        .map(|file| (*file).clone())?;
    let mut markdown: Vec<SourceFile> = below_specs
        .iter()
        .filter(|file| file.path.ends_with(".md"))
        .map(|file| (*file).clone())
        .collect();
    markdown.sort_by(|a, b| a.path.cmp(&b.path));
    let paths = below_specs.iter().map(|file| file.path.as_str());
    Some(SpecSources {
        config,
        entries: entries(paths),
        markdown,
    })
}

/// Files and the folders they are in, below `specs/`, sorted by path.
fn entries<'a>(paths: impl Iterator<Item = &'a str>) -> Vec<Entry> {
    let mut folders = BTreeSet::new();
    let mut files = BTreeSet::new();
    for path in paths {
        let parts: Vec<&str> = path.split('/').collect();
        for depth in 2..parts.len() {
            folders.insert(parts[..depth].join("/"));
        }
        files.insert(path.to_string());
    }
    let folders = folders.into_iter().map(|path| Entry { path, is_dir: true });
    let files = files.into_iter().map(|path| Entry {
        path,
        is_dir: false,
    });
    let mut entries: Vec<Entry> = folders.chain(files).collect();
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    entries
}

/// The title a Markdown file starts with and the Markdown after it, which in an index
/// file is the description of its folder; no title if the file starts otherwise.
pub fn title_and_body(content: &str) -> (Option<&str>, &str) {
    let content = content.trim_start();
    let (first, rest) = content.split_once('\n').unwrap_or((content, ""));
    match first.strip_prefix("# ") {
        Some(title) => (Some(title.trim()), rest.trim()),
        None => (None, content.trim_end()),
    }
}
