mod spotify;
mod lyrics;
mod translation;
mod display;

use anyhow::Result;
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let spotify = spotify::SpotifyClient::new().await?;
    let translator = translation::Translator::new()?;
    let mut display = display::Display::new()?;

    let mut current_track_id: Option<String> = None;
    let mut current_lyrics: Option<Vec<lyrics::LyricLine>> = None;

    loop {
        match spotify.get_currently_playing().await {
            Ok(Some(playing)) => {
                if Some(&playing.track_id) != current_track_id.as_ref() {
                    current_track_id = Some(playing.track_id.clone());

                    display.show_loading(&playing.track_name, &playing.artist_name)?;

                    match lyrics::fetch_lyrics(&spotify.session, &playing.track_id).await {
                        Ok(lyric_lines) => {
                            let translated = translator.translate_lyrics(&lyric_lines).await?;
                            current_lyrics = Some(translated);
                        }
                        Err(e) => {
                            display.show_error(&format!("Failed to fetch lyrics: {}", e))?;
                            current_lyrics = None;
                        }
                    }
                }

                if let Some(lyrics) = &current_lyrics {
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
                current_lyrics = None;
            }
            Err(e) => {
                display.show_error(&format!("Spotify error: {}", e))?;
            }
        }

        sleep(Duration::from_millis(500)).await;
    }
}
