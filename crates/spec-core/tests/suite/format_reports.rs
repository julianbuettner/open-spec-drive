use spec_core::report_lines;

use crate::support::{LOGIN, diagnostics_of, diagnostics_of_login, rule_ids};

const TWO_ERRORS: &str = "\
# Login

## AUTH-001 A user MUST be able to sign in.
- Status: done
- Verification: review

## AUTH-002 A user MUST be able to sign out.
- Status: planned
- Verification: review
- Depends on: AUTH-999
";

#[test]
fn format_023_reports_both_errors_with_their_lines() {
    let diagnostics = diagnostics_of_login(TWO_ERRORS);
    let lines: Vec<Option<usize>> = diagnostics.iter().map(|d| d.line).collect();
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-012", "FORMAT-014"]);
    assert_eq!(lines, [Some(4), Some(10)]);
}

#[test]
fn format_023_names_file_line_and_rule() {
    let first = diagnostics_of_login(TWO_ERRORS).remove(0).to_string();
    assert_eq!(
        first,
        "specs/shop/auth/login.md:4: error: in AUTH-001: unknown Status `done`; \
         allowed are `planned`, `open`, `implemented` or `removed` [FORMAT-012]"
    );
}

#[test]
fn format_036_names_the_spec_of_each_error() {
    let diagnostics = diagnostics_of_login(TWO_ERRORS);
    let specs: Vec<Option<&str>> = diagnostics
        .iter()
        .map(|diagnostic| diagnostic.spec.as_deref())
        .collect();
    assert_eq!(specs, [Some("AUTH-001"), Some("AUTH-002")]);
}

#[test]
fn format_036_an_error_outside_a_spec_names_none() {
    let diagnostics = diagnostics_of_login("Login\n");
    assert!(!diagnostics.is_empty());
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| diagnostic.spec.is_none())
    );
}

/// A file with `count` specs of the unknown status `active`, numbered from `first`.
fn outdated_specs(first: usize, count: usize) -> String {
    let mut file = "# Specs\n".to_string();
    for number in first..first + count {
        file.push_str(&format!(
            "\n## AUTH-{number:03} Rule {number} MUST hold.\n- Status: active\n- Verification: review\n\nIt holds.\n"
        ));
    }
    file
}

#[test]
fn format_037_prints_a_repeated_error_once_with_its_files_and_lines() {
    let (login, logout) = (outdated_specs(1, 3), outdated_specs(4, 1));
    let diagnostics = diagnostics_of(&[(LOGIN, &login), ("specs/shop/auth/logout.md", &logout)]);
    assert_eq!(
        report_lines(&diagnostics),
        [
            "error: unknown Status `active`; allowed are `planned`, `open`, `implemented` or \
             `removed` [FORMAT-012], 4 times:",
            "  specs/shop/auth/login.md: 4, 10, 16",
            "  specs/shop/auth/logout.md: 4",
        ]
    );
}

#[test]
fn format_037_prints_up_to_three_equal_errors_each_on_its_line() {
    let diagnostics = diagnostics_of_login(&outdated_specs(1, 3));
    let lines = report_lines(&diagnostics);
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines[2].starts_with("specs/shop/auth/login.md:16: error: in AUTH-003:"));
}
