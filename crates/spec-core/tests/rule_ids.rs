//! The rules name their specs by ID; every ID must be a spec of this repository.

// Tests may panic (BUILD-003).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::Path;

fn spec_text(folder: &Path, text: &mut String) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            spec_text(&path, text);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            text.push_str(&fs::read_to_string(&path).unwrap());
        }
    }
}

#[test]
fn rule_ids_name_specs() {
    let mut text = String::new();
    spec_text(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs"),
        &mut text,
    );
    for rule in spec_core::rules::ALL {
        let heading = format!("\n## {} ", rule.id);
        assert!(text.contains(&heading), "no spec heading `## {}`", rule.id);
    }
}
