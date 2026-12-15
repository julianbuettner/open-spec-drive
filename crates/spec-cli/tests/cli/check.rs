use crate::repo::{LOGIN, Repo};

const TESTS: &str = "#[test]\nfn auth_003_locks_after_5_fails() {}\n";

#[test]
fn cover_002_searches_only_listed_code_roots() {
    let repo = Repo::with_login("code-roots", LOGIN);
    repo.write("specs/config.toml", "domains = [{ prefix = \"AUTH\", folder = \"shop/auth\" }]\ncode_roots = [{ path = \"backend\", language = \"rust\" }]\n");
    repo.write("backend/src/lib.rs", TESTS);
    repo.write(
        "tools/src/lib.rs",
        "#[test]\nfn auth_003_in_tools() {}\n#[test]\nfn auth_401_unauthorized() {}\n",
    );
    let run = repo.spec(&["tests", "AUTH-003"]);
    assert_eq!(
        run.stdout,
        "AUTH-003 After 5 failed attempts, the account MUST be locked.\nbackend/src/lib.rs:2: test auth_003_locks_after_5_fails\n"
    );
    assert_eq!(repo.spec(&["check"]).code, 0);
}

#[test]
fn cover_002_reports_missing_code_root() {
    let repo = Repo::with_login("missing-root", LOGIN);
    repo.write("specs/config.toml", "domains = [{ prefix = \"AUTH\", folder = \"shop/auth\" }]\ncode_roots = [{ path = \"backend\", language = \"rust\" }]\n");
    let run = repo.spec(&["check"]);
    assert_eq!(run.code, 1);
    assert!(
        run.stdout.contains("code root `backend` does not exist"),
        "{}",
        run.stdout
    );
}

#[test]
fn cover_005_check_fails_for_unknown_id() {
    let repo = Repo::with_login("unknown-id", LOGIN);
    repo.write(
        "src/lib.rs",
        "#[test]\nfn auth_003_locks() {}\n#[test]\nfn auth_401_unauthorized() {}\n",
    );
    let run = repo.spec(&["check"]);
    assert_eq!(run.code, 1);
    assert!(
        run.stdout.starts_with("src/lib.rs:4: error:"),
        "{}",
        run.stdout
    );
}

#[test]
fn cover_009_check_warns_and_succeeds() {
    let run = Repo::with_login("coverage-gap", LOGIN).spec(&["check"]);
    assert_eq!(run.code, 0);
    assert!(
        run.stdout.contains("warning: implemented spec `AUTH-003`"),
        "{}",
        run.stdout
    );
}

#[test]
fn check_skips_build_output_and_hidden_folders() {
    let repo = Repo::with_login("skipped", LOGIN);
    repo.write("src/lib.rs", TESTS);
    for folder in ["target/debug", ".git", "node_modules/x"] {
        repo.write(
            &format!("{folder}/lib.rs"),
            "#[test]\nfn auth_999_elsewhere() {}\n",
        );
    }
    let run = repo.spec(&["check"]);
    assert_eq!((run.code, run.stdout.as_str()), (0, ""));
}
