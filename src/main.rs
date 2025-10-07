mod spotify;
mod lyrics;
mod translation;
mod display;

use anyhow::Result;
use librespot_core::spotify_id::SpotifyId;
use std::collections::HashMap;
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    println!("🎵 Live Trans - Real-time Spotify Lyrics Translation");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    let spotify = spotify::SpotifyClient::new().await?;
    let translator = translation::Translator::new()?;
    let mut display = display::Display::new()?;

    let mut current_track_id: Option<SpotifyId> = None;
    let mut lyrics_cache: HashMap<SpotifyId, Vec<lyrics::LyricLine>> = HashMap::new();

    loop {
        match spotify.get_currently_playing().await {
            Ok(Some(playing)) => {
                if Some(playing.track_id) != current_track_id {
                    current_track_id = Some(playing.track_id);

                    display.show_loading(&playing.track_name, &playing.artist_name)?;

                    let translated_lyrics = if let Some(cached) = lyrics_cache.get(&playing.track_id) {
                        cached.clone()
                    } else {
                        match lyrics::fetch_lyrics(&spotify.session, &playing.track_id).await {
                            Ok(lyric_lines) => {
                                match translator.translate_lyrics(&lyric_lines).await {
                                    Ok(translated) => {
                                        lyrics_cache.insert(playing.track_id, translated.clone());
                                        translated
                                    }
                                    Err(e) => {
                                        display.show_error(&format!(
                                            "Translation failed: {}",
                                            e
                                        ))?;
                                        sleep(Duration::from_secs(2)).await;
                                        continue;
                                    }
                                }
                            }
                            Err(e) => {
                                display.show_error(&format!(
                                    "No synchronized lyrics available for this track\n{}",
                                    if e.to_string().contains("time-synchronized") {
                                        "Try playing a different song with synced lyrics"
                                    } else {
                                        "Check your connection and try again"
                                    }
                                ))?;
                                sleep(Duration::from_secs(2)).await;
                                continue;
                            }
                        }
                    };

                    display.update(
                        &playing.track_name,
                        &playing.artist_name,
                        &translated_lyrics,
                        playing.progress_ms,
                    )?;
                } else if let Some(lyrics) = lyrics_cache.get(&playing.track_id) {
                    display.update(
                        &playing.track_name,
                        &playing.artist_name,
                        lyrics,
                        playing.progress_ms,
                    )?;
                }
            }
            Ok(None) => {
                display.show_idle()?;
                current_track_id = None;
            }
            Err(e) => {
                display.show_error(&format!("Spotify error: {}", e))?;
            }
        }

        sleep(Duration::from_millis(500)).await;
    }
}
