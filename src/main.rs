use std::error::Error;
use std::path::PathBuf;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use qualm::cache::Cache;
use qualm::files::{collect_tracked_files, config_dir, project_rules_dir, repo_root};
use qualm::lint::{lint, load_prompts};
use qualm::llm::Client;
use qualm::rules::{apply_rules, load_rules};
use qualm::settings::Settings;
use tokio::fs;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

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
        vec![repo_root()]
    } else {
        paths
    };

    let settings = Settings::load().await?;

    let mut rules = load_rules(&config_dir()?.join("rules")).await;
    rules.append(&mut load_rules(&project_rules_dir()).await);
    let prompts = Arc::new(load_prompts(&config_dir()?.join("prompts")).await?);
    let client = Client::from_backend(&settings.backend)?;
    let cache = Arc::new(Cache::open().await?);

    let files = collect_tracked_files(&paths).await;
    let applicable = apply_rules(&rules, &files);
    let semaphore = Arc::new(Semaphore::new(settings.max_concurrency));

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
    let rules = load_rules(&project_rules_dir()).await;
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
