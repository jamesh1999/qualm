mod common;

use std::fs;
use std::path::Path;

use common::TempRulesDir;
use qualm::cache::Cache;
use qualm::lint::Violation;

fn violations() -> Vec<Violation> {
    vec![Violation {
        line: 2,
        reason: "mid-sentence wrap".to_string(),
        violation: true,
    }]
}

#[tokio::test]
async fn reads_back_a_stored_completion() {
    let dir = TempRulesDir::new("cache-read-back");
    let cache = Cache::open_in(dir.path()).await.unwrap();
    let file = Path::new("docs/page.md");

    cache
        .set(file, "one\ntwo", "system", "prompt", &violations())
        .await;

    assert_eq!(
        cache.get(file, "one\ntwo", "system", "prompt").await,
        Some(violations())
    );
}

#[tokio::test]
async fn returns_nothing_for_an_uncached_completion() {
    let dir = TempRulesDir::new("cache-uncached");
    let cache = Cache::open_in(dir.path()).await.unwrap();

    assert_eq!(
        cache
            .get(Path::new("docs/page.md"), "content", "system", "prompt")
            .await,
        None
    );
}

#[tokio::test]
async fn distinguishes_changed_files_and_prompts() {
    let dir = TempRulesDir::new("cache-changed");
    let cache = Cache::open_in(dir.path()).await.unwrap();
    let file = Path::new("docs/page.md");
    cache
        .set(file, "one\ntwo", "system", "prompt", &violations())
        .await;

    assert_eq!(
        cache
            .get(Path::new("docs/other.md"), "one\ntwo", "system", "prompt")
            .await,
        None
    );
    assert_eq!(
        cache.get(file, "one\ntwelve", "system", "prompt").await,
        None
    );
    assert_eq!(
        cache
            .get(file, "one\ntwo", "system", "changed prompt")
            .await,
        None
    );
    assert_eq!(
        cache
            .get(file, "one\ntwo", "changed system", "prompt")
            .await,
        None
    );
    assert_eq!(
        cache.get(file, "one\ntwo", "system", "prompt").await,
        Some(violations())
    );
}

#[tokio::test]
async fn ignores_an_entry_it_cannot_read() {
    let dir = TempRulesDir::new("cache-corrupt");
    let cache = Cache::open_in(dir.path()).await.unwrap();
    let file = Path::new("docs/page.md");
    cache
        .set(file, "one\ntwo", "system", "prompt", &violations())
        .await;

    for entry in fs::read_dir(dir.path()).unwrap() {
        fs::write(entry.unwrap().path(), "not a cached completion").unwrap();
    }

    assert_eq!(cache.get(file, "one\ntwo", "system", "prompt").await, None);
}

#[tokio::test]
async fn creates_the_cache_directory_when_missing() {
    let dir = TempRulesDir::new("cache-created");
    let nested = dir.path().join("qualm");

    let cache = Cache::open_in(&nested).await.unwrap();

    assert!(nested.is_dir());
    assert_eq!(
        cache
            .get(Path::new("docs/page.md"), "content", "system", "prompt")
            .await,
        None
    );
}
