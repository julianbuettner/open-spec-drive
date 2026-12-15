//! The supported languages and everything language-specific behind one interface
//! (DETECT-005): Rust, TypeScript and C#, their frameworks, which files and folders hold
//! their sources, and the detection of their tests and lint rules.

use serde::Deserialize;

use crate::{Error, LintRule, Test, clippy, csharp, rust, typescript};

/// A language whose tests are detected. Adding a language means adding a variant here
/// and a module that detects its tests (README, "Adding a language").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Rust,
    TypeScript,
    CSharp,
}

/// A test framework whose tests are detected (DETECT-001). The frameworks of a language
/// write tests the same way, so a detected test does not know its framework (DETECT-003).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Framework {
    name: &'static str,
    example: &'static str,
}

impl Framework {
    pub fn name(self) -> &'static str {
        self.name
    }

    /// How a test of the framework starts, such as `#[tokio::test]`.
    pub fn example(self) -> &'static str {
        self.example
    }
}

/// Every attribute whose last path segment is `test` counts (DETECT-009), so the
/// test attributes of other crates, such as `#[sqlx::test]`, work like Tokio's.
const RUST_FRAMEWORKS: [Framework; 3] = [
    Framework {
        name: "libtest",
        example: "#[test]",
    },
    Framework {
        name: "rstest",
        example: "#[rstest]",
    },
    Framework {
        name: "Tokio",
        example: "#[tokio::test]",
    },
];

const TYPESCRIPT_FRAMEWORKS: [Framework; 3] = [
    Framework {
        name: "Vitest",
        example: "test(\"…\", () => {})",
    },
    Framework {
        name: "Jest",
        example: "test(\"…\", () => {})",
    },
    Framework {
        name: "Mocha",
        example: "it(\"…\", () => {})",
    },
];

/// Each framework has attributes of its own, all of which are detected (DETECT-041).
const CSHARP_FRAMEWORKS: [Framework; 3] = [
    Framework {
        name: "xUnit",
        example: "[Fact]",
    },
    Framework {
        name: "NUnit",
        example: "[Test]",
    },
    Framework {
        name: "MSTest",
        example: "[TestMethod]",
    },
];

/// Extensions of TypeScript source files, also of ES and CommonJS modules (DETECT-020).
const TYPESCRIPT_EXTENSIONS: [&str; 4] = [".ts", ".tsx", ".mts", ".cts"];

/// Folders of build output, which repeat the tests of the sources (DETECT-021). `obj`
/// holds the sources that the .NET SDK generates, `bin` its build output.
const RUST_BUILD_FOLDERS: [&str; 1] = ["target"];
const TYPESCRIPT_BUILD_FOLDERS: [&str; 1] = ["dist"];
const CSHARP_BUILD_FOLDERS: [&str; 2] = ["bin", "obj"];

/// Folders of installed packages, which hold no tests of the project (DETECT-021).
const PACKAGE_FOLDER: &str = "node_modules";

impl Language {
    pub const ALL: [Language; 3] = [Language::Rust, Language::TypeScript, Language::CSharp];

    /// The name in configuration, such as `language = "rust"` (DETECT-002).
    pub fn name(self) -> &'static str {
        match self {
            Language::Rust => "rust",
            Language::TypeScript => "typescript",
            Language::CSharp => "csharp",
        }
    }

    pub fn frameworks(self) -> &'static [Framework] {
        match self {
            Language::Rust => &RUST_FRAMEWORKS,
            Language::TypeScript => &TYPESCRIPT_FRAMEWORKS,
            Language::CSharp => &CSHARP_FRAMEWORKS,
        }
    }

    /// Whether a file holds source code that can contain tests (DETECT-020).
    pub fn is_source_file(self, path: &str) -> bool {
        match self {
            Language::Rust => path.ends_with(".rs"),
            Language::TypeScript => TYPESCRIPT_EXTENSIONS
                .iter()
                .any(|extension| path.ends_with(extension)),
            Language::CSharp => path.ends_with(".cs"),
        }
    }

    /// Whether a folder of this name is skipped when looking for source files: build
    /// output and installed packages (DETECT-021).
    pub fn is_skipped_folder(self, name: &str) -> bool {
        let build_folders: &[&str] = match self {
            Language::Rust => &RUST_BUILD_FOLDERS,
            Language::TypeScript => &TYPESCRIPT_BUILD_FOLDERS,
            Language::CSharp => &CSHARP_BUILD_FOLDERS,
        };
        build_folders.contains(&name) || name == PACKAGE_FOLDER
    }

    /// The lint config file at the top of a code root, if the language has lint rules
    /// that are detected (DETECT-016).
    pub fn lint_config_file(self) -> Option<&'static str> {
        match self {
            Language::Rust => Some(clippy::CONFIG_FILE),
            Language::TypeScript | Language::CSharp => None,
        }
    }

    /// The tests in one source file (DETECT-003).
    pub fn detect_tests(self, path: &str, content: &str) -> Result<Vec<Test>, Error> {
        match self {
            Language::Rust => rust::detect_tests(path, content),
            Language::TypeScript => typescript::detect_tests(path, content),
            Language::CSharp => csharp::detect_tests(path, content),
        }
    }

    /// The tests in all source files of the language among `(path, content)` pairs,
    /// with an error in place of the tests of each file that does not parse
    /// (DETECT-004, DETECT-025).
    pub fn detect_tests_in<'a>(
        self,
        files: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> impl Iterator<Item = Result<Test, Error>> {
        files
            .into_iter()
            .filter(move |(path, _)| self.is_source_file(path))
            .flat_map(
                move |(path, content)| match self.detect_tests(path, content) {
                    Ok(tests) => tests.into_iter().map(Ok).collect(),
                    Err(error) => vec![Err(error)],
                },
            )
    }

    /// The lint rules in the language's lint config file (DETECT-017); none for a
    /// language without one.
    pub fn detect_lint_rules(self, path: &str, content: &str) -> Result<Vec<LintRule>, Error> {
        match self {
            Language::Rust => clippy::detect_lint_rules(path, content),
            Language::TypeScript | Language::CSharp => Ok(Vec::new()),
        }
    }
}
