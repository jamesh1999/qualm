mod common;

use std::collections::BTreeMap;

use common::TempRulesDir;
use qualm::rules::{Example, Rule, load_rules, parse_rule_file};

fn minimal_rule(name: &str) -> String {
    format!("---\nname: {name}\npaths:\n  - '**/*.rs'\n---\n\n# {name}\n")
}

#[tokio::test]
async fn parses_all_fields() {
    let dir = TempRulesDir::new("all-fields");
    dir.write(
        "style.md",
        "---
id: my-rule
name: My Rule
description: A short summary.
paths:
  - 'src/**'
  - '*.toml'
enabled: false
examples:
  - name: good
    violation: false
    input: |
      let x = 1;
  - name: bad
    violation: true
    input: |
      let y = 2;
---

# My Rule
",
    );

    let rules = load_rules(dir.path()).await;

    let expected = Rule {
        id: "my-rule".to_string(),
        name: "My Rule".to_string(),
        description: Some("A short summary.".to_string()),
        paths: vec!["src/**".to_string(), "*.toml".to_string()],
        enabled: false,
        examples: Some(vec![
            Example {
                name: "good".to_string(),
                violation: false,
                input: "let x = 1;\n".to_string(),
            },
            Example {
                name: "bad".to_string(),
                violation: true,
                input: "let y = 2;\n".to_string(),
            },
        ]),
        prompt: "# My Rule".to_string(),
    };
    assert_eq!(rules, BTreeMap::from([("my-rule".to_string(), expected)]));
}

#[tokio::test]
async fn applies_defaults() {
    let dir = TempRulesDir::new("defaults");
    dir.write("minimal.md", &minimal_rule("Minimal"));

    let rules = load_rules(dir.path()).await;
    assert_eq!(rules.len(), 1);
    assert_eq!(rules["minimal"].id, "minimal");
    assert_eq!(rules["minimal"].name, "Minimal");
    assert_eq!(rules["minimal"].description, None);
    assert!(rules["minimal"].enabled);
    assert_eq!(rules["minimal"].examples, None);
    assert_eq!(rules["minimal"].prompt, "# Minimal");
}

#[tokio::test]
async fn finds_rules_recursively() {
    let dir = TempRulesDir::new("recursive");
    dir.write("root.md", &minimal_rule("Root"));
    dir.write("nested/deep/leaf.md", &minimal_rule("Leaf"));
    dir.write("other/sibling.md", &minimal_rule("Sibling"));

    let rules = load_rules(dir.path()).await;
    let ids: Vec<&str> = rules.keys().map(String::as_str).collect();
    assert_eq!(ids, ["leaf", "root", "sibling"]);
}

#[tokio::test]
async fn ignores_non_markdown_files() {
    let dir = TempRulesDir::new("non-markdown");
    dir.write("rule.md", &minimal_rule("Rule"));
    dir.write("notes.txt", "not a rule");
    dir.write("readme.markdown", "not a rule");
    dir.write("docs/page.xml", "<not-a-rule/>");

    let rules = load_rules(dir.path()).await;
    assert_eq!(rules.len(), 1);
    assert_eq!(rules["rule"].id, "rule");
}

#[tokio::test]
async fn skips_unparseable_files() {
    let dir = TempRulesDir::new("unparseable");
    dir.write("valid.md", &minimal_rule("Valid"));
    dir.write("broken_yaml.md", "---\nname: [unclosed\n---\n");
    dir.write("missing_fields.md", "---\npaths:\n  - '**'\n---\n");
    dir.write("no_front_matter.md", "# Just a document\n");

    let rules = load_rules(dir.path()).await;
    assert_eq!(rules.len(), 1);
    assert_eq!(rules["valid"].id, "valid");

    for broken in ["broken_yaml.md", "missing_fields.md", "no_front_matter.md"] {
        assert!(
            parse_rule_file(&dir.0.join(broken)).await.is_err(),
            "{broken} should fail to parse"
        );
    }
}

#[tokio::test]
async fn missing_directory_yields_no_rules() {
    let missing = std::env::temp_dir().join("qualm-rules-test-does-not-exist");
    assert!(load_rules(&missing).await.is_empty());
}
