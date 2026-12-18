use std::path::Path;

use qualm::rules::load_rules;

#[tokio::main]
async fn main() {
    env_logger::Builder::new()
        .filter_level(log::LevelFilter::Warn)
        .parse_default_env()
        .init();

    let rules = load_rules(Path::new("./rules")).await;
    for rule in &rules {
        println!("{}: {}", rule.id, rule.name);
    }
}
