use qualm::llm::Client;
use qualm::settings::{Backend, BackendKind};

fn client(model: &str, max_tokens: Option<u64>) -> Client {
    let backend = Backend {
        kind: BackendKind::Anthropic,
        model: model.to_string(),
        api_key: Some("test-key".to_string()),
        base_url: None,
        max_tokens,
    };

    Client::from_backend(&backend).unwrap()
}
