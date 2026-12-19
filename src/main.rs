use std::error::Error;
use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};
use qualm::rules::{apply_rules, collect_files, load_rules};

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

    for (file, rules) in applicable {
        let rule_ids = rules
            .iter()
            .map(|rule| rule.id.as_str())
            .collect::<Vec<_>>();
        println!("{}: {}", file.display(), rule_ids.join(", "));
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
