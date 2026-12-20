use std::error::Error;
use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};
use qualm::lint::{lint, load_prompts};
use qualm::llm::Client;
use qualm::rules::{apply_rules, collect_files, load_rules};
use tokio::fs;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Check { paths: Vec<PathBuf> },
    Eval,
    Version,
}

async fn check(paths: Vec<PathBuf>) -> Result<(), Box<dyn Error + Send + Sync>> {
    let rules = load_rules(Path::new("./rules")).await;
    let files = collect_files(&paths).await;
    let applicable = apply_rules(&rules, &files);
    let prompts = load_prompts(Path::new("./prompts")).await?;
    let client = Client::from_env()?;

    for (file, rules) in applicable {
        let content = fs::read_to_string(&file).await?;
        for rule in rules {
            for violation in lint(&client, rule, &content, &prompts).await? {
                println!(
                    "{}:{}: {} (violation: {})",
                    file.display(),
                    violation.line,
                    violation.reason,
                    violation.violation
                );
            }
        }
    }

    Ok(())
}

async fn eval() -> Result<(), Box<dyn Error + Send + Sync>> {
    let rules = load_rules(Path::new("./rules")).await;
    for rule in rules.values() {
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
        Commands::Check { paths } => check(paths).await?,
        Commands::Eval => eval().await?,
        Commands::Version => println!("Qualm version {}", VERSION),
    }

    Ok(())
}
