use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct LyricLine {
    pub start_time_ms: u64,
    pub end_time_ms: u64,
    pub original_text: String,
    pub translated_text: Option<String>,
}

#[derive(Debug, Deserialize)]
struct LyricsResponse {
    lyrics: LyricsData,
}

#[derive(Debug, Deserialize)]
struct LyricsData {
    #[serde(rename = "syncType")]
    sync_type: String,
    lines: Vec<LyricLineRaw>,
}

#[derive(Debug, Deserialize)]
struct LyricLineRaw {
    #[serde(rename = "startTimeMs")]
    start_time_ms: String,
    words: String,
    #[serde(rename = "endTimeMs")]
    end_time_ms: Option<String>,
}

pub async fn fetch_lyrics(
    session: &librespot_core::Session,
    track_id: &str,
) -> Result<Vec<LyricLine>> {
    let token = session.token_provider().get_token("playlist-read").await?;
    let access_token = token.access_token;

    let track_id = track_id.replace("spotify:track:", "");

    let url = format!(
        "https://spclient.wg.spotify.com/color-lyrics/v2/track/{}?format=json&vocalRemoval=false",
        track_id
    );

    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .header("app-platform", "WebPlayer")
        .header("authorization", format!("Bearer {}", access_token))
        .send()
        .await?;

    if !response.status().is_success() {
        anyhow::bail!("Failed to fetch lyrics: HTTP {}", response.status());
    }

    let lyrics_response: LyricsResponse = response.json().await?;

    if lyrics_response.lyrics.sync_type != "LINE_SYNCED" {
        anyhow::bail!("Lyrics are not time-synchronized");
    }

    let mut lyric_lines = Vec::new();
    let raw_lines = &lyrics_response.lyrics.lines;

    for (i, line) in raw_lines.iter().enumerate() {
        let start_time_ms: u64 = line.start_time_ms.parse()
            .context("Failed to parse start time")?;

        let end_time_ms: u64 = if let Some(end) = &line.end_time_ms {
            end.parse().context("Failed to parse end time")?
        } else if i + 1 < raw_lines.len() {
            raw_lines[i + 1].start_time_ms.parse()
                .context("Failed to parse next start time")?
        } else {
            start_time_ms + 3000
        };

        lyric_lines.push(LyricLine {
            start_time_ms,
            end_time_ms,
            original_text: line.words.clone(),
            translated_text: None,
        });
    }

    Ok(lyric_lines)
}
