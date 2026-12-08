//! Mind call support for LLM-backed operations.
//!
//! This module provides the ability to call Ollama-hosted LLMs for tasks like
//! translation, enabling ceremonies that need natural language generation.

use serde::{Deserialize, Serialize};

/// Configuration for an Ollama mind endpoint.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MindConfig {
    /// The Ollama server URL (e.g., "http://localhost:11434").
    pub host: String,
    /// The model to use (e.g., "translategemma:12b", "qwen3.5:9b").
    pub model: String,
}

impl Default for MindConfig {
    fn default() -> Self {
        Self {
            host: std::env::var("OLLAMA_API_BASE")
                .unwrap_or_else(|_| "http://localhost:11434".to_owned()),
            model: "translategemma:12b".to_owned(),
        }
    }
}

/// Request payload for Ollama generate API.
#[derive(Debug, Serialize)]
struct GenerateRequest {
    model: String,
    prompt: String,
    stream: bool,
}

/// Response from Ollama generate API (non-streaming).
#[derive(Debug, Deserialize)]
struct GenerateResponse {
    response: String,
    #[serde(default)]
    error: Option<String>,
}

/// Call an LLM via Ollama to generate a response.
///
/// **mind call**: send a prompt to an Ollama-hosted model and return the generated text.
/// This is used by ceremonies that need natural language generation, such as translation.
/// Retries up to 3 times on connection errors with exponential backoff.
pub fn call_mind(config: &MindConfig, prompt: &str) -> Result<String, Box<dyn std::error::Error>> {
    let endpoint = format!("{}/api/generate", config.host.trim_end_matches('/'));
    
    let request = GenerateRequest {
        model: config.model.clone(),
        prompt: prompt.to_owned(),
        stream: false,
    };
    
    // Models can take 10+ seconds to load on first call; allow generous timeout.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(120)))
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
            .send_json(&request)
        {
            Ok(mut response) => {
                let parsed: Result<GenerateResponse, _> = response.body_mut().read_json();
                match parsed {
                    Ok(resp) => {
                        if let Some(error) = resp.error {
                            return Err(format!("ollama error: {error}").into());
                        }
                        return Ok(resp.response);
                    }
                    Err(e) => {
                        last_error = Some(format!("json parse error: {e}"));
                        continue;
                    }
                }
            }
            Err(e) => {
                last_error = Some(format!("request error: {e}"));
                // Continue to next attempt
            }
        }
    }
    
    Err(last_error.unwrap_or_else(|| "all retries failed".to_owned()).into())
}

/// Translate a word from English to a target language using translategemma.
///
/// **translate**: use an LLM to translate an English word to the specified language.
/// Returns only the translated word, no explanation.
pub fn translate_word(config: &MindConfig, english_word: &str, target_language: &str) -> Result<String, Box<dyn std::error::Error>> {
    let prompt = format!(
        "Translate \"{}\" to {}. Return only the translated word, no explanation or punctuation.",
        english_word, target_language
    );
    
    let result = call_mind(config, &prompt)?;
    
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
    }
    
    // Note: Actual API tests require Ollama running locally.
    // These are integration tests that should be run separately.
    #[test]
    #[ignore] // Ignore by default since it requires external service
    fn test_translate_word_integration() {
        let config = MindConfig::default();
        // This test will fail if Ollama is not running or model not available
        let result = translate_word(&config, "hello", "Spanish");
        assert!(result.is_ok());
        assert!(!result.unwrap().is_empty());
    }
}