use std::collections::BTreeMap;
use std::path::PathBuf;

use qualm::rules::{Rule, apply_rules};

fn rule(id: &str, paths: &[&str], enabled: bool) -> Rule {
    Rule {
        id: id.to_string(),
        name: id.to_string(),
        description: None,
        paths: paths.iter().map(|path| path.to_string()).collect(),
        enabled,
        examples: None,
        prompt: String::new(),
    }
}

fn idents(rules: Vec<&Rule>) -> Vec<&str> {
    rules.iter().map(|rule| rule.id.as_str()).collect()
}

#[test]
fn matches_globs_against_files() {
    let rules = BTreeMap::from([
        ("rust".to_string(), rule("rust", &["**/*.rs"], true)),
        ("source".to_string(), rule("source", &["src/**"], true)),
    ]);
    let files = vec![PathBuf::from("src/main.rs"), PathBuf::from("docs/guide.md")];

    let applicable = apply_rules(&rules, &files);

    assert_eq!(applicable.len(), 1);
    assert_eq!(
        idents(applicable[&PathBuf::from("src/main.rs")].clone()),
        ["rust", "source"]
    );
}

#[test]
fn only_applicable_files_appear_in_the_map() {
    let rules = BTreeMap::from([("rust".to_string(), rule("rust", &["**/*.rs"], true))]);
    let files = vec![PathBuf::from("src/main.rs"), PathBuf::from("docs/guide.md")];

    let applicable = apply_rules(&rules, &files);

    assert_eq!(
        applicable.keys().map(PathBuf::as_path).collect::<Vec<_>>(),
        [PathBuf::from("src/main.rs")]
    );
}

#[test]
fn skips_disabled_rules() {
    let rules = BTreeMap::from([("off".to_string(), rule("off", &["**/*.rs"], false))]);
    let files = vec![PathBuf::from("src/main.rs")];

    let applicable = apply_rules(&rules, &files);

    assert!(applicable.is_empty());
}

#[test]
fn normalises_leading_current_directory() {
    let rules = BTreeMap::from([("source".to_string(), rule("source", &["src/**"], true))]);
    let files = vec![PathBuf::from("./src/main.rs")];

    let applicable = apply_rules(&rules, &files);

    assert_eq!(applicable.len(), 1);
    assert_eq!(
        idents(applicable[&PathBuf::from("src/main.rs")].clone()),
        ["source"]
    );
}

#[test]
fn yields_an_empty_map_when_nothing_matches() {
    let rules = BTreeMap::from([("toml".to_string(), rule("toml", &["**/*.toml"], true))]);
    let files = vec![PathBuf::from("src/main.rs")];

    let applicable = apply_rules(&rules, &files);

    assert!(applicable.is_empty());
}

#[test]
fn matches_absolute_paths_under_the_current_directory() {
    let cwd = std::env::current_dir().unwrap();
    let rules = BTreeMap::from([("source".to_string(), rule("source", &["src/**"], true))]);
    let files = vec![cwd.join("src/main.rs")];

    let applicable = apply_rules(&rules, &files);

    assert_eq!(
        idents(applicable[&PathBuf::from("src/main.rs")].clone()),
        ["source"]
    );
}

#[test]
fn ignores_invalid_globs() {
    let rules = BTreeMap::from([
        ("broken".to_string(), rule("broken", &["**/*[.rs"], true)),
        ("rust".to_string(), rule("rust", &["**/*.rs"], true)),
    ]);
    let files = vec![PathBuf::from("src/main.rs")];

    let applicable = apply_rules(&rules, &files);

    assert_eq!(
        idents(applicable[&PathBuf::from("src/main.rs")].clone()),
        ["rust"]
    );
}
