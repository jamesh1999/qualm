use std::path::Path;

use schemars::{JsonSchema, schema_for};
use serde::Deserialize;
use tokio::fs;

use crate::llm::Client;
use crate::rules::Rule;

#[derive(Debug)]
pub struct Prompts {
    /// The system prompt giving the language model its role.
    pub system: String,
    /// The completion prompt template, with `{file}`, `{rule_name}` and
    /// `{rule_prompt}` placeholders.
    pub completion: String,
}

/// Loads the `system.md` and `completion.md` prompt files from `dir`.
pub async fn load_prompts(dir: &Path) -> Result<Prompts, Box<dyn std::error::Error + Send + Sync>> {
    Ok(Prompts {
        system: read_prompt(&dir.join("system.md")).await?,
        completion: read_prompt(&dir.join("completion.md")).await?,
    })
}

/// Reads a prompt file and trims the whitespace surrounding its content.
async fn read_prompt(path: &Path) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    Ok(fs::read_to_string(path).await?.trim().to_string())
}

/// A violation of a rule reported by the language model.
///
/// The `reason` precedes the `violation` flag so the model must justify
/// itself before reaching its verdict.
#[derive(Debug, PartialEq, Deserialize, JsonSchema)]
pub struct Violation {
    pub line: usize,
    pub reason: String,
    pub violation: bool,
}

/// The schema the language model must return its violations in.
pub fn violation_schema() -> schemars::Schema {
    schema_for!(Vec<Violation>)
}

/// Checks the `content` of a file against `rule`, returning the violations
/// the model reports.
pub async fn lint(
    client: &Client,
    rule: &Rule,
    content: &str,
    prompts: &Prompts,
) -> Result<Vec<Violation>, Box<dyn std::error::Error + Send + Sync>> {
    let response = client
        .complete(
            &prompts.system,
            &prompt(&prompts.completion, content, rule),
            Some(violation_schema()),
        )
        .await?;

    Ok(parse_violations(&response)?)
}

/// Builds the completion prompt by filling the `template` with the
/// line-numbered `content` and the details of the `rule`.
pub fn prompt(template: &str, content: &str, rule: &Rule) -> String {
    template
        .replace("{file}", &number_lines(content))
        .replace("{rule_name}", &rule.name)
        .replace("{rule_prompt}", &rule.prompt)
}

/// Adds a one-based line number to each line of `content`.
fn number_lines(content: &str) -> String {
    content
        .lines()
        .enumerate()
        .map(|(index, line)| format!("{:>4}: {}", index + 1, line))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Parses the `response` of a completion into a list of [`Violation`]s.
///
/// The model may wrap the array in prose or code fences, so when the text
/// does not parse directly the outermost array is recovered from it.
pub fn parse_violations(response: &str) -> Result<Vec<Violation>, serde_json::Error> {
    let text = response.trim();

    serde_json::from_str::<Vec<Violation>>(text).or_else(|error| {
        let start = text.find('[');
        let end = text.rfind(']').map(|end| end + 1);
        match (start, end) {
            (Some(start), Some(end)) if end > start => serde_json::from_str(&text[start..end]),
            _ => Err(error),
        }
    })
}
