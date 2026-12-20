use std::fs;
use std::path::Path;

use qualm::lint::{Violation, load_prompts, parse_violations, prompt, violation_schema};
use qualm::rules::Rule;

fn template() -> String {
    fs::read_to_string("prompts/completion.md").unwrap()
}

fn rule() -> Rule {
    Rule {
        id: "semantic-line-breaking".to_string(),
        name: "Semantic line breaking".to_string(),
        description: None,
        paths: vec!["**/*.md".to_string()],
        enabled: true,
        examples: None,
        prompt: "Write one sentence per line.".to_string(),
    }
}

fn violation(line: usize, reason: &str, violation: bool) -> Violation {
    Violation {
        line,
        reason: reason.to_string(),
        violation,
    }
}

#[test]
fn numbers_the_lines_of_the_file() {
    let prompt_text = prompt(&template(), "one\ntwo", &rule());

    assert!(prompt_text.contains("   1: one"));
    assert!(prompt_text.contains("   2: two"));
}

#[test]
fn includes_the_prompt_of_the_rule() {
    let prompt_text = prompt(&template(), "content", &rule());

    assert!(prompt_text.contains("Write one sentence per line."));
}

#[tokio::test]
async fn loads_the_prompts_from_the_directory() {
    let prompts = load_prompts(Path::new("./prompts")).await.unwrap();

    assert!(!prompts.system.is_empty());
    assert!(prompts.completion.contains("{file}"));
    assert!(prompts.completion.contains("{rule_name}"));
    assert!(prompts.completion.contains("{rule_prompt}"));
}

#[test]
fn parses_a_list_of_violations() {
    let violations = parse_violations(
        r#"[{"line": 2, "reason": "mid-sentence wrap", "violation": true},
            {"line": 1, "reason": "one sentence", "violation": false}]"#,
    )
    .unwrap();

    assert_eq!(
        violations,
        [
            violation(2, "mid-sentence wrap", true),
            violation(1, "one sentence", false)
        ]
    );
}

#[test]
fn recovers_an_array_wrapped_in_prose() {
    let response = r#"Sure!
```json
[{"line": 1, "reason": "one sentence", "violation": false}]
```"#;

    let violations = parse_violations(response).unwrap();

    assert_eq!(violations, [violation(1, "one sentence", false)]);
}

#[test]
fn rejects_a_response_without_an_array() {
    assert!(parse_violations("No violations found.").is_err());
}

#[test]
fn orders_reason_before_the_violation_decision() {
    let schema = serde_json::to_string(&violation_schema()).unwrap();
    let line = schema
        .find("\"line\"")
        .expect("the schema declares the line field");
    let reason = schema
        .find("\"reason\"")
        .expect("the schema declares the reason field");
    let decision = schema
        .find("\"violation\"")
        .expect("the schema declares the violation field");

    assert!(line < reason && reason < decision);
}
