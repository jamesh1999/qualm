use std::env;
use std::io;
use std::path::Path;

use serde::Deserialize;
use tokio::fs;

use crate::files::config_dir;

/// The name of the settings file within the configuration directory.
const SETTINGS_FILE: &str = "qualm.json";

/// The fallback API key for OpenAI-compatible servers which do not require authentication.
const FALLBACK_API_KEY: &str = "dummy";

/// The settings of qualm, loaded from a JSON file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Settings {
    /// The maximum number of completions to run in parallel.
    #[serde(default = "default_max_concurrency")]
    pub max_concurrency: usize,
    /// The backend providing the language model.
    pub backend: Backend,
}

fn default_max_concurrency() -> usize {
    4
}

/// The backend providing the language model.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Backend {
    /// The type of the provider behind the backend.
    #[serde(rename = "type")]
    pub kind: BackendKind,
    /// The model to query for completions.
    pub model: String,
    /// The API key of the provider, inferred from the environment when unset.
    #[serde(default)]
    pub api_key: Option<String>,
    /// The base URL of the provider, for custom deployments in particular.
    #[serde(default)]
    pub base_url: Option<String>,
    /// The maximum number of output tokens to request for a completion.
    #[serde(default)]
    pub max_tokens: Option<u64>,
}

/// The kind of provider behind a [`Backend`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackendKind {
    Gemini,
    Anthropic,
    OpenAi,
}

impl Settings {
    /// Loads the settings from the `qualm` folder of the XDG configuration
    /// directory, which defaults to `~/.config`.
    pub async fn load() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let path = config_dir()?.join(SETTINGS_FILE);
        Self::load_from(&path).await
    }

    /// Loads the settings from the JSON file at `path`.
    pub async fn load_from(path: &Path) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let content = match fs::read_to_string(path).await {
            Ok(content) => content,
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                return Err(format!("no settings file found at {}", path.display()).into());
            }
            Err(err) => return Err(err.into()),
        };

        let settings: Self = serde_json::from_str(&content).map_err(|err| {
            format!(
                "could not parse the settings file {}: {err}",
                path.display()
            )
        })?;

        if settings.max_concurrency == 0 {
            return Err("`maxConcurrency` must be at least 1".into());
        }

        if settings.backend.max_tokens == Some(0) {
            return Err("`maxTokens` must be at least 1".into());
        }

        Ok(settings)
    }
}

impl Backend {
    /// The API key of the backend, taken from the settings file when present and
    /// inferred from the process environment otherwise.
    ///
    /// OpenAI-compatible servers which do not require authentication fall back to
    /// a dummy key.
    pub fn resolve_api_key(&self) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        if let Some(api_key) = &self.api_key {
            return Ok(api_key.clone());
        }

        match self.kind {
            BackendKind::Gemini => Ok(env::var("GEMINI_API_KEY").map_err(|_| {
                "the gemini backend needs an API key, set `backend.apiKey` or `GEMINI_API_KEY`"
            })?),
            BackendKind::Anthropic => Ok(env::var("ANTHROPIC_API_KEY").map_err(|_| {
                "the anthropic backend needs an API key, set `backend.apiKey` or `ANTHROPIC_API_KEY`"
            })?),
            BackendKind::OpenAi => {
                Ok(env::var("OPENAI_API_KEY").unwrap_or_else(|_| FALLBACK_API_KEY.to_owned()))
            }
        }
    }
}
