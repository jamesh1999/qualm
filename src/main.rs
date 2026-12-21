use std::env;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use clap::{Parser, Subcommand};
use qualm::cache::Cache;
use qualm::lint::{lint, load_prompts};
use qualm::llm::Client;
use qualm::rules::{apply_rules, collect_files, load_rules};
use tokio::fs;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

/// The number of completions to run in parallel when `QUALM_MAX_CONCURRENCY`
/// does not set one.
const DEFAULT_CONCURRENCY: usize = 4;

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

/// The maximum number of completions to run in parallel, taken from
/// `QUALM_MAX_CONCURRENCY` and falling back to [`DEFAULT_CONCURRENCY`].
fn max_concurrency() -> usize {
    env::var("QUALM_MAX_CONCURRENCY")
        .ok()
        .and_then(|value| value.parse().ok())
        .filter(|value| *value > 0)
        .unwrap_or(DEFAULT_CONCURRENCY)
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
    let prompts = Arc::new(load_prompts(Path::new("./prompts")).await?);
    let client = Client::from_env()?;
    let cache = Arc::new(Cache::open().await?);
    let semaphore = Arc::new(Semaphore::new(max_concurrency()));

    let mut completions = JoinSet::new();
    for (index, (file, rules)) in applicable.into_iter().enumerate() {
        let content = fs::read_to_string(&file).await?;

        for rule in rules {
            let client = client.clone();
            let prompts = Arc::clone(&prompts);
            let cache = Arc::clone(&cache);
            let semaphore = Arc::clone(&semaphore);
            let file = file.clone();
            let rule = rule.clone();
            let content = content.clone();

            completions.spawn(async move {
                let _permit = semaphore
                    .acquire()
                    .await
                    .expect("the semaphore is never closed");

                let violations = lint(&client, &rule, &file, &content, &prompts, &cache).await;
                (index, file, violations)
            });
        }
    }

    let mut results = Vec::new();
    while let Some(completed) = completions.join_next().await {
        results.push(completed?);
    }
    results.sort_by_key(|(index, _, _)| *index);

    let mut violations = 0;
    for (_, file, reported) in results {
        for violation in reported? {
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
