//! Finds tests and lint rules in source code without compiling it, for every supported
//! [`Language`] behind the same functions (DETECT-005).
//!
//! The crate does no I/O (DETECT-006): callers pass each file's path and content.
//!
//! ```
//! use test_detection::Language;
//!
//! let tests = Language::Rust.detect_tests("src/lib.rs", "#[test]\nfn auth_003_locks() {}\n")?;
//! assert_eq!((tests[0].name.as_str(), tests[0].line), ("auth_003_locks", 2));
//! # Ok::<(), test_detection::Error>(())
//! ```

mod clippy;
mod csharp;
mod error;
mod language;
mod lines;
mod rust;
mod typescript;

pub use error::{Error, ErrorKind};
pub use language::{Framework, Language};

/// A test found in a source file (DETECT-003).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Test {
    /// The function name in Rust, the first argument of the call in TypeScript, the
    /// method name in C#.
    pub name: String,
    /// The path as the caller passed it.
    pub file: String,
    /// The 1-based line of the name.
    pub line: usize,
}

/// A rule of a lint config, such as an entry of `disallowed-methods` in `clippy.toml`
/// (DETECT-017).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintRule {
    /// What the rule forbids, e.g. ``disallowed-methods `std::thread::sleep` ``.
    pub name: String,
    /// Empty if the rule gives none (DETECT-018).
    pub reason: String,
    pub file: String,
    /// The 1-based line where the entry starts.
    pub line: usize,
}
