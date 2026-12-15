//! A file that detection could not read (DETECT-022, DETECT-023, DETECT-024).

use crate::Language;

/// What could not be read, so that a caller can report each kind under a rule of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// A source file that does not parse; none of its tests are detected.
    UnparsableSource,
    /// A lint config that is no valid TOML or has entries of the wrong shape; none of
    /// its lint rules are detected.
    UnreadableLintConfig,
}

/// A source file or lint config that could not be read, with the line of the problem
/// where the parser names one.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{file}{}: {message}", line.map(|line| format!(":{line}")).unwrap_or_default())]
pub struct Error {
    pub kind: ErrorKind,
    pub language: Language,
    pub file: String,
    pub line: Option<usize>,
    /// A sentence for humans, such as `cannot parse the file, so its tests are not
    /// detected: …`.
    pub message: String,
}
