//! Finds requirement keywords, their synonyms and placeholders in prose.

use crate::markdown::Prose;

/// A word or phrase found in prose, with its line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Found {
    pub(crate) text: String,
    pub(crate) line: usize,
}

const SYNONYMS: [&str; 4] = ["SHALL", "REQUIRED", "RECOMMENDED", "OPTIONAL"];
const OPEN_MARKER: &str = "[OPEN:";

struct Word<'a> {
    text: &'a str,
    start: usize,
    end: usize,
}

/// Requirement keywords from RFC 2119 in uppercase; `MUST NOT` and
/// `SHOULD NOT` count as one keyword each.
pub(crate) fn keywords(prose: &Prose) -> Vec<Found> {
    let words = words(&prose.text);
    let mut found = Vec::new();
    let mut index = 0;
    while let Some(word) = words.get(index) {
        let negated =
            matches!(word.text, "MUST" | "SHOULD") && is_followed_by_not(prose, &words, index);
        if negated {
            found.push(found_at(prose, word, &format!("{} NOT", word.text)));
            index += 1;
        } else if matches!(word.text, "MUST" | "SHOULD" | "MAY") {
            found.push(found_at(prose, word, word.text));
        }
        index += 1;
    }
    found
}

/// Uppercase synonyms of the requirement keywords (FORMAT-017).
pub(crate) fn synonyms(prose: &Prose) -> Vec<Found> {
    words(&prose.text)
        .iter()
        .filter(|word| SYNONYMS.contains(&word.text))
        .map(|word| found_at(prose, word, word.text))
        .collect()
}

/// Placeholder IDs `NEW-<n>` and `[OPEN: …]` markers.
pub(crate) fn placeholders(prose: &Prose) -> Vec<Found> {
    let mut found = placeholder_ids(prose);
    found.extend(open_markers(prose));
    found
}

/// `[OPEN: …]` markers only.
pub(crate) fn open_markers(prose: &Prose) -> Vec<Found> {
    prose
        .text
        .match_indices(OPEN_MARKER)
        .map(|(offset, _)| Found {
            text: "[OPEN: …]".to_string(),
            line: prose.line_at(offset),
        })
        .collect()
}

fn placeholder_ids(prose: &Prose) -> Vec<Found> {
    let words = words(&prose.text);
    words
        .windows(2)
        .filter(|pair| is_placeholder(&prose.text, &pair[0], &pair[1]))
        .map(|pair| {
            let text = &prose.text[pair[0].start..pair[1].end];
            Found {
                text: text.to_string(),
                line: prose.line_at(pair[0].start),
            }
        })
        .collect()
}

/// Whether two adjacent words read `NEW-<n>`.
fn is_placeholder(text: &str, first: &Word<'_>, second: &Word<'_>) -> bool {
    first.text == "NEW"
        && &text[first.end..second.start] == "-"
        && second.text.chars().all(|ch| ch.is_ascii_digit())
}

/// Whether the ID is a placeholder `NEW-<n>` (FORMAT-024), which whoever adds the spec
/// replaces with a real ID.
pub fn is_placeholder_id(id: &str) -> bool {
    id.strip_prefix("NEW-")
        .is_some_and(|number| !number.is_empty() && number.chars().all(|ch| ch.is_ascii_digit()))
}

fn is_followed_by_not(prose: &Prose, words: &[Word<'_>], index: usize) -> bool {
    match (words.get(index), words.get(index + 1)) {
        (Some(word), Some(next)) => {
            next.text == "NOT"
                && prose.text[word.end..next.start]
                    .chars()
                    .all(char::is_whitespace)
        }
        _ => false,
    }
}

fn found_at(prose: &Prose, word: &Word<'_>, text: &str) -> Found {
    Found {
        text: text.to_string(),
        line: prose.line_at(word.start),
    }
}

/// Maximal runs of alphanumeric characters.
fn words(text: &str) -> Vec<Word<'_>> {
    let mut words = Vec::new();
    let mut start = None;
    for (index, ch) in text
        .char_indices()
        .chain(std::iter::once((text.len(), ' ')))
    {
        match (start, ch.is_alphanumeric()) {
            (None, true) => start = Some(index),
            (Some(from), false) => {
                words.push(Word {
                    text: &text[from..index],
                    start: from,
                    end: index,
                });
                start = None;
            }
            _ => {}
        }
    }
    words
}
