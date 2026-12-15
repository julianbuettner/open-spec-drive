//! Finds tests and lint rules in the files of the code roots (COVER-002).

use test_detection::{ErrorKind, Language};

use super::Detected;
use crate::files::is_hidden;
use crate::{CodeRoot, Config, Diagnostic, SourceFile, rules};

/// Tests and lint rules in the files below each code root. Whether a code root exists
/// is up to the caller, which knows about folders without files.
pub fn detect_code(files: &[SourceFile], config: &Config) -> Detected {
    let mut detected = Detected::default();
    for code_root in &config.code_roots {
        let language = code_root.language;
        let base = code_root_base(code_root);
        for file in files
            .iter()
            .filter(|file| is_source_in(file, base, language))
        {
            match language.detect_tests(&file.path, &file.content) {
                Ok(tests) => detected.tests.extend(tests),
                Err(error) => detected.diagnostics.push(diagnostic(error)),
            }
        }
        let lint_config = language.lint_config_file();
        let lint_config = lint_config.map(|name| join(base, name));
        if let Some(file) = files
            .iter()
            .find(|file| Some(&file.path) == lint_config.as_ref())
        {
            match language.detect_lint_rules(&file.path, &file.content) {
                Ok(rules) => detected.lint_rules.extend(rules),
                Err(error) => detected.diagnostics.push(diagnostic(error)),
            }
        }
    }
    detected
}

/// The code root's folder relative to the repository root; empty for the root itself.
pub fn code_root_base(code_root: &CodeRoot) -> &str {
    let base = code_root.path.trim_start_matches("./").trim_matches('/');
    if base == "." { "" } else { base }
}

/// A file that detection could not read, under the rule of its kind and language: a
/// source file that does not parse is a warning, a broken lint config an error.
fn diagnostic(error: test_detection::Error) -> Diagnostic {
    let test_detection::Error {
        kind,
        language,
        file,
        line,
        message,
    } = error;
    match (kind, language) {
        (ErrorKind::UnparsableSource, Language::Rust) => {
            Diagnostic::warning(rules::RUST_TEST_DETECTION, &file, line, message)
        }
        (ErrorKind::UnparsableSource, Language::TypeScript) => {
            Diagnostic::warning(rules::TYPESCRIPT_TEST_DETECTION, &file, line, message)
        }
        (ErrorKind::UnparsableSource, Language::CSharp) => {
            Diagnostic::warning(rules::CSHARP_TEST_DETECTION, &file, line, message)
        }
        (ErrorKind::UnreadableLintConfig, _) => {
            Diagnostic::error(rules::RUST_LINT_RULES, &file, line, message)
        }
    }
}

fn is_source_in(file: &SourceFile, base: &str, language: Language) -> bool {
    let Some(relative) = relative_to(&file.path, base) else {
        return false;
    };
    let mut folders = relative.split('/').rev().skip(1);
    language.is_source_file(&file.path)
        && !is_hidden(relative)
        && !folders.any(|name| language.is_skipped_folder(name))
}

fn relative_to<'a>(path: &'a str, base: &str) -> Option<&'a str> {
    match base {
        "" => Some(path),
        _ => path.strip_prefix(base)?.strip_prefix('/'),
    }
}

pub fn join(folder: &str, name: &str) -> String {
    match folder {
        "" => name.to_string(),
        _ => format!("{folder}/{name}"),
    }
}
