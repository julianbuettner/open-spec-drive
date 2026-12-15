use crate::repo::{LOGIN, Repo};

#[test]
fn valid_repository_passes() {
    let run = Repo::with_login("valid", LOGIN).spec(&["validate"]);
    assert_eq!((run.code, run.stdout.as_str()), (0, ""));
    assert!(
        run.stderr.contains("1 specs in 1 files: 0 errors"),
        "{}",
        run.stderr
    );
}

#[test]
fn format_023_exits_with_error_and_reports_every_line() {
    let broken = LOGIN
        .replace("Status: implemented", "Status: done")
        .replace(
            "- Verification: test\n",
            "- Verification: test\n- Depends on: AUTH-999\n",
        );
    let run = Repo::with_login("two-errors", &broken).spec(&["validate"]);
    assert_eq!(run.code, 1);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(lines.len(), 2, "{}", run.stdout);
    assert!(
        lines[0].starts_with("specs/shop/auth/login.md:4: error:"),
        "{}",
        lines[0]
    );
    assert!(
        lines[1].starts_with("specs/shop/auth/login.md:6: error:"),
        "{}",
        lines[1]
    );
    assert!(lines[1].ends_with("[FORMAT-014]"), "{}", lines[1]);
}

#[test]
fn format_024_placeholder_fails_without_flag() {
    let run =
        Repo::with_login("placeholder-ci", &LOGIN.replace("AUTH-003", "NEW-1")).spec(&["validate"]);
    assert_eq!(run.code, 1);
    assert!(run.stdout.contains("[FORMAT-024]"), "{}", run.stdout);
}

#[test]
fn format_024_placeholder_passes_with_flag() {
    let repo = Repo::with_login("placeholder-allowed", &LOGIN.replace("AUTH-003", "NEW-1"));
    let run = repo.spec(&["validate", "--allow-placeholders"]);
    assert_eq!((run.code, run.stdout.as_str()), (0, ""));
}

#[test]
fn missing_config_is_a_usage_error() {
    let run = Repo::new("no-config").spec(&["validate"]);
    assert_eq!(run.code, 2);
    assert!(run.stderr.contains("specs/config.toml"), "{}", run.stderr);
}
