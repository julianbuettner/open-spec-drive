//! Tests of the `spec` command against small repositories on disk.

// Tests may panic (BUILD-003).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod check;
mod repo;
mod tests_command;
mod validate;
