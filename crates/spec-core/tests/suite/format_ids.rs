use crate::support::{
    LOGIN, VALID, diagnostics_of, diagnostics_of_description, diagnostics_of_login, rule_ids,
    validate_files,
};
use spec_core::Placeholders;

#[test]
fn format_007_rejects_prefix_of_other_domain() {
    let diagnostics = diagnostics_of_login(&VALID.replace("AUTH-001", "RT-001"));
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-007"]);
    assert!(diagnostics[0].message.contains("AUTH"));
}

#[test]
fn format_007_accepts_own_patterns() {
    for id in [
        "AUTH-LOGIN-001",
        "AUTH-001-A",
        "AUTH-A-123",
        "AUTH-7",
        "AUTH-2FA",
    ] {
        let diagnostics = diagnostics_of_login(&VALID.replace("AUTH-001", id));
        assert_eq!(diagnostics, vec![], "{id}");
    }
}

#[test]
fn format_007_rejects_lowercase_and_empty_parts() {
    for id in [
        "AUTH-login-1",
        "auth-001",
        "AUTH-",
        "AUTH--1",
        "AUTH-1-",
        "AUTH-1.2",
    ] {
        let diagnostics = diagnostics_of_login(&VALID.replace("AUTH-001", id));
        assert_eq!(rule_ids(&diagnostics), ["FORMAT-007"], "{id}");
    }
}

#[test]
fn format_008_rejects_duplicate_id() {
    let other = "specs/shop/auth/logout.md";
    let diagnostics = diagnostics_of(&[(LOGIN, VALID), (other, VALID)]);
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-008"]);
    assert!(
        diagnostics[0].message.contains("login.md:3"),
        "{}",
        diagnostics[0].message
    );
}

const TWO_SPECS: &str = "\
# Login

## AUTH-001 A user MUST be able to sign in.
- Status: planned
- Verification: review

## AUTH-002 A user MUST be able to sign out.
- Status: planned
- Verification: review
- Depends on: AUTH-001
";

#[test]
fn format_014_accepts_existing_references() {
    let replaces = TWO_SPECS.replace(
        "- Depends on: AUTH-001",
        "- Depends on: AUTH-001\n- Replaces: AUTH-001, AUTH-002",
    );
    assert_eq!(diagnostics_of_login(&replaces), vec![]);
}

#[test]
fn format_014_rejects_unknown_reference() {
    let diagnostics =
        diagnostics_of_login(&TWO_SPECS.replace("Depends on: AUTH-001", "Depends on: AUTH-999"));
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-014"]);
    assert_eq!(diagnostics[0].line, Some(10));
}

#[test]
fn format_014_rejects_other_separators() {
    let diagnostics = diagnostics_of_login(&TWO_SPECS.replace(
        "- Depends on: AUTH-001\n",
        "- Depends on: AUTH-001; AUTH-002\n",
    ));
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-014"]);
}

const NEW_SPEC: &str = "\n## NEW-1 After [OPEN: how many?] failed attempts, the account MUST be locked.\n- Status: planned\n- Verification: review\n- Depends on: AUTH-001\n\n## NEW-2 An administrator MAY unlock an account.\n- Status: planned\n- Verification: review\n- Depends on: NEW-1\n";

#[test]
fn format_024_rejects_placeholder_in_ci() {
    let content = format!("{VALID}{NEW_SPEC}");
    let diagnostics = validate_files(&[(LOGIN, &content)], Placeholders::Rejected).diagnostics;
    let messages: Vec<&str> = diagnostics.iter().map(|d| d.message.as_str()).collect();
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-024"; 4], "{messages:?}");
}

#[test]
fn format_024_allows_placeholder_while_writing() {
    let content = format!("{VALID}{NEW_SPEC}");
    let validation = validate_files(&[(LOGIN, &content)], Placeholders::Allowed);
    assert_eq!(validation.diagnostics, vec![]);
}

#[test]
fn format_024_ignores_placeholders_in_code_spans() {
    let description = "New specs get `NEW-1` and `[OPEN: …]`.";
    assert_eq!(diagnostics_of_description(description), vec![]);
}

#[test]
fn format_024_allowed_open_markers_are_counted() {
    let file = VALID.replace("a password", "a password [OPEN: which one?]");
    let validation = validate_files(&[(LOGIN, &file)], Placeholders::Allowed);
    assert_eq!(validation.open_markers, 1);
    let validation = validate_files(&[(LOGIN, VALID)], Placeholders::Allowed);
    assert_eq!(validation.open_markers, 0);
}
