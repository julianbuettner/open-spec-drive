//! TypeScript tests: calls of `it` or `test`, their focused and skipped forms and their
//! variants whose first argument is a string literal, anywhere in the file, such as
//! inside `describe` blocks (DETECT-012, DETECT-013, DETECT-031). Vitest, Jest and Mocha
//! share this syntax.

use oxc_allocator::Allocator;
use oxc_ast::ast::{Argument, CallExpression, Expression};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::SourceType;

use crate::lines::LineIndex;
use crate::{Error, ErrorKind, Language, Test};

/// `it` and `test`, and `fit`, `xit` and `xtest`, their focused and skipped forms in Jest
/// and Mocha (DETECT-031).
const TEST_FUNCTIONS: [&str; 5] = ["it", "test", "fit", "xit", "xtest"];

pub(crate) fn detect_tests(path: &str, content: &str) -> Result<Vec<Test>, Error> {
    let allocator = Allocator::default();
    // `.ts` files are not parsed as TSX, where `<T>(x) => x` would be an element
    // (DETECT-015).
    let source_type = SourceType::from_path(path).unwrap_or_else(|_| SourceType::ts());
    let parsed = Parser::new(&allocator, content, source_type).parse();
    let lines = LineIndex::new(content);
    if let Some(error) = parsed.diagnostics.errors().next() {
        let offset = error.labels.first().map(|label| label.offset());
        return Err(Error {
            kind: ErrorKind::UnparsableSource,
            language: Language::TypeScript,
            file: path.to_string(),
            line: offset.map(|offset| lines.line(offset as usize)),
            message: format!("cannot parse the file, so its tests are not detected: {error}"),
        });
    }
    let mut collector = TestCollector {
        path,
        lines,
        tests: Vec::new(),
    };
    collector.visit_program(&parsed.program);
    Ok(collector.tests)
}

struct TestCollector<'f> {
    path: &'f str,
    lines: LineIndex,
    tests: Vec<Test>,
}

impl<'a> Visit<'a> for TestCollector<'_> {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if calls_test_function(&call.callee)
            && let Some((name, offset)) = call.arguments.first().and_then(literal_name)
        {
            self.tests.push(Test {
                name,
                file: self.path.to_string(),
                line: self.lines.line(offset),
            });
        }
        walk::walk_call_expression(self, call);
    }
}

/// `it(…)`, `test(…)` and their forms such as `xit(…)`, and their variants such as
/// `test.skip(…)` or `it.only(…)`.
fn calls_test_function(callee: &Expression) -> bool {
    let name = match callee {
        Expression::Identifier(identifier) => identifier.name.as_str(),
        Expression::StaticMemberExpression(member) => match &member.object {
            Expression::Identifier(identifier) => identifier.name.as_str(),
            _ => return false,
        },
        _ => return false,
    };
    TEST_FUNCTIONS.contains(&name)
}

/// The text and offset of a string literal or a template literal without
/// substitutions; names built at runtime are not known from the source (DETECT-014),
/// and names with lone surrogates cannot be spec IDs.
fn literal_name(argument: &Argument) -> Option<(String, usize)> {
    match argument {
        Argument::StringLiteral(literal) => {
            let text = literal.value.as_str()?;
            Some((text.to_string(), literal.span.start as usize))
        }
        Argument::TemplateLiteral(template) => {
            let text = template.single_quasi()?.as_str()?;
            Some((text.to_string(), template.span.start as usize))
        }
        _ => None,
    }
}
