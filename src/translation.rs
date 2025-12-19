use crate::lyrics::{LyricLine, TranslatedLyrics};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug)]
pub enum TranslationError {
    InvalidApiKey,
    InsufficientCredits,
    ContentPolicy,
    Other(String),
}

impl std::fmt::Display for TranslationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TranslationError::InvalidApiKey => write!(f, "Invalid API key"),
            TranslationError::InsufficientCredits => write!(f, "Insufficient credits"),
            TranslationError::ContentPolicy => write!(f, "Content policy violation"),
            TranslationError::Other(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for TranslationError {}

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
    system: String,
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
    pub fn new(api_key: String) -> Self {
        Translator {
            api_key,
            client: reqwest::Client::new(),
        }
    }

    pub async fn translate_lyrics(
        &self,
        title: &str,
        lyrics: &[LyricLine],
    ) -> Result<TranslatedLyrics> {
        if lyrics.is_empty() {
            return Ok(TranslatedLyrics {
                translated_title: title.to_string(),
                lines: Vec::new(),
            });
        }

        let mut texts: Vec<String> = vec![title.to_string()];
        texts.extend(lyrics.iter().map(|line| line.original_text.clone()));

        let translated_texts = self
            .translate_batch(&texts)
            .await
            .context("Failed to translate lyrics")?;

        let translated_title = translated_texts
            .first()
            .context("No translated title returned")?
            .clone();

        let result: Vec<LyricLine> = lyrics
            .iter()
            .zip(translated_texts.iter().skip(1))
            .map(|(line, translation)| LyricLine {
                start_time_ms: line.start_time_ms,
                end_time_ms: line.end_time_ms,
                original_text: line.original_text.clone(),
                translated_text: Some(translation.clone()),
            })
            .collect();

        Ok(TranslatedLyrics {
            translated_title,
            lines: result,
        })
    }

    async fn translate_batch(&self, texts: &[String]) -> Result<Vec<String>> {
        let url = "https://api.anthropic.com/v1/messages";

        let numbered_lines: Vec<String> = texts
            .iter()
            .enumerate()
            .map(|(i, text)| format!("{}. {}", i + 1, text))
            .collect();

        let lyrics_text = numbered_lines.join("\n");

        let system = "You are a real-time lyrics translator for a personal music player application. Your purpose is to translate song lyrics that are being displayed as synchronized subtitles while the user listens to music on their licensed Spotify Premium account. This is analogous to how streaming services provide subtitles for foreign language films - you are providing an accessibility feature for personal, real-time comprehension. Always provide complete translations.".to_string();

        let prompt = format!(
            "Translate this song title and lyrics to English. Line 1 is the title. Maintain poetic flow and emotional tone. Return a JSON array with exactly {} translations (one for the title, then one for each lyric line). For empty lines or music symbols, return an empty string. Format: [\"title translation\", \"lyric1 translation\", \"lyric2 translation\", ...]\n\nTitle and Lyrics:\n{}",
            texts.len(),
            lyrics_text
        );

        let request = ClaudeRequest {
            model: "claude-sonnet-4-5-20250929".to_string(),
            max_tokens: 4096,
            system,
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

            let translation_error = if status.as_u16() == 401 {
                TranslationError::InvalidApiKey
            } else if status.as_u16() == 429
                || body.contains("insufficient")
                || body.contains("credit")
            {
                TranslationError::InsufficientCredits
            } else if status.as_u16() == 400 && body.contains("content_policy") {
                TranslationError::ContentPolicy
            } else if !body.is_empty() {
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(&body) {
                    let msg = json
                        .get("error")
                        .and_then(|e| e.get("message"))
                        .and_then(|m| m.as_str())
                        .unwrap_or(&body)
                        .to_string();
                    TranslationError::Other(msg)
                } else {
                    TranslationError::Other(body)
                }
            } else {
                TranslationError::Other("No error message provided".to_string())
            };

            return Err(anyhow::Error::new(translation_error));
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
