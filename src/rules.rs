use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use globset::Glob;
use gray_matter::Matter;
use gray_matter::engine::YAML;
use serde::Deserialize;
use tokio::fs;

/// A lint rule described by a Markdown file with YAML front matter.
#[derive(Debug, PartialEq, Clone)]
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
#[derive(Debug, PartialEq, Clone, Deserialize)]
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

/// Recursively loads every Markdown rule file under `dir`, keyed by rule id.
///
/// Files which cannot be parsed are skipped and a warning is logged.
pub async fn load_rules(dir: &Path) -> BTreeMap<String, Rule> {
    match fs::metadata(dir).await {
        Ok(metadata) if metadata.is_dir() => {}
        _ => {
            log::warn!("Rules directory not found: {}", dir.display());
            return BTreeMap::new();
        }
    }

    let mut rules = BTreeMap::new();
    for path in collect_files(&[dir.to_path_buf()])
        .await
        .into_iter()
        .filter(|path| is_markdown(path))
    {
        match parse_rule_file(&path).await {
            Ok(rule) => {
                rules.insert(rule.id.clone(), rule);
            }
            Err(err) => {
                log::warn!("Could not parse rule file {}: {err}", path.display());
            }
        }
    }

    rules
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

/// Recursively collects every file under the given directories, expanding
/// plain file paths directly.
pub async fn collect_files(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut stack = paths.to_vec();

    while let Some(path) = stack.pop() {
        let file_type = match fs::metadata(&path).await {
            Ok(metadata) => metadata.file_type(),
            Err(err) => {
                log::warn!("Failed to read {}: {err}", path.display());
                continue;
            }
        };

        if file_type.is_dir() {
            let mut entries = match fs::read_dir(&path).await {
                Ok(entries) => entries,
                Err(err) => {
                    log::warn!("Failed to search for files in {}: {err}", path.display());
                    continue;
                }
            };

            loop {
                let entry = match entries.next_entry().await {
                    Ok(Some(entry)) => entry,
                    Ok(None) => break,
                    Err(err) => {
                        log::warn!("Failed to search for files in {}: {err}", path.display());
                        break;
                    }
                };

                stack.push(entry.path());
            }
        } else {
            found.push(path);
        }
    }

    found.sort();
    found
}

/// Matches the glob patterns of each enabled rule against the given files,
/// producing a map from file path to the rules which apply to it.
pub fn apply_rules<'a>(
    rules: &'a BTreeMap<String, Rule>,
    files: &[PathBuf],
) -> BTreeMap<PathBuf, Vec<&'a Rule>> {
    let mut globs = Vec::new();
    for rule in rules.values().filter(|rule| rule.enabled) {
        for path in &rule.paths {
            match Glob::new(path) {
                Ok(glob) => globs.push((glob.compile_matcher(), rule)),
                Err(err) => {
                    log::warn!("Invalid glob '{path}' in rule {}: {err}", rule.id);
                }
            }
        }
    }

    let mut applicable = BTreeMap::new();
    for file in files {
        let file = normalise(file);
        let matched = globs
            .iter()
            .filter(|(glob, _)| glob.is_match(&file))
            .map(|(_, rule)| *rule)
            .collect::<Vec<_>>();

        if !matched.is_empty() {
            applicable.insert(file, matched);
        }
    }

    applicable
}

/// Normalises away leading `.` components so the paths can be glob matched.
fn normalise(path: &Path) -> PathBuf {
    path.components()
        .skip_while(|component| matches!(component, Component::CurDir))
        .collect()
}
