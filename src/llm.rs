use std::env;

use rig::{
    client::{AgentClientExt, BearerAuth, ProviderClient},
    completion::Prompt,
    providers::{anthropic, gemini, openai},
};

/// Fallback API key for OpenAI-compatible servers which do not require authentication.
const FALLBACK_API_KEY: &str = "dummy";

/// The LLM provider backing a [`Client`].
#[derive(Debug)]
pub enum Provider {
    Gemini(gemini::Client),
    Anthropic(anthropic::Client),
    OpenAiCompatible(openai::CompletionsClient),
}

/// An LLM client configured from environment variables.
#[derive(Debug)]
pub struct Client {
    provider: Provider,
    model: String,
}

impl Client {
    /// Creates a client from the process environment.
    ///
    /// The first provider whose environment variables are set is used, tried
    /// in the order gemini, anthropic, then a custom OpenAI-compatible server.
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let model =
            env::var("QUALM_MODEL").map_err(|_| "`QUALM_MODEL` must be set to the model to use")?;

        let provider = if env::var("GEMINI_API_KEY").is_ok() {
            Provider::Gemini(gemini::Client::from_env()?)
        } else if env::var("ANTHROPIC_API_KEY").is_ok() {
            Provider::Anthropic(anthropic::Client::from_env()?)
        } else if let Ok(url) = env::var("QUALM_OPENAI_URL") {
            let api_key =
                env::var("QUALM_OPENAI_API_KEY").unwrap_or_else(|_| FALLBACK_API_KEY.to_owned());

            Provider::OpenAiCompatible(
                openai::CompletionsClient::builder()
                    .api_key(BearerAuth::from(api_key))
                    .base_url(url)
                    .build()?,
            )
        } else {
            return Err(
                "no LLM provider configured, set GEMINI_API_KEY, ANTHROPIC_API_KEY or QUALM_OPENAI_URL"
                    .into(),
            );
        };

        Ok(Self { provider, model })
    }

    /// Generates a completion for `prompt` using the configured model.
    pub async fn complete(
        &self,
        prompt: &str,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let builder = match &self.provider {
            Provider::Gemini(client) => client.agent(&self.model),
            Provider::Anthropic(client) => client.agent(&self.model),
            Provider::OpenAiCompatible(client) => client.agent(&self.model),
        };

        builder.build().prompt(prompt).await.map_err(Into::into)
    }
}
