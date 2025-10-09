use anyhow::{Context, Result};
use librespot_core::spotify_id::SpotifyId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LyricLine {
    pub start_time_ms: u64,
    pub end_time_ms: u64,
    pub original_text: String,
    pub translated_text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslatedLyrics {
    pub translated_title: String,
    pub lines: Vec<LyricLine>,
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
    track_id: &SpotifyId,
) -> Result<Vec<LyricLine>> {
    let response = session
        .spclient()
        .get_lyrics(track_id)
        .await
        .context("Failed to fetch lyrics from Spotify")?;

    let lyrics_response: LyricsResponse =
        serde_json::from_slice(&response).context("Failed to parse lyrics response")?;

    if lyrics_response.lyrics.sync_type != "LINE_SYNCED" {
        anyhow::bail!("This track doesn't have time-synchronized lyrics");
    }

    let mut lyric_lines = Vec::new();
    let raw_lines = &lyrics_response.lyrics.lines;

    for (i, line) in raw_lines.iter().enumerate() {
        let start_time_ms: u64 = line
            .start_time_ms
            .parse()
            .context("Failed to parse start time")?;

        let end_time_ms: u64 = if let Some(end) = &line.end_time_ms {
            let parsed: u64 = end.parse().context("Failed to parse end time")?;
            if parsed > 0 {
                parsed
            } else if i + 1 < raw_lines.len() {
                raw_lines[i + 1]
                    .start_time_ms
                    .parse()
                    .context("Failed to parse next start time")?
            } else {
                start_time_ms + 3000
            }
        } else if i + 1 < raw_lines.len() {
            raw_lines[i + 1]
                .start_time_ms
                .parse()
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
