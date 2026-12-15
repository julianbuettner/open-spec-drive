//! Reads an index file, which describes its folder with a title and a description
//! (FORMAT-028).

use crate::markdown::{Block, BlockKind, parse_blocks};
use crate::spec_file::SpecFile;
use crate::{Diagnostic, SourceFile, rules};

/// The index file as a spec file without specs, so that the rules for prose apply to it.
pub(crate) fn parse_index_file(file: &SourceFile) -> SpecFile {
    let blocks = parse_blocks(&file.content);
    let problems = title_problem(&blocks)
        .into_iter()
        .chain(description_problem(&blocks))
        .chain(spec_problems(&blocks));
    SpecFile {
        path: file.path.clone(),
        specs: Vec::new(),
        other_prose: blocks.iter().flat_map(Block::all_prose).cloned().collect(),
        diagnostics: problems
            .map(|(rule, line, message)| Diagnostic::error(rule, &file.path, Some(line), message))
            .collect(),
    }
}

type Problem = (crate::Rule, usize, &'static str);

fn title_problem(blocks: &[Block]) -> Option<Problem> {
    let first = blocks.first();
    if first.is_some_and(|block| block.is_heading(1)) {
        return None;
    }
    let line = first.map_or(1, |block| block.line);
    let message = "an index file must start with a level-1 heading `# Title`";
    Some((rules::FILE_START, line, message))
}

fn description_problem(blocks: &[Block]) -> Option<Problem> {
    let described = blocks
        .iter()
        .skip(1)
        .any(|block| block.kind == BlockKind::Paragraph);
    let message = "an index file needs a description of its folder after the title";
    (!described).then_some((rules::INDEX_CONTENT, 1, message))
}

fn spec_problems(blocks: &[Block]) -> impl Iterator<Item = Problem> + '_ {
    let message = "an index file holds no specs; they belong into the other files of the folder";
    blocks
        .iter()
        .filter(|block| block.is_heading(2))
        .map(move |block| (rules::INDEX_CONTENT, block.line, message))
}
