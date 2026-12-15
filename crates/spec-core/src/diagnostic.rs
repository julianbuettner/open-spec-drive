use std::fmt;

/// A spec that defines a rule of the validator or the coverage check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rule {
    pub id: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
}

/// One finding of the validator or the coverage check, with its location and the rule
/// it violates (FORMAT-023).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Diagnostic {
    pub file: String,
    /// `None` when the finding concerns the file or folder as a whole.
    pub line: Option<usize>,
    pub severity: Severity,
    pub rule: Rule,
    pub message: String,
    /// The ID of the spec the finding is in, if it is inside a spec block
    /// (FORMAT-036). Boxed to keep the finding small as the error of a `Result`.
    pub spec: Option<Box<str>>,
}

impl Diagnostic {
    pub fn error(rule: Rule, file: &str, line: Option<usize>, message: impl Into<String>) -> Self {
        Self::new(Severity::Error, rule, file, line, message.into())
    }

    pub fn warning(
        rule: Rule,
        file: &str,
        line: Option<usize>,
        message: impl Into<String>,
    ) -> Self {
        Self::new(Severity::Warning, rule, file, line, message.into())
    }

    fn new(
        severity: Severity,
        rule: Rule,
        file: &str,
        line: Option<usize>,
        message: String,
    ) -> Self {
        Self {
            file: file.to_string(),
            line,
            severity,
            rule,
            message,
            spec: None,
        }
    }

    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }
}

impl Diagnostic {
    fn severity_name(&self) -> &'static str {
        match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }

    /// Severity, message and rule, without the place: what findings of the same kind
    /// share.
    pub fn problem(&self) -> String {
        format!("{}: {}", self.severity_name(), self.message_and_rule())
    }

    fn message_and_rule(&self) -> String {
        format!("{} [{}]", self.message, self.rule.id)
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "{}:{line}: ", self.file)?,
            None => write!(f, "{}: ", self.file)?,
        }
        write!(f, "{}: ", self.severity_name())?;
        if let Some(spec) = &self.spec {
            write!(f, "in {spec}: ")?;
        }
        write!(f, "{}", self.message_and_rule())
    }
}
