use std::path::Path;

use qualm::{llm, rules::load_rules};
use tokio::fs;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    env_logger::Builder::new()
        .filter_level(log::LevelFilter::Warn)
        .parse_default_env()
        .init();

    let rules = load_rules(Path::new("./rules")).await;
    for rule in &rules {
        println!("{}: {}", rule.id, rule.name);
    }

    let prompt = fs::read_to_string("prompts/placeholder.md").await?;
    let client = llm::Client::from_env()?;
    let completion = client.complete(prompt.trim()).await?;
    println!("{completion}");

    Ok(())
}
