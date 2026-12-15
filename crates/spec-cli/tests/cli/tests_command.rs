use crate::repo::{LOGIN, Repo};

#[test]
fn cover_013_lists_tests_with_file_and_line() {
    let repo = Repo::with_login("list-tests", LOGIN);
    repo.write("src/lockout.rs", "#[cfg(test)]\nmod tests {\n    #[test]\n    fn auth_003_locks_after_5_fails() {}\n\n    #[tokio::test]\n    async fn auth_003_unlocks_after_30_minutes() {}\n}\n");
    repo.write("clippy.toml", "disallowed-methods = [{ path = \"std::process::exit\", reason = \"AUTH-003: example\" }]\n");
    let run = repo.spec(&["tests", "auth-003"]);
    assert_eq!(run.code, 0);
    assert_eq!(
        run.stdout,
        "AUTH-003 After 5 failed attempts, the account MUST be locked.\n\
         src/lockout.rs:4: test auth_003_locks_after_5_fails\n\
         src/lockout.rs:7: test auth_003_unlocks_after_30_minutes\n\
         clippy.toml:1: lint disallowed-methods `std::process::exit`\n"
    );
}

#[test]
fn unknown_spec_is_a_usage_error() {
    let run = Repo::with_login("unknown-spec", LOGIN).spec(&["tests", "AUTH-004"]);
    assert_eq!(run.code, 2);
    assert!(run.stderr.contains("AUTH-004"), "{}", run.stderr);
}
