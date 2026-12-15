# Checks

## BUILD-010 CI MUST run `spec validate` and `spec check` on this repository.
- Status: implemented
- Verification: review
- Kind: technical

The repository uses the method it offers, which proves that the validator and the mapping work.

## BUILD-011 CI MUST fail on `cargo fmt --check` and on `cargo clippy --all-targets -- -D warnings`.
- Status: implemented
- Verification: review
- Kind: technical

Uniform code, and warnings never pile up.
