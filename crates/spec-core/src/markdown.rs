//! Turns Markdown into a flat list of top-level blocks with their text.
//!
//! Fenced and indented code blocks keep no text, and code spans count as text but not as
//! prose, so keywords and placeholders in code are ignored (FORMAT-018).

use std::ops::Range;

use pulldown_cmark::{Event, Options, Parser, Tag};

use crate::lines::LineIndex;

/// Replaces a code span in prose, so the words around it stay apart.
const CODE_SPAN: char = '\u{FFFC}';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BlockKind {
    Heading(u8),
    Paragraph,
    List,
    Code,
    Other,
}

/// Text outside code, with the line of every byte.
#[derive(Debug, Clone, Default)]
pub(crate) struct Prose {
    pub(crate) text: String,
    lines: Vec<usize>,
}

/// The text of a block or list item: `text` includes code spans, `prose` does not.
#[derive(Debug, Clone, Default)]
pub(crate) struct Inline {
    pub(crate) text: String,
    pub(crate) prose: Prose,
}

#[derive(Debug, Clone)]
pub(crate) struct Item {
    pub(crate) line: usize,
    pub(crate) inline: Inline,
}

#[derive(Debug, Clone)]
pub(crate) struct Block {
    pub(crate) kind: BlockKind,
    pub(crate) line: usize,
    pub(crate) inline: Inline,
    pub(crate) items: Vec<Item>,
}

impl Prose {
    fn push(&mut self, ch: char, line: usize) {
        self.text.push(ch);
        self.lines.resize(self.text.len(), line);
    }

    pub(crate) fn line_at(&self, offset: usize) -> usize {
        self.lines.get(offset).copied().unwrap_or_default()
    }
}

impl Inline {
    fn push_text(&mut self, text: &str, lines: &LineIndex, range: Range<usize>) {
        self.text.push_str(text);
        let exact = range.len() == text.len();
        for (index, ch) in text.char_indices() {
            let offset = if exact {
                range.start + index
            } else {
                range.start
            };
            self.prose.push(ch, lines.line(offset));
        }
    }

    fn push_code(&mut self, code: &str, line: usize) {
        self.text.push_str(code);
        self.prose.push(CODE_SPAN, line);
    }

    fn push_space(&mut self, line: usize) {
        self.text.push(' ');
        self.prose.push(' ', line);
    }

    pub(crate) fn trimmed(&self) -> &str {
        self.text.trim()
    }
}

impl Block {
    /// The prose of the block and all its items.
    pub(crate) fn all_prose(&self) -> Vec<&Prose> {
        std::iter::once(&self.inline.prose)
            .chain(self.items.iter().map(|item| &item.inline.prose))
            .collect()
    }

    pub(crate) fn is_heading(&self, level: u8) -> bool {
        self.kind == BlockKind::Heading(level)
    }
}

pub(crate) fn parse_blocks(source: &str) -> Vec<Block> {
    let lines = LineIndex::new(source);
    let mut builder = BlockBuilder {
        lines: &lines,
        blocks: Vec::new(),
        depth: 0,
        in_code_block: false,
    };
    for (event, range) in Parser::new_ext(source, Options::ENABLE_TABLES).into_offset_iter() {
        builder.push(event, range);
    }
    builder.blocks
}

struct BlockBuilder<'a> {
    lines: &'a LineIndex,
    blocks: Vec<Block>,
    depth: usize,
    in_code_block: bool,
}

impl BlockBuilder<'_> {
    fn push(&mut self, event: Event<'_>, range: Range<usize>) {
        let line = self.lines.line(range.start);
        match event {
            Event::Start(tag) => self.start(&tag, line),
            Event::End(_) => self.end(),
            Event::Text(text) if !self.in_code_block => {
                let lines = self.lines;
                self.current_inline_do(|inline| inline.push_text(&text, lines, range));
            }
            Event::Code(code) => self.current_inline_do(|inline| inline.push_code(&code, line)),
            Event::SoftBreak | Event::HardBreak => self.current_inline_do(|i| i.push_space(line)),
            Event::Rule if self.depth == 0 => self.open(BlockKind::Other, line),
            _ => {}
        }
    }

    fn start(&mut self, tag: &Tag<'_>, line: usize) {
        if self.depth == 0 {
            self.open(kind_of(tag), line);
        } else if self.depth == 1 && matches!(tag, Tag::Item) {
            self.open_item(line);
        } else {
            self.current_inline_do(|inline| inline.push_space(line));
        }
        self.in_code_block = matches!(tag, Tag::CodeBlock(_));
        self.depth += 1;
    }

    fn end(&mut self) {
        self.depth = self.depth.saturating_sub(1);
        self.in_code_block = false;
    }

    fn open(&mut self, kind: BlockKind, line: usize) {
        self.blocks.push(Block {
            kind,
            line,
            inline: Inline::default(),
            items: Vec::new(),
        });
    }

    fn open_item(&mut self, line: usize) {
        if let Some(block) = self.blocks.last_mut() {
            let inline = Inline::default();
            block.items.push(Item { line, inline });
        }
    }

    /// The inline text that events currently append to: the open list item, or the block.
    fn current_inline(&mut self) -> Option<&mut Inline> {
        let block = self.blocks.last_mut()?;
        match block.items.last_mut() {
            Some(item) => Some(&mut item.inline),
            None => Some(&mut block.inline),
        }
    }

    fn current_inline_do(&mut self, action: impl FnOnce(&mut Inline)) {
        if let Some(inline) = self.current_inline() {
            action(inline);
        }
    }
}

fn kind_of(tag: &Tag<'_>) -> BlockKind {
    match tag {
        Tag::Heading { level, .. } => BlockKind::Heading(*level as u8),
        Tag::Paragraph => BlockKind::Paragraph,
        Tag::List(_) => BlockKind::List,
        Tag::CodeBlock(_) => BlockKind::Code,
        _ => BlockKind::Other,
    }
}
