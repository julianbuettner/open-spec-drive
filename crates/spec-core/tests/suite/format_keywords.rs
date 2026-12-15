use crate::support::{
    AUTH_INDEX, LOGIN, VALID, diagnostics_of_description, diagnostics_of_login, rule_ids,
    validate_files,
};
use spec_core::Placeholders;

const STATEMENT: &str = "A user MUST be able to sign in with a password.";

fn with_statement(statement: &str) -> String {
    VALID.replace(STATEMENT, statement)
}

#[test]
fn format_016_rejects_keyword_in_explanatory_text() {
    let diagnostics = diagnostics_of_description("Passwords SHOULD be long.");
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-016"]);
    assert_eq!(diagnostics[0].file, AUTH_INDEX);
    assert_eq!(diagnostics[0].line, Some(3));
}

#[test]
fn format_016_rejects_keywords_in_fields_and_scenarios() {
    let content = VALID
        .replace(
            "- Verification: test",
            "- Verification: test\n- Depends on: AUTH-001",
        )
        .replace(
            "- THEN the user is signed in",
            "- THEN the user MUST be signed in",
        );
    assert_eq!(rule_ids(&diagnostics_of_login(&content)), ["FORMAT-016"]);
}

#[test]
fn format_016_accepts_keyword_in_code_span() {
    let description = "Passwords `SHOULD` be long.";
    assert_eq!(diagnostics_of_description(description), vec![]);
}

#[test]
fn format_017_rejects_synonym_in_statement() {
    let diagnostics = diagnostics_of_login(&with_statement(
        "A user MUST be able to sign in; SHALL is wrong.",
    ));
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-017"]);
}

#[test]
fn format_017_rejects_synonym_in_explanatory_text() {
    let diagnostics = diagnostics_of_description("A password is REQUIRED.");
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-017"]);
}

#[test]
fn format_018_ignores_example_in_code_block() {
    let example = "Example:\n\n```markdown\n## AUTH-999 It SHOULD and MUST and SHALL.\n- Status: done\n```\n\n    ## AUTH-998 Indented SHOULD\n";
    let index = format!("# Sign-in\n\n{example}");
    let files = [(LOGIN, VALID), (AUTH_INDEX, index.as_str())];
    let validation = validate_files(&files, Placeholders::Rejected);
    assert_eq!(validation.diagnostics, vec![]);
    let ids: Vec<&str> = validation
        .specs
        .iter()
        .map(|spec| spec.id.as_str())
        .collect();
    assert_eq!(ids, ["AUTH-001"]);
}

const REMOVED: &str = "# Login\n\n## AUTH-001 A user MUST be able to sign in with a password.\n- Status: removed\n- Verification: test\n\nRemoved because single sign-on replaces passwords.\n";

#[test]
fn format_020_accepts_removed_spec_with_its_statement_and_a_reason() {
    assert_eq!(diagnostics_of_login(REMOVED), vec![]);
}

#[test]
fn format_020_rejects_removed_spec_without_reason() {
    let without_reason =
        REMOVED.replace("\nRemoved because single sign-on replaces passwords.\n", "");
    assert_eq!(
        rule_ids(&diagnostics_of_login(&without_reason)),
        ["FORMAT-020"]
    );
}

#[test]
fn format_016_rejects_keyword_in_rationale() {
    let diagnostics =
        diagnostics_of_login(&REMOVED.replace("Removed because", "Users MUST use SSO;"));
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-016"]);
}
