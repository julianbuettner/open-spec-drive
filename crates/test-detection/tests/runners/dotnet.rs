//! The .NET runners of xUnit, NUnit and MSTest, on Microsoft.Testing.Platform: the test
//! application lists every test it discovers, skipped, ignored and explicit ones too, with
//! `--list-tests json` (DETECT-038). `dotnet test --list-tests` prints only the display
//! names, which NUnit and MSTest give without namespace and class.

use serde::Deserialize;

use crate::Listed;
use crate::command::run;
use crate::example::Example;

#[derive(Deserialize)]
struct Listing {
    tests: Vec<TestNode>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TestNode {
    /// The name the runner prints: xUnit's with namespace and class, NUnit's and MSTest's
    /// without; a row's with its arguments, a display name in place of the method's.
    display_name: String,
    #[serde(rename = "type")]
    method: Method,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Method {
    namespace: String,
    /// The class that runs the test, nested ones joined by `+`; for a test of an abstract
    /// base class each class that derives from it (DETECT-044).
    type_name: String,
}

/// Restores the example's packages from its lockfile, builds it and lists its tests.
pub fn list(example: &Example) -> Vec<Listed> {
    run(&example.dir, "dotnet", &["restore", "--locked-mode"]);
    run(&example.dir, "dotnet", &["build", "--no-restore"]);
    let args = ["run", "--no-build", "--", "--list-tests", "json"];
    let output = run(&example.dir, "dotnet", &args);
    let listing: Listing = serde_json::from_str(&output).unwrap();
    let tests = listing.tests.into_iter();
    tests
        .map(|test| Listed {
            file: None,
            name: runner_name(test),
        })
        .collect()
}

/// The display name after the namespace and class, which xUnit's has already:
/// `Auth.Tests.AccountTests.RejectsAWrongPassword(attempt: "")`.
fn runner_name(test: TestNode) -> String {
    let Method {
        namespace,
        type_name,
    } = test.method;
    let class = match namespace.as_str() {
        "" => type_name,
        _ => format!("{namespace}.{type_name}"),
    };
    let prefix = format!("{class}.");
    let display_name = test.display_name.as_str();
    let own = display_name.strip_prefix(&prefix).unwrap_or(display_name);
    format!("{prefix}{own}")
}
