use crate::lyrics::LyricLine;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::env;

pub struct Translator {
    api_key: String,
    client: reqwest::Client,
}

#[derive(Debug, Serialize)]
struct ClaudeMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct ClaudeRequest {
    model: String,
    max_tokens: u32,
    messages: Vec<ClaudeMessage>,
}

#[derive(Debug, Deserialize)]
struct ClaudeResponse {
    content: Vec<ClaudeContent>,
}

#[derive(Debug, Deserialize)]
struct ClaudeContent {
    text: String,
}

impl Translator {
    pub fn new() -> Result<Self> {
        let api_key = env::var("ANTHROPIC_API_KEY")
            .context("ANTHROPIC_API_KEY not found. Please set it in .env file")?;

        Ok(Translator {
            api_key,
            client: reqwest::Client::new(),
        })
    }

    pub async fn translate_lyrics(&self, lyrics: &[LyricLine]) -> Result<Vec<LyricLine>> {
        if lyrics.is_empty() {
            return Ok(Vec::new());
        }

        let texts: Vec<String> = lyrics
            .iter()
            .map(|line| line.original_text.clone())
            .collect();

        let translated_texts = self
            .translate_batch(&texts)
            .await
            .context("Failed to translate lyrics")?;

        let result: Vec<LyricLine> = lyrics
            .iter()
            .zip(translated_texts.iter())
            .map(|(line, translation)| LyricLine {
                start_time_ms: line.start_time_ms,
                end_time_ms: line.end_time_ms,
                original_text: line.original_text.clone(),
                translated_text: Some(translation.clone()),
            })
            .collect();

        Ok(result)
    }

    async fn translate_batch(&self, texts: &[String]) -> Result<Vec<String>> {
        let url = "https://api.anthropic.com/v1/messages";

        let numbered_lines: Vec<String> = texts
            .iter()
            .enumerate()
            .map(|(i, text)| format!("{}. {}", i + 1, text))
            .collect();

        let lyrics_text = numbered_lines.join("\n");

        let prompt = format!(
            "Translate these song lyrics to English. Maintain poetic flow and emotional tone. Return a JSON array with exactly {} translations (one for each line). For empty lines or music symbols, return an empty string. Format: [\"translation1\", \"translation2\", ...]\n\nLyrics:\n{}",
            texts.len(),
            lyrics_text
        );

        let request = ClaudeRequest {
            model: "claude-sonnet-4-5-20250929".to_string(),
            max_tokens: 4096,
            messages: vec![ClaudeMessage {
                role: "user".to_string(),
                content: prompt,
            }],
        };

        let response = self
            .client
            .post(url)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&request)
            .send()
            .await
            .context("Failed to send request to Claude API")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!(
                "Claude API returned error {}: {}",
                status,
                if body.is_empty() {
                    "No error message provided"
                } else {
                    &body
                }
            );
        }

        let claude_response: ClaudeResponse = response
            .json()
            .await
            .context("Failed to parse Claude API response")?;

        let response_text = claude_response
            .content
            .first()
            .map(|c| c.text.as_str())
            .unwrap_or("");

        let json_start = response_text.find('[').unwrap_or(0);
        let json_end = response_text
            .rfind(']')
            .map(|i| i + 1)
            .unwrap_or(response_text.len());
        let json_str = &response_text[json_start..json_end];

        let translations: Vec<String> = serde_json::from_str(json_str)
            .with_context(|| format!("Failed to parse JSON array from response: {}", json_str))?;

        if translations.len() != texts.len() {
            anyhow::bail!(
                "Claude returned {} translations but expected {}. Response was: {}",
                translations.len(),
                texts.len(),
                response_text
            );
        }

        Ok(translations)
    }
}
