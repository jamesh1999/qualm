use std::env;

use rig::{
    client::{BearerAuth, CompletionClient, ProviderClient},
    completion::{
        AssistantContent, CompletionError, CompletionModel, CompletionRequestBuilder, Message,
    },
    providers::{anthropic, gemini, openai},
};

/// Fallback API key for OpenAI-compatible servers which do not require authentication.
const FALLBACK_API_KEY: &str = "dummy";

/// The LLM provider backing a [`Client`].
#[derive(Debug, Clone)]
pub enum Provider {
    Gemini(gemini::Client),
    Anthropic(anthropic::Client),
    OpenAiCompatible(openai::CompletionsClient),
}

/// An LLM client configured from environment variables.
#[derive(Debug, Clone)]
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

    /// Generates a completion for `prompt` under `system_prompt`, optionally
    /// constraining the response with the JSON `schema`.
    pub async fn complete(
        &self,
        system_prompt: &str,
        prompt: &str,
        schema: Option<schemars::Schema>,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        match &self.provider {
            Provider::Gemini(client) => {
                let model = client.completion_model(self.model.clone());
                Ok(complete_with(model, system_prompt, prompt, schema).await?)
            }
            Provider::Anthropic(client) => {
                // Anthropic requires max_tokens, but rig only ships limits for the
                // models it knows; `with_model` falls back for anything else.
                let model =
                    anthropic::completion::CompletionModel::with_model(client.clone(), &self.model);
                Ok(complete_with(model, system_prompt, prompt, schema).await?)
            }
            Provider::OpenAiCompatible(client) => {
                let model = client.completion_model(self.model.clone());
                Ok(complete_with(model, system_prompt, prompt, schema).await?)
            }
        }
    }
}

/// Sends the completion request built from `system_prompt`, `prompt` and the
/// optional `schema` to the model, returning the text of its response.
async fn complete_with<M: CompletionModel>(
    model: M,
    system_prompt: &str,
    prompt: &str,
    schema: Option<schemars::Schema>,
) -> Result<String, CompletionError> {
    let response = CompletionRequestBuilder::new(model, Message::user(prompt))
        .message(Message::system(system_prompt))
        .output_schema_opt(schema)
        .send()
        .await?;

    response
        .choice
        .iter()
        .find_map(|content| match content {
            AssistantContent::Text(text) => Some(text.text().to_owned()),
            _ => None,
        })
        .ok_or_else(|| CompletionError::ResponseError("The model returned no text".to_owned()))
}
