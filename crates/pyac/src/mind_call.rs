//! Mind call support for LLM-backed operations via Strata.
//!
//! This module provides the ability to call Strata-hosted LLMs for tasks like
//! translation, enabling public ceremonies that need natural language generation.
//! Strata uses an OpenAI-compatible chat completions API.

use serde::{Deserialize, Serialize};

/// Configuration for a Strata mind endpoint.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MindConfig {
    /// The Strata server URL (e.g., "http://127.0.0.1:8081").
    pub host: String,
    /// The model to use (e.g., "qwen3.5:9b", "translategemma:12b").
    pub model: String,
    /// API key for authentication (default: "pyash-local").
    pub api_key: String,
}

impl Default for MindConfig {
    fn default() -> Self {
        Self {
            host: std::env::var("STRATA_HOST")
                .unwrap_or_else(|_| "http://127.0.0.1:8081".to_owned()),
            model: std::env::var("STRATA_MODEL")
                .unwrap_or_else(|_| "qwen3.5:9b".to_owned()),
            api_key: std::env::var("STRATA_API_KEY")
                .unwrap_or_else(|_| "pyash-local".to_owned()),
        }
    }
}

/// A single message in a chat conversation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    /// Create a user message.
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".to_owned(),
            content: content.into(),
        }
    }

    /// Create an assistant message.
    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: "assistant".to_owned(),
            content: content.into(),
        }
    }

    /// Create a system message.
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".to_owned(),
            content: content.into(),
        }
    }
}

/// Request payload for OpenAI-compatible chat completions API.
#[derive(Debug, Serialize)]
struct ChatCompletionRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
}

/// Response from OpenAI-compatible chat completions API.
#[derive(Debug, Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<ChatChoice>,
    #[serde(default)]
    usage: Option<UsageInfo>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ResponseMessage,
}

#[derive(Debug, Deserialize)]
struct ResponseMessage {
    content: String,
}

#[derive(Debug, Deserialize)]
struct UsageInfo {
    #[serde(default)]
    prompt_tokens: Option<u32>,
    #[serde(default)]
    completion_tokens: Option<u32>,
}

/// Call a Strata-hosted LLM via chat completions API.
///
/// **mind call**: send messages to a Strata model and return the generated text.
/// This is used by public ceremonies that need natural language generation, such as translation.
/// Retries up to 3 times on connection errors with exponential backoff.
pub fn call_mind(config: &MindConfig, messages: &[ChatMessage]) -> Result<String, Box<dyn std::error::Error>> {
    let endpoint = format!("{}/v1/chat/completions", config.host.trim_end_matches('/'));

    let request = ChatCompletionRequest {
        model: config.model.clone(),
        messages: messages.to_vec(),
        stream: false,
        max_tokens: None,
        temperature: None,
    };

    // Strata can take time to load models; allow generous timeout.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(180)))
        .build()
        .into();

    // Retry logic for connection failures.
    let mut last_error = None;
    for attempt in 0..3 {
        if attempt > 0 {
            // Exponential backoff: 2s, 4s, 8s
            let delay = std::time::Duration::from_secs(2u64.pow(attempt as u32));
            std::thread::sleep(delay);
        }

        match agent
            .post(&endpoint)
            .header("Content-Type", "application/json")
            .header("Authorization", format!("Bearer {}", config.api_key))
            .send_json(&request)
        {
            Ok(mut response) => {
                let parsed: Result<ChatCompletionResponse, _> = response.body_mut().read_json();
                match parsed {
                    Ok(resp) => {
                        if let Some(choice) = resp.choices.first() {
                            return Ok(choice.message.content.clone());
                        }
                        last_error = Some("no choices in response".to_owned());
                    }
                    Err(e) => {
                        last_error = Some(format!("json parse error: {e}"));
                    }
                }
            }
            Err(e) => {
                last_error = Some(format!("request error: {e}"));
            }
        }
    }

    Err(last_error.unwrap_or_else(|| "all retries failed".to_owned()).into())
}

/// **interpret**, Pyac key `ryan tyif` (`pyash dict from pyac "ryan tyif"`):
/// *"restate (words) from one language into another language"*. Uses an LLM to
/// restate an English word in the specified target language and returns only the
/// translated word, no explanation.
pub fn interpret_word(config: &MindConfig, english_word: &str, target_language: &str) -> Result<String, Box<dyn std::error::Error>> {
    let messages = vec![
        ChatMessage::system("You are a translator. Return only the translated word, no explanation or punctuation."),
        ChatMessage::user(format!("Translate \"{}\" to {}.", english_word, target_language)),
    ];

    let result = call_mind(config, &messages)?;

    // Clean up the response - take first line, trim whitespace
    let cleaned = result.lines().next().unwrap_or("").trim().to_owned();

    if cleaned.is_empty() {
        return Err("empty translation returned".into());
    }

    Ok(cleaned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mind_config_default() {
        let config = MindConfig::default();
        assert!(!config.host.is_empty());
        assert!(!config.model.is_empty());
        assert!(!config.api_key.is_empty());
    }

    #[test]
    fn test_chat_message_constructors() {
        let user = ChatMessage::user("hello");
        assert_eq!(user.role, "user");
        assert_eq!(user.content, "hello");

        let assistant = ChatMessage::assistant("hi");
        assert_eq!(assistant.role, "assistant");

        let system = ChatMessage::system("be helpful");
        assert_eq!(system.role, "system");
    }

    // Note: Actual API tests require Strata running locally.
    #[test]
    #[ignore] // Ignore by default since it requires external service
    fn test_interpret_word_integration() {
        let config = MindConfig::default();
        let result = interpret_word(&config, "hello", "Spanish");
        assert!(result.is_ok());
        assert!(!result.unwrap().is_empty());
    }
}