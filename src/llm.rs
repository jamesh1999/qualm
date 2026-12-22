use rig::{
    client::{BearerAuth, CompletionClient},
    completion::{
        AssistantContent, CompletionError, CompletionModel, CompletionRequestBuilder, Message,
    },
    providers::{
        anthropic,
        anthropic::{client::AnthropicExt, completion::AnthropicCompatibleProvider},
        gemini, openai,
    },
};

use crate::settings::{Backend, BackendKind};

/// The maximum number of output tokens to request from Anthropic for models
/// which neither the settings nor rig's own table describe.
/// Rig otherwise falls back to 2048 tokens, which truncates the violations of long files.
const DEFAULT_ANTHROPIC_MAX_TOKENS: u64 = 8192;

/// The LLM provider backing a [`Client`].
#[derive(Debug, Clone)]
pub enum Provider {
    Gemini(gemini::Client),
    Anthropic(anthropic::Client),
    OpenAi(openai::CompletionsClient),
}

/// An LLM client
#[derive(Debug, Clone)]
pub struct Client {
    provider: Provider,
    model: String,
    max_tokens: Option<u64>,
}

impl Client {
    /// Creates a client for the configured `backend`.
    pub fn from_backend(
        backend: &Backend,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let model = backend.model.clone();
        let api_key = backend.resolve_api_key()?;

        let provider = match backend.kind {
            BackendKind::Gemini => {
                let mut builder = gemini::Client::builder().api_key(api_key);
                if let Some(base_url) = &backend.base_url {
                    builder = builder.base_url(base_url);
                }
                Provider::Gemini(builder.build()?)
            }
            BackendKind::Anthropic => {
                let mut builder = anthropic::Client::builder().api_key(api_key);
                if let Some(base_url) = &backend.base_url {
                    builder = builder.base_url(base_url);
                }
                Provider::Anthropic(builder.build()?)
            }
            BackendKind::OpenAi => {
                let mut builder =
                    openai::CompletionsClient::builder().api_key(BearerAuth::from(api_key));
                if let Some(base_url) = &backend.base_url {
                    builder = builder.base_url(base_url);
                }
                Provider::OpenAi(builder.build()?)
            }
        };

        Ok(Self {
            provider,
            model,
            max_tokens: backend.max_tokens,
        })
    }

    /// Generates a completion for `prompt` under `system_prompt`,
    /// optionally constraining the response with the JSON `schema`.
    pub async fn complete(
        &self,
        system_prompt: &str,
        prompt: &str,
        schema: Option<schemars::Schema>,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        match &self.provider {
            Provider::Gemini(client) => {
                let model = client.completion_model(self.model.clone());
                Ok(complete_with(model, system_prompt, prompt, schema, self.max_tokens).await?)
            }
            Provider::Anthropic(client) => {
                let model =
                    anthropic::completion::CompletionModel::with_model(client.clone(), &self.model);
                let max_tokens = self
                    .max_tokens
                    .or_else(|| {
                        <AnthropicExt as AnthropicCompatibleProvider>::default_max_tokens(
                            &self.model,
                        )
                    })
                    .unwrap_or(DEFAULT_ANTHROPIC_MAX_TOKENS);
                Ok(complete_with(model, system_prompt, prompt, schema, Some(max_tokens)).await?)
            }
            Provider::OpenAi(client) => {
                let model = client.completion_model(self.model.clone());
                Ok(complete_with(model, system_prompt, prompt, schema, self.max_tokens).await?)
            }
        }
    }
}

/// Sends the completion request built from `system_prompt`,
/// `prompt` and the optional `schema` to the model, returning the text of its response.
async fn complete_with<M: CompletionModel>(
    model: M,
    system_prompt: &str,
    prompt: &str,
    schema: Option<schemars::Schema>,
    max_tokens: Option<u64>,
) -> Result<String, CompletionError> {
    let response = CompletionRequestBuilder::new(model, Message::user(prompt))
        .message(Message::system(system_prompt))
        .output_schema_opt(schema)
        .max_tokens_opt(max_tokens)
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
