/// A spec as a program that reads specs sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spec {
    pub id: String,
    /// The heading after the ID, as Markdown: what the spec demands.
    pub statement: String,
    pub file: String,
    pub line: usize,
    /// `None` if the field is missing or has an unknown value.
    pub status: Option<Status>,
    pub verification: Option<Verification>,
    /// Whether the field `Scan: excluded` takes the spec out of the spec scan
    /// (FORMAT-032).
    pub scan_excluded: bool,
    /// Whether the field `Kind: technical` makes it a technical spec; without it, or
    /// with `Kind: business`, it is a business spec.
    pub technical: bool,
    /// The paragraphs between the fields and the scenarios, as Markdown, if the spec
    /// has any: why it exists, or the context it needs.
    pub rationale: Option<String>,
    /// The block's Markdown, from its heading to the next spec heading.
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Context that shapes the design, not to be implemented now.
    Planned,
    /// To be implemented: a work order.
    Open,
    /// The code fulfils it.
    Implemented,
    Removed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verification {
    Test,
    Lint,
    Review,
}

impl Status {
    /// The value as written in the `Status` field.
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Planned => "planned",
            Status::Open => "open",
            Status::Implemented => "implemented",
            Status::Removed => "removed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "planned" => Some(Status::Planned),
            "open" => Some(Status::Open),
            "implemented" => Some(Status::Implemented),
            "removed" => Some(Status::Removed),
            _ => None,
        }
    }
}

impl Verification {
    /// The value as written in the `Verification` field.
    pub fn as_str(self) -> &'static str {
        match self {
            Verification::Test => "test",
            Verification::Lint => "lint",
            Verification::Review => "review",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "test" => Some(Verification::Test),
            "lint" => Some(Verification::Lint),
            "review" => Some(Verification::Review),
            _ => None,
        }
    }
}
