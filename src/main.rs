use std::error::Error;
use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};
use qualm::lint::{lint, load_prompts};
use qualm::llm::Client;
use qualm::rules::{apply_rules, collect_files, load_rules};
use tokio::fs;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Check { paths: Vec<PathBuf> },
    Eval,
}

async fn check(paths: Vec<PathBuf>) -> Result<usize, Box<dyn Error + Send + Sync>> {
    let paths = if paths.is_empty() {
        vec![PathBuf::from(".")]
    } else {
        paths
    };

    let rules = load_rules(Path::new("./rules")).await;
    let files = collect_files(&paths).await;
    let applicable = apply_rules(&rules, &files);
    let prompts = load_prompts(Path::new("./prompts")).await?;
    let client = Client::from_env()?;

    let mut violations = 0;
    for (file, rules) in applicable {
        let content = fs::read_to_string(&file).await?;
        for rule in rules {
            for violation in lint(&client, rule, &content, &prompts).await? {
                if !violation.violation {
                    continue;
                }
                println!(
                    "{}:{}: {}",
                    file.display(),
                    violation.line,
                    violation.reason
                );
                violations += 1;
            }
        }
    }

    Ok(violations)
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
        Commands::Check { paths } => {
            if check(paths).await? > 0 {
                std::process::exit(1);
            }
        }
        Commands::Eval => eval().await?,
    }

    Ok(())
}
