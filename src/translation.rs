use crate::lyrics::LyricLine;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::env;

pub struct Translator {
    api_key: String,
    client: reqwest::Client,
}

#[derive(Debug, Serialize)]
struct DeepLRequest {
    text: Vec<String>,
    target_lang: String,
}

#[derive(Debug, Deserialize)]
struct DeepLResponse {
    translations: Vec<Translation>,
}

#[derive(Debug, Deserialize)]
struct Translation {
    text: String,
}

impl Translator {
    pub fn new() -> Result<Self> {
        let api_key = env::var("DEEPL_API_KEY")
            .context("DEEPL_API_KEY not found. Please set it in .env file")?;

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
        let url = "https://api-free.deepl.com/v2/translate";

        let request = DeepLRequest {
            text: texts.to_vec(),
            target_lang: "EN".to_string(),
        };

        let response = self
            .client
            .post(url)
            .header("Authorization", format!("DeepL-Auth-Key {}", self.api_key))
            .json(&request)
            .send()
            .await
            .context("Failed to send request to DeepL API")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!(
                "DeepL API returned error {}: {}",
                status,
                if body.is_empty() {
                    "No error message provided"
                } else {
                    &body
                }
            );
        }

        let deepl_response: DeepLResponse = response
            .json()
            .await
            .context("Failed to parse DeepL API response")?;

        Ok(deepl_response
            .translations
            .into_iter()
            .map(|t| t.text)
            .collect())
    }
}
