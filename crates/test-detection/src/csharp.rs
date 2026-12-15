//! C# tests: methods with a test attribute of xUnit, NUnit or MSTest (DETECT-041) in
//! classes, records and structs at any depth, named by the method (DETECT-042). An
//! attribute counts by its own name: `using` aliases and derived attributes are not
//! resolved (DETECT-043), and an inherited test stays in the class that declares it
//! (DETECT-044).

use tree_sitter::{Node, Parser, Tree};

use crate::{Error, ErrorKind, Language, Test};

/// The test attributes without the suffix `Attribute`: xUnit's `Fact` and `Theory`,
/// NUnit's `Test`, `TestCase`, `TestCaseSource` and `Theory`, MSTest's `TestMethod` and
/// `DataTestMethod`.
const TEST_ATTRIBUTES: [&str; 7] = [
    "Fact",
    "Theory",
    "Test",
    "TestCase",
    "TestCaseSource",
    "TestMethod",
    "DataTestMethod",
];

pub(crate) fn detect_tests(path: &str, content: &str) -> Result<Vec<Test>, Error> {
    let tree = parse(content).map_err(|reason| unparsable(path, None, &reason))?;
    if let Some(node) = first_syntax_error(tree.root_node()) {
        let line = Some(node.start_position().row + 1);
        return Err(unparsable(path, line, &describe(node, content)));
    }
    let tests = method_declarations(tree.root_node())
        .into_iter()
        .filter(|method| is_test(*method, content))
        .filter_map(|method| method.child_by_field_name("name"))
        .map(|name| Test {
            name: identifier(name, content).to_string(),
            file: path.to_string(),
            line: name.start_position().row + 1,
        })
        .collect();
    Ok(tests)
}

fn parse(content: &str) -> Result<Tree, String> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .map_err(|error| error.to_string())?;
    parser
        .parse(content, None)
        .ok_or_else(|| "the parser gave no syntax tree".to_string())
}

fn unparsable(path: &str, line: Option<usize>, reason: &str) -> Error {
    Error {
        kind: ErrorKind::UnparsableSource,
        language: Language::CSharp,
        file: path.to_string(),
        line,
        message: format!("cannot parse the file, so its tests are not detected: {reason}"),
    }
}

/// tree-sitter recovers from syntax errors and marks them with error and missing nodes
/// (DETECT-040). This follows the first marked branch down to its innermost error,
/// which names the line of the problem better than an error around a whole class.
fn first_syntax_error(root: Node) -> Option<Node> {
    let mut node = root;
    if !node.has_error() {
        return None;
    }
    loop {
        if node.is_missing() {
            return Some(node);
        }
        let mut cursor = node.walk();
        let child = node.children(&mut cursor).find(Node::has_error);
        match child {
            Some(child) => node = child,
            None => return Some(node),
        }
    }
}

/// What is wrong at an error node, such as ``missing `;` `` or ``unexpected `= ;` ``,
/// with at most the first [`QUOTED_CHARS`] characters of its first line.
fn describe(node: Node, content: &str) -> String {
    if node.is_missing() {
        return format!("missing `{}`", node.kind());
    }
    let text = content.get(node.byte_range()).unwrap_or_default();
    let line = text.lines().next().unwrap_or_default().trim();
    if line.is_empty() {
        return "unexpected end of file".to_string();
    }
    let quoted: String = line.chars().take(QUOTED_CHARS).collect();
    let cut = if quoted.len() < line.len() { "…" } else { "" };
    format!("unexpected `{quoted}{cut}`")
}

const QUOTED_CHARS: usize = 40;

/// Every method declaration of the file, in classes, records and structs at any depth,
/// in namespaces and under preprocessor directives. Local functions are statements of
/// another kind and not among them.
fn method_declarations(root: Node) -> Vec<Node> {
    let mut methods = Vec::new();
    let mut cursor = root.walk();
    loop {
        let node = cursor.node();
        let is_method = node.kind() == "method_declaration";
        if is_method {
            methods.push(node);
        }
        if !is_method && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return methods;
            }
        }
    }
}

fn is_test(method: Node, content: &str) -> bool {
    let mut names = Vec::new();
    collect_attribute_names(method, content, &mut names);
    names
        .iter()
        .any(|name| TEST_ATTRIBUTES.contains(&name.strip_suffix("Attribute").unwrap_or(name)))
}

/// The names of the attributes in the attribute lists of a declaration, also of the
/// lists in the branches of `#if` directives.
fn collect_attribute_names<'c>(node: Node, content: &'c str, names: &mut Vec<&'c str>) {
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        match child.kind() {
            "attribute_list" => {
                let mut cursor = child.walk();
                let attributes = child.named_children(&mut cursor);
                let found =
                    attributes.filter_map(|attribute| attribute.child_by_field_name("name"));
                names.extend(found.filter_map(|name| simple_name(name, content)));
            }
            "preproc_if_in_attribute_list" | "preproc_elif" | "preproc_else" => {
                collect_attribute_names(child, content, names);
            }
            _ => {}
        }
    }
}

/// The name without its namespace: `Fact` of `Fact`, `Xunit.Fact` and
/// `global::Xunit.Fact`. A generic name is no test attribute.
fn simple_name<'c>(name: Node, content: &'c str) -> Option<&'c str> {
    match name.kind() {
        "identifier" => Some(identifier(name, content)),
        "qualified_name" | "alias_qualified_name" => {
            simple_name(name.child_by_field_name("name")?, content)
        }
        _ => None,
    }
}

/// The text of an identifier without the `@` of a verbatim identifier such as `@class`.
fn identifier<'c>(node: Node, content: &'c str) -> &'c str {
    let text = content.get(node.byte_range()).unwrap_or_default();
    text.strip_prefix('@').unwrap_or(text)
}
