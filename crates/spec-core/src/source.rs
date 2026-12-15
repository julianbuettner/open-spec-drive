/// A file with its path relative to the repository root, `/`-separated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    pub path: String,
    pub content: String,
}

/// A file or folder below `specs/`, relative to the repository root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: String,
    pub is_dir: bool,
}

/// Everything the validator needs from a repository.
#[derive(Debug, Clone)]
pub struct SpecSources {
    /// `specs/config.toml`.
    pub config: SourceFile,
    /// Every file and folder below `specs/`.
    pub entries: Vec<Entry>,
    /// Every Markdown file below `specs/`.
    pub markdown: Vec<SourceFile>,
}
