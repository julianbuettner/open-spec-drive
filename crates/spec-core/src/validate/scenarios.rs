//! Rules for the scenarios a spec has; it needs none (FORMAT-019).

use crate::spec_file::{Scenario, SpecFile};
use crate::{Diagnostic, rules};

pub(super) fn check(file: &SpecFile) -> Vec<Diagnostic> {
    let mut problems = Vec::new();
    for spec in &file.specs {
        for scenario in &spec.scenarios {
            problems.extend(scenario_problems(scenario));
        }
    }
    problems
        .into_iter()
        .map(|(line, message)| Diagnostic::error(rules::SCENARIOS, &file.path, Some(line), message))
        .collect()
}

/// A scenario has a title, then one or more `WHEN` lines, then one or more `THEN` lines.
fn scenario_problems(scenario: &Scenario) -> Vec<(usize, &'static str)> {
    let mut problems = Vec::new();
    if scenario.title.is_empty() {
        problems.push((
            scenario.line,
            "a scenario needs a title: `### Scenario: <title>`",
        ));
    }
    let keywords: Vec<Option<&str>> = scenario
        .steps
        .iter()
        .map(|step| step_keyword(&step.text))
        .collect();
    for (step, keyword) in scenario.steps.iter().zip(&keywords) {
        if keyword.is_none() {
            problems.push((
                step.line,
                "every scenario line must start with `WHEN` or `THEN`",
            ));
        }
    }
    if !is_when_then_order(&keywords) {
        problems.push((
            scenario.line,
            "a scenario needs `WHEN` lines followed by `THEN` lines",
        ));
    }
    problems
}

fn is_when_then_order(keywords: &[Option<&str>]) -> bool {
    let known: Vec<&str> = keywords.iter().flatten().copied().collect();
    let whens = known
        .iter()
        .take_while(|keyword| **keyword == "WHEN")
        .count();
    whens > 0 && known.len() > whens && known[whens..].iter().all(|keyword| *keyword == "THEN")
}

fn step_keyword(text: &str) -> Option<&'static str> {
    let (first, rest) = text.split_once(char::is_whitespace)?;
    let keyword = ["WHEN", "THEN"]
        .into_iter()
        .find(|keyword| *keyword == first)?;
    (!rest.trim().is_empty()).then_some(keyword)
}
