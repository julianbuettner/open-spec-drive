//! Rust tests: functions with an attribute whose last path segment is `test` or
//! `rstest` (DETECT-009), at the top of the file and in inline modules (DETECT-010).

use syn::{Attribute, Item};

use crate::{Error, ErrorKind, Language, Test};

const TEST_ATTRIBUTES: [&str; 2] = ["test", "rstest"];

pub(crate) fn detect_tests(path: &str, content: &str) -> Result<Vec<Test>, Error> {
    let syntax = syn::parse_file(content).map_err(|error| Error {
        kind: ErrorKind::UnparsableSource,
        language: Language::Rust,
        file: path.to_string(),
        line: Some(error.span().start().line),
        message: format!("cannot parse the file, so its tests are not detected: {error}"),
    })?;
    let mut tests = Vec::new();
    collect_tests(&syntax.items, path, &mut tests);
    Ok(tests)
}

/// Collects test functions, including those in inline modules. Function bodies and
/// `impl` blocks are not searched: the test harness runs no tests from there either.
fn collect_tests(items: &[Item], path: &str, tests: &mut Vec<Test>) {
    for item in items {
        match item {
            Item::Fn(function) if is_test(&function.attrs) => tests.push(Test {
                name: function.sig.ident.to_string(),
                file: path.to_string(),
                line: function.sig.ident.span().start().line,
            }),
            Item::Mod(module) => {
                if let Some((_, inner)) = &module.content {
                    collect_tests(inner, path, tests);
                }
            }
            _ => {}
        }
    }
}

fn is_test(attributes: &[Attribute]) -> bool {
    attributes.iter().any(|attribute| {
        let last = attribute.path().segments.last();
        last.is_some_and(|segment| TEST_ATTRIBUTES.iter().any(|name| segment.ident == name))
    })
}
