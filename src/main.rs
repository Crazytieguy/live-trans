mod config;
mod display;
mod lyrics;
mod spotify;
mod translation;

use anyhow::Result;
use clap::Parser;
use librespot_core::spotify_id::SpotifyId;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Parser)]
#[command(name = "live-trans")]
#[command(version)]
#[command(about = "Real-time translation of Spotify song lyrics", long_about = None)]
struct Cli {
    #[arg(
        long,
        help = "Anthropic API key (if not set, will prompt or use cached)"
    )]
    api_key: Option<String>,
}

fn get_cache_path(cache_dir: &std::path::Path) -> PathBuf {
    cache_dir.join("lyrics_translation_cache.json")
}

fn load_lyrics_cache(cache_dir: &std::path::Path) -> HashMap<String, lyrics::TranslatedLyrics> {
    let cache_path = get_cache_path(cache_dir);
    if cache_path.exists()
        && let Ok(contents) = fs::read_to_string(&cache_path)
        && let Ok(cache) = serde_json::from_str(&contents)
    {
        return cache;
    }
    HashMap::new()
}

fn save_lyrics_cache(
    cache_dir: &std::path::Path,
    cache: &HashMap<String, lyrics::TranslatedLyrics>,
) {
    let cache_path = get_cache_path(cache_dir);
    if let Ok(json) = serde_json::to_string_pretty(cache) {
        let _ = fs::write(cache_path, json);
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    println!("🎵 Live Trans - Real-time Spotify Lyrics Translation");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    let mut app_config = config::AppConfig::load(cli.api_key)?;
    let cache_dir = app_config.cache_dir().to_path_buf();

    let spotify = spotify::SpotifyClient::new(&cache_dir).await?;
    let mut translator = translation::Translator::new(app_config.anthropic_api_key().to_string());
    let mut display = display::Display::new()?;

    let mut current_track_id: Option<SpotifyId> = None;
    let disk_cache = load_lyrics_cache(&cache_dir);

    let mut lyrics_cache: HashMap<SpotifyId, lyrics::TranslatedLyrics> = disk_cache
        .into_iter()
        .filter_map(|(k, v)| SpotifyId::from_uri(&k).ok().map(|id| (id, v)))
        .collect();

    let mut last_playing: Option<spotify::CurrentlyPlaying> = None;

    loop {
        match spotify.get_currently_playing().await {
            Ok(Some(playing)) => {
                if Some(playing.track_id) != current_track_id {
                    current_track_id = Some(playing.track_id);

                    if lyrics_cache.contains_key(&playing.track_id) {
                        display
                            .show_loading_from_cache(&playing.track_name, &playing.artist_name)?;
                    } else {
                        display.show_fetching_lyrics(&playing.track_name, &playing.artist_name)?;
                    }

                    if let std::collections::hash_map::Entry::Vacant(e) =
                        lyrics_cache.entry(playing.track_id)
                    {
                        match lyrics::fetch_lyrics(&spotify.session, &playing.track_id).await {
                            Ok(lyric_lines) => {
                                display
                                    .show_translating(&playing.track_name, &playing.artist_name)?;

                                match translator
                                    .translate_lyrics(&playing.track_name, &lyric_lines)
                                    .await
                                {
                                    Ok(translated) => {
                                        e.insert(translated.clone());

                                        let disk_cache: HashMap<String, lyrics::TranslatedLyrics> =
                                            lyrics_cache
                                                .iter()
                                                .map(|(id, lyrics)| {
                                                    (
                                                        id.to_uri().unwrap_or_default(),
                                                        lyrics.clone(),
                                                    )
                                                })
                                                .collect();
                                        save_lyrics_cache(&cache_dir, &disk_cache);
                                    }
                                    Err(e) => {
                                        if let Some(translation_err) =
                                            e.downcast_ref::<translation::TranslationError>()
                                        {
                                            match translation_err {
                                                translation::TranslationError::InvalidApiKey => {
                                                    display.show_error("Invalid API key")?;
                                                    sleep(Duration::from_secs(1)).await;

                                                    app_config.reprompt_api_key()?;
                                                    translator = translation::Translator::new(app_config.anthropic_api_key().to_string());

                                                    display.show_translating(&playing.track_name, &playing.artist_name)?;
                                                    continue;
                                                }
                                                translation::TranslationError::InsufficientCredits => {
                                                    display.show_error(
                                                        "Insufficient Anthropic API credits\nAdd credits at: https://console.anthropic.com/settings/billing"
                                                    )?;
                                                    sleep(Duration::from_secs(3)).await;
                                                    continue;
                                                }
                                                translation::TranslationError::ContentPolicy => {
                                                    display.show_error(
                                                        "Content policy violation\nThis song's lyrics may contain restricted content"
                                                    )?;
                                                    sleep(Duration::from_secs(2)).await;
                                                    continue;
                                                }
                                                translation::TranslationError::Other(msg) => {
                                                    display.show_error(&format!("Translation failed: {}", msg))?;
                                                    sleep(Duration::from_secs(2)).await;
                                                    continue;
                                                }
                                            }
                                        } else {
                                            display.show_error(&format!(
                                                "Translation failed: {:#}",
                                                e
                                            ))?;
                                            sleep(Duration::from_secs(2)).await;
                                            continue;
                                        }
                                    }
                                }
                            }
                            Err(e) => {
                                let error_str = e.to_string();
                                let message = if error_str.contains("time-synchronized") {
                                    "No synchronized lyrics available for this track\nTry playing a different song"
                                } else if error_str.contains("Failed to fetch") {
                                    "Could not fetch lyrics from Spotify\nThis may be a temporary issue - try again later"
                                } else {
                                    "Lyrics unavailable for this track"
                                };
                                display.show_error(message)?;
                                sleep(Duration::from_secs(2)).await;
                                continue;
                            }
                        }
                    }
                }

                if let Some(lyrics) = lyrics_cache.get(&playing.track_id) {
                    display.update(
                        &playing.track_name,
                        &lyrics.translated_title,
                        &playing.artist_name,
                        &lyrics.lines,
                        playing.progress_ms,
                    )?;
                }

                last_playing = Some(playing);
            }
            Ok(None) => {
                if let Some(ref last) = last_playing {
                    if let Some(lyrics) = lyrics_cache.get(&last.track_id) {
                        display.update(
                            &last.track_name,
                            &lyrics.translated_title,
                            &last.artist_name,
                            &lyrics.lines,
                            last.progress_ms,
                        )?;
                    }
                } else {
                    display.show_idle()?;
                    current_track_id = None;
                }
            }
            Err(e) => {
                display.show_error(&format!("Spotify error: {}", e))?;
            }
        }

        sleep(Duration::from_millis(500)).await;
    }
}
