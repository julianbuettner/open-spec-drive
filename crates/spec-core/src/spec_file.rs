//! Reads the structure of a spec file: its title and its spec blocks (FORMAT-010,
//! FORMAT-011).

use crate::markdown::{Block, BlockKind, Inline, Item, Prose, parse_blocks};
use crate::{Diagnostic, Rule, SourceFile, Status, Verification, rules};

pub(crate) struct SpecFile {
    pub(crate) path: String,
    pub(crate) specs: Vec<SpecBlock>,
    /// All prose outside the spec headings: title, fields, rationales, scenarios and
    /// misplaced blocks.
    pub(crate) other_prose: Vec<Prose>,
    pub(crate) diagnostics: Vec<Diagnostic>,
}

pub(crate) struct SpecBlock {
    /// The first word of the heading; a valid one is the spec's ID.
    pub(crate) id: String,
    /// The heading after the ID; empty if the heading has none.
    pub(crate) statement: String,
    /// The whole heading, ID and statement, whose prose may hold requirement keywords.
    pub(crate) heading: Inline,
    pub(crate) line: usize,
    pub(crate) fields: Vec<Field>,
    /// The line of the rationale's first paragraph, if the spec has a rationale.
    pub(crate) rationale_line: Option<usize>,
    pub(crate) scenarios: Vec<Scenario>,
}

pub(crate) struct Field {
    pub(crate) name: String,
    pub(crate) value: String,
    pub(crate) line: usize,
}

pub(crate) struct Scenario {
    pub(crate) title: String,
    pub(crate) line: usize,
    pub(crate) steps: Vec<Step>,
}

pub(crate) struct Step {
    pub(crate) text: String,
    pub(crate) line: usize,
}

/// What the parser expects next inside a spec block.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Expect {
    /// Between the title and the first spec, where nothing belongs.
    Intro,
    Fields,
    Rationale,
    Scenario,
    Steps,
}

const SCENARIO_PREFIX: &str = "Scenario:";
/// The only value of the field `Scan` (FORMAT-032).
pub(crate) const SCAN_EXCLUDED: &str = "excluded";
pub(crate) const KIND_TECHNICAL: &str = "technical";

pub(crate) fn parse_spec_file(file: &SourceFile) -> SpecFile {
    let blocks = parse_blocks(&file.content);
    let mut parser = Parser {
        file: SpecFile {
            path: file.path.clone(),
            specs: Vec::new(),
            other_prose: Vec::new(),
            diagnostics: Vec::new(),
        },
        expect: Expect::Intro,
        intro_reported: false,
    };
    parser.check_title(blocks.first());
    for block in &blocks {
        parser.block(block);
    }
    parser.finish_spec();
    parser.file
}

struct Parser {
    file: SpecFile,
    expect: Expect,
    /// Whether text before the first spec was reported already; once per file is enough.
    intro_reported: bool,
}

impl Parser {
    fn check_title(&mut self, first: Option<&Block>) {
        if first.is_some_and(|block| block.is_heading(1)) {
            return;
        }
        let line = first.map_or(1, |block| block.line);
        self.error(
            rules::FILE_START,
            line,
            "a spec file must start with a level-1 heading `# Title`",
        );
    }

    fn block(&mut self, block: &Block) {
        if block.is_heading(2) {
            self.finish_spec();
            self.start_spec(block);
            return;
        }
        match self.expect {
            Expect::Intro => self.intro(block),
            Expect::Fields => self.fields(block),
            Expect::Rationale => self.rationale(block),
            Expect::Scenario => self.scenario(block),
            Expect::Steps => self.steps(block),
        }
    }

    /// Only the title comes before the first spec (FORMAT-029).
    fn intro(&mut self, block: &Block) {
        self.keep_prose(block);
        let is_title = block.is_heading(1) && self.file.other_prose.len() == 1;
        if is_title || self.intro_reported {
            return;
        }
        self.intro_reported = true;
        let message = "a spec file holds only its title and specs; \
                       explanatory text belongs into the `index.md` of its folder";
        self.error(rules::ONLY_SPECS, block.line, message);
    }

    /// The heading is the spec's ID and its statement.
    fn start_spec(&mut self, heading: &Block) {
        let text = heading.inline.trimmed();
        let (id, statement) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
        if statement.trim().is_empty() {
            self.error(
                rules::BLOCK_STRUCTURE,
                heading.line,
                "a spec heading must be `## <ID> <statement>`",
            );
        }
        self.file.specs.push(SpecBlock {
            id: id.to_string(),
            statement: statement.trim().to_string(),
            heading: heading.inline.clone(),
            line: heading.line,
            fields: Vec::new(),
            rationale_line: None,
            scenarios: Vec::new(),
        });
        self.expect = Expect::Fields;
    }

    fn fields(&mut self, block: &Block) {
        self.expect = Expect::Rationale;
        if block.kind != BlockKind::List {
            self.report_missing_fields();
            self.rationale(block);
            return;
        }
        self.keep_prose(block);
        let fields: Vec<Field> = block
            .items
            .iter()
            .filter_map(|item| self.field(item))
            .collect();
        if let Some(spec) = self.file.specs.last_mut() {
            spec.fields = fields;
        }
    }

    fn field(&mut self, item: &Item) -> Option<Field> {
        let Some((name, value)) = item.inline.trimmed().split_once(':') else {
            self.error(
                rules::BLOCK_STRUCTURE,
                item.line,
                "a field must be written as `Name: value`",
            );
            return None;
        };
        Some(Field {
            name: name.trim().to_string(),
            value: value.trim().to_string(),
            line: item.line,
        })
    }

    /// The paragraphs after the fields are the rationale; the first other block ends it.
    fn rationale(&mut self, block: &Block) {
        if block.kind != BlockKind::Paragraph {
            self.expect = Expect::Scenario;
            self.scenario(block);
            return;
        }
        self.keep_prose(block);
        if let Some(spec) = self.file.specs.last_mut() {
            spec.rationale_line.get_or_insert(block.line);
        }
    }

    fn scenario(&mut self, block: &Block) {
        self.keep_prose(block);
        let text = block.inline.trimmed();
        let Some(title) = text
            .strip_prefix(SCENARIO_PREFIX)
            .filter(|_| block.is_heading(3))
        else {
            let message = "a spec block continues only with scenarios `### Scenario: <title>`";
            self.error(rules::BLOCK_STRUCTURE, block.line, message);
            return;
        };
        let scenario = Scenario {
            title: title.trim().to_string(),
            line: block.line,
            steps: Vec::new(),
        };
        if let Some(spec) = self.file.specs.last_mut() {
            spec.scenarios.push(scenario);
        }
        self.expect = Expect::Steps;
    }

    fn steps(&mut self, block: &Block) {
        self.expect = Expect::Scenario;
        if block.kind != BlockKind::List {
            self.scenario(block);
            return;
        }
        self.keep_prose(block);
        let steps = block.items.iter().map(|item| Step {
            text: item.inline.trimmed().to_string(),
            line: item.line,
        });
        if let Some(scenario) = self
            .file
            .specs
            .last_mut()
            .and_then(|spec| spec.scenarios.last_mut())
        {
            scenario.steps.extend(steps);
        }
    }

    /// Reports what the last spec block is still missing when it ends.
    fn finish_spec(&mut self) {
        if self.expect == Expect::Fields {
            self.report_missing_fields();
        }
    }

    fn report_missing_fields(&mut self) {
        let line = self.current_line();
        self.error(
            rules::BLOCK_STRUCTURE,
            line,
            "the heading must be followed by the fields as a list",
        );
    }

    fn keep_prose(&mut self, block: &Block) {
        let prose = block.all_prose().into_iter().cloned();
        self.file.other_prose.extend(prose);
    }

    fn current_line(&self) -> usize {
        self.file.specs.last().map_or(1, |spec| spec.line)
    }

    fn error(&mut self, rule: Rule, line: usize, message: &str) {
        let diagnostic = Diagnostic::error(rule, &self.file.path, Some(line), message);
        self.file.diagnostics.push(diagnostic);
    }
}

impl SpecBlock {
    pub(crate) fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|field| field.name == name)
    }

    pub(crate) fn status(&self) -> Option<Status> {
        self.field("Status")
            .and_then(|field| Status::parse(&field.value))
    }

    pub(crate) fn verification(&self) -> Option<Verification> {
        self.field("Verification")
            .and_then(|field| Verification::parse(&field.value))
    }

    /// Whether the field `Scan` excludes the spec from the spec scan.
    pub(crate) fn scan_excluded(&self) -> bool {
        self.field("Scan")
            .is_some_and(|field| field.value == SCAN_EXCLUDED)
    }

    pub(crate) fn has_rationale(&self) -> bool {
        self.rationale_line.is_some()
    }

    /// Whether the field `Kind` makes the spec a technical one.
    pub(crate) fn is_technical(&self) -> bool {
        self.field("Kind")
            .is_some_and(|field| field.value == KIND_TECHNICAL)
    }

    /// The IDs in a reference field, `Depends on` or `Replaces`.
    pub(crate) fn references(&self, name: &str) -> Option<(usize, Vec<&str>)> {
        let field = self.field(name)?;
        Some((field.line, field.value.split(',').map(str::trim).collect()))
    }
}
