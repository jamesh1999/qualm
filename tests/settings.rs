mod common;

use std::future::Future;

use common::TempRulesDir;
use qualm::settings::{Backend, BackendKind, Settings};
use tokio::sync::Mutex;

/// Serialises the tests which mutate the process environment.
static ENV_LOCK: Mutex<()> = Mutex::const_new(());

const FULL_SETTINGS: &str = r#"{
    "maxConcurrency": 7,
    "backend": {
        "type": "anthropic",
        "model": "claude-haiku-5-5",
        "apiKey": "from-config",
        "baseUrl": "https://example.com",
        "maxTokens": 4096
    }
}"#;

fn parse_backend(json: &str) -> Backend {
    serde_json::from_str(json).unwrap()
}

/// Runs `body` with each of the `changes` environment variables set, removing a
/// variable whose value is `None`, and restoring their previous values afterwards.
async fn with_env<F>(changes: &[(&str, Option<&str>)], body: F) -> F::Output
where
    F: Future,
{
    let _guard = ENV_LOCK.lock().await;
    let saved = changes
        .iter()
        .map(|&(key, _)| (key, std::env::var(key).ok()))
        .collect::<Vec<_>>();

    // Safe: the lock above serialises the tests which touch the environment.
    for &(key, value) in changes {
        unsafe {
            match value {
                Some(value) => std::env::set_var(key, value),
                None => std::env::remove_var(key),
            }
        }
    }

    let output = body.await;

    // Safe: the lock above serialises the tests which touch the environment.
    for (key, saved) in saved {
        unsafe {
            match saved {
                Some(saved) => std::env::set_var(key, saved),
                None => std::env::remove_var(key),
            }
        }
    }

    output
}

#[test]
fn parses_the_settings_file() {
    let settings: Settings = serde_json::from_str(FULL_SETTINGS).unwrap();

    assert_eq!(settings.max_concurrency, 7);
    assert_eq!(settings.backend.kind, BackendKind::Anthropic);
    assert_eq!(settings.backend.model, "claude-haiku-5-5");
    assert_eq!(settings.backend.api_key.as_deref(), Some("from-config"));
    assert_eq!(
        settings.backend.base_url.as_deref(),
        Some("https://example.com")
    );
    assert_eq!(settings.backend.max_tokens, Some(4096));
}

#[test]
fn defaults_the_max_concurrency() {
    let settings: Settings =
        serde_json::from_str(r#"{"backend": {"type": "gemini", "model": "m"}}"#).unwrap();

    assert_eq!(settings.max_concurrency, 4);
}

#[test]
fn parses_every_backend_kind() {
    for (kind, expected) in [
        ("gemini", BackendKind::Gemini),
        ("anthropic", BackendKind::Anthropic),
        ("openai", BackendKind::OpenAi),
    ] {
        let backend = parse_backend(&format!(r#"{{"type": "{kind}", "model": "m"}}"#));
        assert_eq!(backend.kind, expected);
    }
}

#[test]
fn rejects_an_unknown_field() {
    let err = serde_json::from_str::<Settings>(
        r#"{"maxConcurrency": 2, "backend": {"type": "gemini", "model": "m", "bogus": true}}"#,
    )
    .unwrap_err();

    assert!(err.to_string().contains("unknown field"));
}

#[test]
fn rejects_a_missing_backend() {
    assert!(serde_json::from_str::<Settings>(r#"{"maxConcurrency": 2}"#).is_err());
}

#[tokio::test]
async fn rejects_a_zero_max_concurrency() {
    let dir = TempRulesDir::new("settings-zero");
    dir.write(
        "qualm.json",
        r#"{"maxConcurrency": 0, "backend": {"type": "gemini", "model": "m"}}"#,
    );

    let err = Settings::load_from(&dir.path().join("qualm.json"))
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("maxConcurrency"));
}

#[tokio::test]
async fn rejects_a_zero_max_tokens() {
    let dir = TempRulesDir::new("settings-zero-tokens");
    dir.write(
        "qualm.json",
        r#"{"backend": {"type": "gemini", "model": "m", "maxTokens": 0}}"#,
    );

    let err = Settings::load_from(&dir.path().join("qualm.json"))
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("maxTokens"));
}

#[tokio::test]
async fn loads_from_a_settings_file() {
    let dir = TempRulesDir::new("settings-load");
    dir.write("qualm.json", FULL_SETTINGS);

    let settings = Settings::load_from(&dir.path().join("qualm.json"))
        .await
        .unwrap();

    assert_eq!(settings.max_concurrency, 7);
}

#[tokio::test]
async fn errors_when_the_settings_file_is_missing() {
    let dir = TempRulesDir::new("settings-missing");

    let err = Settings::load_from(&dir.path().join("qualm.json"))
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("no settings file"));
    assert!(err.contains("qualm.json"));
}

#[tokio::test]
async fn loads_from_the_xdg_config_directory() {
    let dir = TempRulesDir::new("settings-xdg");
    dir.write("qualm/qualm.json", FULL_SETTINGS);

    let settings = with_env(
        &[("XDG_CONFIG_HOME", Some(dir.path().to_str().unwrap()))],
        Settings::load(),
    )
    .await
    .unwrap();

    assert_eq!(settings.max_concurrency, 7);
}

#[tokio::test]
async fn loads_from_the_home_config_directory() {
    let dir = TempRulesDir::new("settings-home");
    dir.write(".config/qualm/qualm.json", FULL_SETTINGS);

    let settings = with_env(
        &[
            ("XDG_CONFIG_HOME", None),
            ("HOME", Some(dir.path().to_str().unwrap())),
        ],
        Settings::load(),
    )
    .await
    .unwrap();

    assert_eq!(settings.max_concurrency, 7);
}

#[test]
fn prefers_the_configured_api_key() {
    let backend = parse_backend(r#"{"type": "anthropic", "model": "m", "apiKey": "from-config"}"#);

    assert_eq!(backend.resolve_api_key().unwrap(), "from-config");
}

#[tokio::test]
async fn infers_the_api_key_from_the_environment() {
    let backend = parse_backend(r#"{"type": "anthropic", "model": "m"}"#);

    with_env(&[("ANTHROPIC_API_KEY", Some("from-env"))], async {
        assert_eq!(backend.resolve_api_key().unwrap(), "from-env");
    })
    .await;

    with_env(&[("ANTHROPIC_API_KEY", None)], async {
        assert!(backend.resolve_api_key().is_err());
    })
    .await;
}

#[tokio::test]
async fn falls_back_to_a_dummy_key_for_openai() {
    let backend = parse_backend(r#"{"type": "openai", "model": "m"}"#);

    with_env(&[("OPENAI_API_KEY", None)], async {
        assert_eq!(backend.resolve_api_key().unwrap(), "dummy");
    })
    .await;

    with_env(&[("OPENAI_API_KEY", Some("from-env"))], async {
        assert_eq!(backend.resolve_api_key().unwrap(), "from-env");
    })
    .await;
}
