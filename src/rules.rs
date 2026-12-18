use std::path::{Path, PathBuf};

use gray_matter::Matter;
use gray_matter::engine::YAML;
use serde::Deserialize;
use tokio::fs;

/// A lint rule described by a Markdown file with YAML front matter.
#[derive(Debug, PartialEq)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub paths: Vec<String>,
    pub enabled: bool,
    pub examples: Option<Vec<Example>>,
    pub prompt: String,
}

/// A positive or negative example showing how a rule applies.
#[derive(Debug, PartialEq, Deserialize)]
pub struct Example {
    pub name: String,
    pub violation: bool,
    pub input: String,
}

/// The front matter of a rule file, before defaults and the `id` fallback are applied.
#[derive(Deserialize)]
struct RawRule {
    #[serde(default)]
    id: Option<String>,
    name: String,
    #[serde(default)]
    description: Option<String>,
    paths: Vec<String>,
    #[serde(default = "default_enabled")]
    enabled: bool,
    #[serde(default)]
    examples: Option<Vec<Example>>,
}

fn default_enabled() -> bool {
    true
}

/// Recursively loads every Markdown rule file under `dir`.
///
/// Files which cannot be parsed are skipped and a warning is logged.
pub async fn load_rules(dir: &Path) -> Vec<Rule> {
    match fs::metadata(dir).await {
        Ok(metadata) if metadata.is_dir() => {}
        _ => {
            log::warn!("Rules directory not found: {}", dir.display());
            return Vec::new();
        }
    }

    let mut rules = Vec::new();
    for path in collect_markdown_files(dir).await {
        match parse_rule_file(&path).await {
            Ok(rule) => rules.push(rule),
            Err(err) => {
                log::warn!("Could not parse rule file {}: {err}", path.display());
            }
        }
    }

    rules.sort_by(|a, b| a.id.cmp(&b.id));
    rules
}

/// Recursively collects the paths of every Markdown file under `dir`.
async fn collect_markdown_files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];

    while let Some(dir) = stack.pop() {
        let mut entries = match fs::read_dir(&dir).await {
            Ok(entries) => entries,
            Err(err) => {
                log::warn!(
                    "Failed to search for rule files in {}: {err}",
                    dir.display()
                );
                continue;
            }
        };

        loop {
            let entry = match entries.next_entry().await {
                Ok(Some(entry)) => entry,
                Ok(None) => break,
                Err(err) => {
                    log::warn!(
                        "Failed to search for rule files in {}: {err}",
                        dir.display()
                    );
                    break;
                }
            };

            let path = entry.path();
            match entry.file_type().await {
                Ok(file_type) if file_type.is_dir() => stack.push(path),
                Ok(file_type) if file_type.is_file() && is_markdown(&path) => found.push(path),
                Ok(_) => {}
                Err(err) => log::warn!("Failed to read {}: {err}", path.display()),
            }
        }
    }

    found
}

fn is_markdown(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "md")
}

/// Parses a single Markdown rule file into a [`Rule`].
///
/// The `id` falls back to the file stem when the front matter does not provide one,
/// and the Markdown body of the file becomes the rule's `prompt`.
pub async fn parse_rule_file(
    path: &Path,
) -> Result<Rule, Box<dyn std::error::Error + Send + Sync>> {
    let content = fs::read_to_string(path).await?;

    let matter = Matter::<YAML>::new();
    let parsed = matter.parse::<RawRule>(&content)?;
    let raw = parsed
        .data
        .ok_or_else(|| format!("no front matter found in {}", path.display()))?;

    let id = raw.id.unwrap_or_else(|| {
        path.file_stem()
            .map(|stem| stem.to_string_lossy().to_string())
            .unwrap_or_default()
    });

    Ok(Rule {
        id,
        name: raw.name,
        description: raw.description,
        paths: raw.paths,
        enabled: raw.enabled,
        examples: raw.examples,
        prompt: parsed.content.trim().to_string(),
    })
}
