//! Tests of the validator and the coverage mapping, named after the specs they verify.

// Tests may panic (BUILD-003).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod coverage;
mod file_list;
mod format_blocks;
mod format_files;
mod format_ids;
mod format_keywords;
mod format_reports;
mod support;
