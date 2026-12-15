use spec_core::{Diagnostic, Entry, Placeholders, SourceFile, SpecSources, Validation, validate};

pub const CONFIG: &str = r#"
domains = [
  { prefix = "AUTH", folder = "shop/auth" },
  { prefix = "RT", folder = "shop/runtime" },
]
"#;

pub const LOGIN: &str = "specs/shop/auth/login.md";

/// A valid spec file; tests change single parts of it.
pub const VALID: &str = "\
# Login

## AUTH-001 A user MUST be able to sign in with a password.
- Status: planned
- Verification: test

### Scenario: Correct password
- WHEN a user enters the correct password
- THEN the user is signed in
";

pub const AUTH_INDEX: &str = "specs/shop/auth/index.md";

/// Diagnostics for the valid login file in a folder whose index file has the given
/// description.
pub fn diagnostics_of_description(description: &str) -> Vec<Diagnostic> {
    let index = format!("# Sign-in and sign-out\n\n{description}\n");
    diagnostics_of(&[(LOGIN, VALID), (AUTH_INDEX, &index)])
}

/// A valid index file.
pub const INDEX: &str = "# Folder\n\nWhat the folder is about.\n";

/// The sources of a repository with the given files below `specs/`, and an index file
/// in every folder that has none among them.
pub fn sources(config: &str, files: &[(&str, &str)]) -> SpecSources {
    let mut all: Vec<(String, &str)> = Vec::new();
    for folder in folders_of(files) {
        let index = format!("{folder}/index.md");
        if !files.iter().any(|(path, _)| *path == index) {
            all.push((index, INDEX));
        }
    }
    all.extend(
        files
            .iter()
            .map(|(path, content)| (path.to_string(), *content)),
    );
    let files: Vec<(&str, &str)> = all
        .iter()
        .map(|(path, content)| (path.as_str(), *content))
        .collect();
    sources_without_indexes(config, &files)
}

/// `specs` and every folder below it that the files are in.
fn folders_of(files: &[(&str, &str)]) -> Vec<String> {
    let mut folders = vec!["specs".to_string()];
    for (path, _) in files {
        let parts: Vec<&str> = path.split('/').collect();
        for depth in 2..parts.len() {
            let folder = parts[..depth].join("/");
            if !folders.contains(&folder) {
                folders.push(folder);
            }
        }
    }
    folders
}

/// The sources of a repository with exactly the given files below `specs/`.
pub fn sources_without_indexes(config: &str, files: &[(&str, &str)]) -> SpecSources {
    let mut entries: Vec<Entry> = Vec::new();
    for folder in folders_of(files).into_iter().skip(1) {
        entries.push(Entry {
            path: folder,
            is_dir: true,
        });
    }
    for (path, _) in files {
        entries.push(Entry {
            path: path.to_string(),
            is_dir: false,
        });
    }
    let markdown = files
        .iter()
        .filter(|(path, _)| path.ends_with(".md"))
        .map(|(path, content)| source_file(path, content))
        .collect();
    let config = source_file("specs/config.toml", config);
    SpecSources {
        config,
        entries,
        markdown,
    }
}

pub fn source_file(path: &str, content: &str) -> SourceFile {
    SourceFile {
        path: path.to_string(),
        content: content.to_string(),
    }
}

pub fn validate_files(files: &[(&str, &str)], placeholders: Placeholders) -> Validation {
    validate(&sources(CONFIG, files), placeholders)
}

/// Diagnostics for the given files, as in CI (placeholders rejected).
pub fn diagnostics_of(files: &[(&str, &str)]) -> Vec<Diagnostic> {
    validate_files(files, Placeholders::Rejected).diagnostics
}

pub fn diagnostics_of_login(content: &str) -> Vec<Diagnostic> {
    diagnostics_of(&[(LOGIN, content)])
}

/// The IDs of the violated rules, in report order.
pub fn rule_ids(diagnostics: &[Diagnostic]) -> Vec<&str> {
    diagnostics
        .iter()
        .map(|diagnostic| diagnostic.rule.id)
        .collect()
}
