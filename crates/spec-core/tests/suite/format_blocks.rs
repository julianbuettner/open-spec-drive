use spec_core::Placeholders;

use crate::support::{
    LOGIN, VALID, diagnostics_of, diagnostics_of_login, rule_ids, validate_files,
};

#[test]
fn format_011_the_heading_is_the_statement() {
    let with_code = VALID.replace("a password.", "a password in `/login`.");
    let specs = validate_files(&[(LOGIN, &with_code)], Placeholders::Allowed).specs;
    assert_eq!(
        specs[0].statement,
        "A user MUST be able to sign in with a password in `/login`."
    );
    assert_eq!(specs[0].rationale, None);
}

#[test]
fn format_011_rejects_heading_without_statement() {
    let no_statement = VALID.replace(
        "## AUTH-001 A user MUST be able to sign in with a password.",
        "## AUTH-001",
    );
    assert_eq!(
        rule_ids(&diagnostics_of_login(&no_statement)),
        ["FORMAT-011"]
    );
}

#[test]
fn format_011_rejects_missing_fields_at_end_of_file() {
    let content = "# Login\n\n## AUTH-001 A user MUST be able to sign in.\n";
    let diagnostics = diagnostics_of_login(content);
    assert_eq!(
        rule_ids(&diagnostics),
        ["FORMAT-011", "FORMAT-012", "FORMAT-012"]
    );
    assert_eq!(diagnostics[0].line, Some(3));
}

const RATIONALE: &str = "Users have no other way in.\n\nA passkey comes later.\n";

#[test]
fn format_011_paragraphs_below_the_fields_are_the_rationale() {
    let with_rationale = VALID.replace("test\n\n", &format!("test\n\n{RATIONALE}\n"));
    let validation = validate_files(&[(LOGIN, &with_rationale)], Placeholders::Rejected);
    assert_eq!(validation.diagnostics, vec![]);
    assert_eq!(
        validation.specs[0].rationale.as_deref(),
        Some(RATIONALE.trim_end())
    );
}

#[test]
fn format_011_rejects_other_blocks_than_paragraphs_in_the_rationale() {
    let with_list = VALID.replace("test\n\n", "test\n\nWhy:\n\n* no other way in\n\n");
    assert_eq!(rule_ids(&diagnostics_of_login(&with_list)), ["FORMAT-011"]);
}

#[test]
fn format_011_rejects_the_former_rationale_field() {
    let field = VALID.replace("test\n", "test\n- Rationale: No other way in.\n");
    let diagnostics = diagnostics_of_login(&field);
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-011"]);
    assert!(
        diagnostics[0]
            .message
            .contains("paragraphs below the fields")
    );
}

#[test]
fn format_011_rejects_unknown_and_duplicate_fields() {
    let fields = VALID.replace(
        "- Verification: test\n",
        "- Verification: test\n- Owner: Anna\n- Status: implemented\n",
    );
    let diagnostics = diagnostics_of_login(&fields);
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-011", "FORMAT-011"]);
    assert!(diagnostics[0].message.contains("Owner"));
}

#[test]
fn format_011_rejects_level_2_heading_without_id() {
    let background = format!(
        "{VALID}\n## Background\n- Status: planned\n- Verification: review\n\nText follows.\n"
    );
    assert_eq!(rule_ids(&diagnostics_of_login(&background)), ["FORMAT-011"]);
}

#[test]
fn format_012_rejects_unknown_status() {
    let diagnostics = diagnostics_of_login(&VALID.replace("Status: planned", "Status: done"));
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-012"]);
    assert_eq!(diagnostics[0].line, Some(4));
}

#[test]
fn format_012_accepts_the_four_statuses() {
    for status in ["planned", "open", "implemented", "removed"] {
        let content = VALID.replace("Status: planned", &format!("Status: {status}"));
        let ids = rule_ids(&diagnostics_of_login(&content)).join(" ");
        assert!(!ids.contains("FORMAT-012"), "{status}: {ids}");
    }
}

#[test]
fn format_012_rejects_the_former_status_active() {
    let diagnostics = diagnostics_of_login(&VALID.replace("Status: planned", "Status: active"));
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-012"]);
    assert!(
        diagnostics[0]
            .message
            .contains("`planned`, `open`, `implemented` or `removed`"),
        "{}",
        diagnostics[0].message
    );
}

#[test]
fn format_012_rejects_missing_verification() {
    let diagnostics = diagnostics_of_login(&VALID.replace("- Verification: test\n", ""));
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-012"]);
    assert!(diagnostics[0].message.contains("Verification"));
}

#[test]
fn format_032_spec_with_scan_excluded_is_valid_and_marked() {
    let excluded = VALID.replace(
        "- Verification: test\n",
        "- Verification: test\n- Scan: excluded\n",
    );
    assert_eq!(rule_ids(&diagnostics_of_login(&excluded)), [""; 0]);
    let specs = validate_files(&[(LOGIN, &excluded)], Placeholders::Allowed).specs;
    assert!(specs[0].scan_excluded);
    let specs = validate_files(&[(LOGIN, VALID)], Placeholders::Allowed).specs;
    assert!(!specs[0].scan_excluded);
}

#[test]
fn format_035_spec_with_kind_technical_is_marked_technical() {
    let technical = VALID.replace(
        "- Verification: test\n",
        "- Verification: test\n- Kind: technical\n\nFast.\n",
    );
    let specs = validate_files(&[(LOGIN, &technical)], Placeholders::Allowed).specs;
    assert!(specs[0].technical);
    let specs = validate_files(&[(LOGIN, VALID)], Placeholders::Allowed).specs;
    assert!(!specs[0].technical);
}

#[test]
fn format_032_rejects_other_values_of_the_scan_field() {
    let skipped = VALID.replace(
        "- Verification: test\n",
        "- Verification: test\n- Scan: skip\n",
    );
    let diagnostics = diagnostics_of_login(&skipped);
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-032"]);
    assert_eq!(diagnostics[0].line, Some(6));
    assert!(diagnostics[0].message.contains("excluded"));
}

const TECHNICAL: &str = "# Runtime\n\n## RT-001 Code MUST NOT call `std::process::exit`.\n- Status: planned\n- Verification: review\n- Kind: technical\n";

#[test]
fn format_013_rejects_technical_spec_without_rationale() {
    let diagnostics = diagnostics_of(&[("specs/shop/runtime/exit.md", TECHNICAL)]);
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-013"]);
}

#[test]
fn format_013_accepts_technical_spec_with_rationale() {
    let with_rationale = format!("{TECHNICAL}\nExit skips cleanup.\n");
    assert_eq!(
        diagnostics_of(&[("specs/shop/runtime/exit.md", &with_rationale)]),
        vec![]
    );
}

#[test]
fn format_013_accepts_business_spec_without_rationale_next_to_a_technical_one() {
    let business = TECHNICAL.replace("Kind: technical", "Kind: business");
    let without_kind = TECHNICAL.replace("- Kind: technical\n", "");
    for file in [business, without_kind] {
        assert_eq!(
            diagnostics_of(&[("specs/shop/runtime/exit.md", &file)]),
            vec![]
        );
    }
}

#[test]
fn format_035_rejects_unknown_kind() {
    let diagnostics = diagnostics_of_login(&VALID.replace(
        "- Verification: test\n",
        "- Verification: test\n- Kind: legal\n",
    ));
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-035"]);
    assert_eq!(diagnostics[0].line, Some(6));
    assert!(diagnostics[0].message.contains("technical"));
}

#[test]
fn format_019_accepts_tested_spec_without_scenario() {
    let without_scenario = VALID
        .split("### Scenario")
        .next()
        .unwrap_or_default()
        .to_string();
    assert_eq!(diagnostics_of_login(&without_scenario), vec![]);
}

#[test]
fn format_019_rejects_then_before_when() {
    let wrong_order = VALID.replace(
        "- WHEN a user",
        "- THEN the user is signed in\n- WHEN a user",
    );
    assert_eq!(
        rule_ids(&diagnostics_of_login(&wrong_order)),
        ["FORMAT-019"]
    );
}

#[test]
fn format_019_rejects_scenario_without_then() {
    let no_then = VALID.replace("- THEN the user is signed in\n", "");
    assert_eq!(rule_ids(&diagnostics_of_login(&no_then)), ["FORMAT-019"]);
}

#[test]
fn format_019_rejects_line_without_when_or_then() {
    let given = VALID.replace("- WHEN a user", "- GIVEN a user");
    let diagnostics = diagnostics_of_login(&given);
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-019", "FORMAT-019"]);
}

#[test]
fn format_019_accepts_continuation_lines() {
    let continued = VALID.replace(
        "- THEN the user is signed in\n",
        "- THEN the user is signed in\n  and sees the start page\n",
    );
    assert_eq!(diagnostics_of_login(&continued), vec![]);
}
