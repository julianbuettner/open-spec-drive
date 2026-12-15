//! The findings as lines of text for the command line (FORMAT-037).

use std::collections::HashMap;

use crate::Diagnostic;

/// A problem that occurs more often than this is printed once.
const REPEATS_SHOWN: usize = 3;

/// One line per finding, in the given order; findings with the same problem that occur
/// more than three times become one line with the problem, followed by a line per file
/// with all its lines.
pub fn report_lines(diagnostics: &[Diagnostic]) -> Vec<String> {
    let mut places: HashMap<String, Vec<&Diagnostic>> = HashMap::new();
    for diagnostic in diagnostics {
        places
            .entry(diagnostic.problem())
            .or_default()
            .push(diagnostic);
    }
    let mut lines = Vec::new();
    for diagnostic in diagnostics {
        let problem = diagnostic.problem();
        match places.get(&problem) {
            Some(same) if same.len() > REPEATS_SHOWN => {
                lines.push(format!("{problem}, {} times:", same.len()));
                lines.extend(lines_per_file(same));
                // Later findings with this problem are in the group already.
                places.remove(&problem);
            }
            Some(_) => lines.push(diagnostic.to_string()),
            None => {}
        }
    }
    lines
}

/// Such as `  specs/shop/auth/login.md: 4, 10`, a line per file in the given order.
fn lines_per_file(diagnostics: &[&Diagnostic]) -> Vec<String> {
    let mut files: Vec<(&str, Vec<String>)> = Vec::new();
    for diagnostic in diagnostics {
        let line = diagnostic.line.map(|line| line.to_string());
        match files.last_mut() {
            Some((file, lines)) if *file == diagnostic.file => lines.extend(line),
            _ => files.push((&diagnostic.file, line.into_iter().collect())),
        }
    }
    files
        .into_iter()
        .map(|(file, lines)| match lines.is_empty() {
            true => format!("  {file}"),
            false => format!("  {file}: {}", lines.join(", ")),
        })
        .collect()
}
