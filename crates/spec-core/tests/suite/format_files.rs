use crate::support::{
    AUTH_INDEX, CONFIG, INDEX, LOGIN, VALID, diagnostics_of, diagnostics_of_login, rule_ids,
    sources, sources_without_indexes, validate_files,
};
use spec_core::{Placeholders, validate};

#[test]
fn valid_file_passes() {
    assert_eq!(diagnostics_of_login(VALID), vec![]);
}

#[test]
fn format_003_rejects_file_outside_domain_folder() {
    let diagnostics = diagnostics_of(&[("specs/shop/login.md", VALID)]);
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-003"]);
    assert_eq!(diagnostics[0].file, "specs/shop/login.md");
}

#[test]
fn format_003_rejects_file_in_folder_that_only_starts_like_a_domain() {
    let diagnostics = diagnostics_of(&[("specs/shop/authors/login.md", VALID)]);
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-003"]);
}

#[test]
fn format_003_accepts_nested_subfolders() {
    let nested = "specs/shop/auth/sign-in/two-factor/codes.md";
    assert_eq!(diagnostics_of(&[(nested, VALID)]), vec![]);
}

#[test]
fn format_033_accepts_domain_folders_at_any_depth() {
    let config = "domains = [\n  { prefix = \"AUTH\", folder = \"auth\" },\n  \
                  { prefix = \"PAY\", folder = \"apps/shop/checkout\" },\n]\n";
    let files = [
        ("specs/auth/login.md", VALID),
        ("specs/apps/shop/checkout/payment.md", VALID_PAYMENT),
    ];
    let validation = validate(&sources(config, &files), Placeholders::Rejected);
    assert_eq!(validation.diagnostics, vec![]);
}

const VALID_PAYMENT: &str = "# Payment\n\n## PAY-001 The shop MUST accept card payments.\n- Status: planned\n- Verification: review\n";

#[test]
fn format_034_file_belongs_to_the_nearest_domain_folder() {
    let config = "domains = [\n  { prefix = \"PAY\", folder = \"shop\" },\n  \
                  { prefix = \"AUTH\", folder = \"shop/auth\" },\n]\n";
    let files = [(LOGIN, VALID), ("specs/shop/payment.md", VALID_PAYMENT)];
    let validation = validate(&sources(config, &files), Placeholders::Rejected);
    assert_eq!(validation.diagnostics, vec![]);
    let swapped = [(LOGIN, VALID_PAYMENT), ("specs/shop/payment.md", VALID)];
    let validation = validate(&sources(config, &swapped), Placeholders::Rejected);
    assert_eq!(
        rule_ids(&validation.diagnostics),
        ["FORMAT-007", "FORMAT-007"]
    );
}

#[test]
fn format_004_rejects_uppercase_file_name() {
    let diagnostics = diagnostics_of(&[("specs/shop/auth/Login.md", VALID)]);
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-004"]);
}

#[test]
fn format_004_rejects_underscore_in_folder_name() {
    let diagnostics = diagnostics_of(&[("specs/shop/auth/old_specs/notes.txt", "")]);
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-004"]);
    assert_eq!(diagnostics[0].file, "specs/shop/auth/old_specs");
}

#[test]
fn format_005_rejects_folder_listed_twice() {
    let config = "domains = [\n  { prefix = \"AUTH\", folder = \"shop/auth\" },\n  \
                  { prefix = \"RT\", folder = \"shop/auth\" },\n]\n";
    let validation = validate(&sources(config, &[]), Placeholders::Rejected);
    assert_eq!(rule_ids(&validation.diagnostics), ["FORMAT-005"]);
    assert_eq!(validation.diagnostics[0].line, Some(3));
}

#[test]
fn format_005_rejects_entry_with_a_kind() {
    let config =
        "domains = [\n  { prefix = \"AUTH\", kind = \"business\", folder = \"shop/auth\" },\n]\n";
    let validation = validate(&sources(config, &[(LOGIN, VALID)]), Placeholders::Rejected);
    assert_eq!(rule_ids(&validation.diagnostics), ["FORMAT-005"]);
    assert_eq!(validation.diagnostics[0].line, Some(2));
}

#[test]
fn format_005_reports_unreadable_config_with_line() {
    let config = "domains = [\n  { prefix = \"AUTH\" },\n]\n";
    let validation = validate(&sources(config, &[(LOGIN, VALID)]), Placeholders::Rejected);
    assert_eq!(rule_ids(&validation.diagnostics), ["FORMAT-005"]);
    assert_eq!(validation.diagnostics[0].line, Some(2));
}

#[test]
fn format_006_rejects_duplicate_prefix() {
    let config = format!(
        "{}\n",
        CONFIG.replace("prefix = \"RT\"", "prefix = \"AUTH\"")
    );
    let validation = validate(&sources(&config, &[(LOGIN, VALID)]), Placeholders::Rejected);
    assert_eq!(rule_ids(&validation.diagnostics), ["FORMAT-006"]);
    assert_eq!(validation.diagnostics[0].line, Some(4));
}

#[test]
fn format_006_rejects_prefix_with_digit_or_wrong_length() {
    let config = "domains = [\n  { prefix = \"A1\", folder = \"shop/auth\" },\n  { prefix = \"RUNTIMEXX\", folder = \"shop/runtime\" },\n]\n";
    let validation = validate(&sources(config, &[]), Placeholders::Rejected);
    assert_eq!(
        rule_ids(&validation.diagnostics),
        ["FORMAT-006", "FORMAT-006"]
    );
}

#[test]
fn format_010_rejects_missing_title() {
    let without_title = VALID.replace("# Login\n\n", "");
    let diagnostics = diagnostics_of_login(&without_title);
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-010"]);
    assert_eq!(diagnostics[0].line, Some(1));
}

#[test]
fn format_010_rejects_empty_file() {
    assert_eq!(rule_ids(&diagnostics_of_login("")), ["FORMAT-010"]);
}

#[test]
fn format_027_rejects_folder_without_index() {
    let codes = "specs/shop/auth/sign-in/codes.md";
    let files = [
        ("specs/index.md", INDEX),
        ("specs/shop/index.md", INDEX),
        (AUTH_INDEX, INDEX),
        (codes, VALID),
    ];
    let validation = validate(
        &sources_without_indexes(CONFIG, &files),
        Placeholders::Rejected,
    );
    assert_eq!(rule_ids(&validation.diagnostics), ["FORMAT-027"]);
    assert_eq!(validation.diagnostics[0].file, "specs/shop/auth/sign-in");
}

#[test]
fn format_027_rejects_specs_folder_without_index() {
    let validation = validate(
        &sources_without_indexes(CONFIG, &[]),
        Placeholders::Rejected,
    );
    assert_eq!(rule_ids(&validation.diagnostics), ["FORMAT-027"]);
    assert_eq!(validation.diagnostics[0].file, "specs");
}

#[test]
fn format_027_accepts_index_files_above_the_domains() {
    assert_eq!(diagnostics_of(&[(LOGIN, VALID)]), vec![]);
}

#[test]
fn format_028_rejects_spec_in_index_file() {
    let index = "# Sign-in\n\nHow users sign in.\n\n## AUTH-001 Users sign in with a password\n";
    let validation = validate_files(&[(AUTH_INDEX, index)], Placeholders::Rejected);
    assert_eq!(rule_ids(&validation.diagnostics), ["FORMAT-028"]);
    assert_eq!(validation.diagnostics[0].line, Some(5));
    assert_eq!(validation.specs, vec![]);
}

#[test]
fn format_028_rejects_index_without_description() {
    let diagnostics = diagnostics_of(&[(AUTH_INDEX, "# Sign-in\n")]);
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-028"]);
}

#[test]
fn format_028_accepts_description_with_lists_and_subheadings() {
    let index = "# Sign-in\n\nHow users sign in.\n\n### Passwords\n\n- long\n- secret\n";
    assert_eq!(diagnostics_of(&[(AUTH_INDEX, index)]), vec![]);
}

#[test]
fn format_010_rejects_index_without_title() {
    let diagnostics = diagnostics_of(&[(AUTH_INDEX, "How users sign in.\n")]);
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-010", "FORMAT-028"]);
}

#[test]
fn format_029_rejects_text_between_title_and_first_spec() {
    let explained = VALID.replace("# Login\n", "# Login\n\nHow users sign in.\n\nAnd out.\n");
    let diagnostics = diagnostics_of_login(&explained);
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-029"]);
    assert_eq!(diagnostics[0].line, Some(3));
}

#[test]
fn format_029_accepts_file_with_title_only() {
    assert_eq!(diagnostics_of_login("# Login\n"), vec![]);
}

#[test]
fn format_030_rejects_file_and_folder_of_the_same_name() {
    let diagnostics = diagnostics_of(&[
        (LOGIN, VALID),
        ("specs/shop/auth/login/codes.md", "# Codes\n"),
    ]);
    assert_eq!(rule_ids(&diagnostics), ["FORMAT-030"]);
    assert_eq!(diagnostics[0].file, "specs/shop/auth/login");
}
