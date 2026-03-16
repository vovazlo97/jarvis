//! LLM Slow Path — Ollama async HTTP client.
//!
//! # Invariant (ADR-016)
//! This module is ONLY called from the Slow Path subscriber in main.rs.
//! NEVER call from Fast Path — would violate the <250ms latency guarantee.
//!
//! # Fallback behaviour
//! If Ollama is unavailable (connection refused, timeout, bad response):
//! returns `None`. The caller logs a WARN and continues — no crash, no retry.

use serde::{Deserialize, Serialize};

pub const DEFAULT_OLLAMA_URL: &str = "http://localhost:11434/api/chat";
pub const DEFAULT_LLM_MODEL: &str = "llama3";
const REQUEST_TIMEOUT_SECS: u64 = 30;

#[derive(Serialize)]
struct OllamaRequest<'a> {
    model: &'a str,
    messages: Vec<OllamaMessage<'a>>,
    stream: bool,
}

#[derive(Serialize)]
struct OllamaMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Deserialize)]
struct OllamaResponse {
    message: OllamaMessageContent,
}

#[derive(Deserialize)]
struct OllamaMessageContent {
    content: String,
}

/// Send a prompt to Ollama at the default URL and return the assistant's reply.
/// Returns `None` gracefully if Ollama is unavailable or times out.
pub async fn ollama_chat(prompt: &str, model: &str) -> Option<String> {
    chat_with_url(prompt, model, DEFAULT_OLLAMA_URL).await
}

/// Same as `ollama_chat` but with a custom URL — used in tests and for OpenAI-compat endpoints.
pub async fn chat_with_url(prompt: &str, model: &str, url: &str) -> Option<String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .build()
        .map_err(|e| log::warn!("LLM: failed to build HTTP client: {}", e))
        .ok()?;

    let body = OllamaRequest {
        model,
        messages: vec![OllamaMessage {
            role: "user",
            content: prompt,
        }],
        stream: false,
    };

    let resp = client
        .post(url)
        .json(&body)
        .send()
        .await
        .map_err(|e| log::warn!("LLM: Ollama unavailable ({}): {}", url, e))
        .ok()?;

    let parsed = resp
        .json::<OllamaResponse>()
        .await
        .map_err(|e| log::warn!("LLM: failed to parse Ollama response: {}", e))
        .ok()?;

    Some(parsed.message.content.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    // RED → GREEN: verify graceful degraded when server is unreachable.
    // Port 1 is always connection-refused on all platforms.
    #[tokio::test]
    async fn chat_with_unreachable_url_returns_none() {
        let result = chat_with_url("hello", "llama3", "http://127.0.0.1:1/api/chat").await;
        assert!(
            result.is_none(),
            "must return None when server is unreachable"
        );
    }

    #[test]
    fn default_model_is_non_empty() {
        assert!(!DEFAULT_LLM_MODEL.is_empty());
    }

    #[test]
    fn default_ollama_url_is_localhost() {
        assert!(
            DEFAULT_OLLAMA_URL.contains("127.0.0.1") || DEFAULT_OLLAMA_URL.contains("localhost")
        );
    }
}
