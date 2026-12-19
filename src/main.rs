use std::{error::Error, path::Path};

use qualm::{llm, rules::load_rules};
use tokio::fs;
use clap::{Parser, Subcommand};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Check { files: Vec<String> },
    Eval,
    Version,
}

async fn check(_files: Vec<String>) -> Result<(), Box<dyn Error + Send + Sync>> {
    let _rules = load_rules(Path::new("./rules")).await;

    let prompt = fs::read_to_string("prompts/placeholder.md").await?;
    let client = llm::Client::from_env()?;
    let completion = client.complete(prompt.trim()).await?;
    println!("{completion}");
    Ok(())
}

async fn eval() -> Result<(), Box<dyn Error + Send + Sync>> {
    let rules = load_rules(Path::new("./rules")).await;
    for rule in &rules {
        println!("{}: {}", rule.id, rule.name);
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    env_logger::Builder::new()
        .filter_level(log::LevelFilter::Warn)
        .parse_default_env()
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Check { files } => check(files).await?,
        Commands::Eval => eval().await?,
        Commands::Version  => println!("Qualm version {}", VERSION),
    }

    Ok(())
}
