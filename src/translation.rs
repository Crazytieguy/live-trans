use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::env;
use crate::lyrics::LyricLine;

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
            .context("DEEPL_API_KEY not found in environment")?;

        Ok(Translator {
            api_key,
            client: reqwest::Client::new(),
        })
    }

    pub async fn translate_lyrics(&self, lyrics: &[LyricLine]) -> Result<Vec<LyricLine>> {
        let texts: Vec<String> = lyrics.iter()
            .map(|line| line.original_text.clone())
            .collect();

        if texts.is_empty() {
            return Ok(Vec::new());
        }

        let translated_texts = self.translate_batch(&texts).await?;

        let mut result = Vec::new();
        for (i, line) in lyrics.iter().enumerate() {
            let mut new_line = line.clone();
            new_line.translated_text = translated_texts.get(i).cloned();
            result.push(new_line);
        }

        Ok(result)
    }

    async fn translate_batch(&self, texts: &[String]) -> Result<Vec<String>> {
        let url = "https://api-free.deepl.com/v2/translate";

        let request = DeepLRequest {
            text: texts.to_vec(),
            target_lang: "EN".to_string(),
        };

        let response = self.client
            .post(url)
            .header("Authorization", format!("DeepL-Auth-Key {}", self.api_key))
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("DeepL API error ({}): {}", status, body);
        }

        let deepl_response: DeepLResponse = response.json().await?;

        Ok(deepl_response.translations.into_iter()
            .map(|t| t.text)
            .collect())
    }
}
