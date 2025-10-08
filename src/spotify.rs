use anyhow::{Context, Result, anyhow};
use librespot_core::spotify_id::SpotifyId;
use rspotify::scopes;
use rspotify::{
    AuthCodeSpotify, Credentials, OAuth, Token,
    model::{CurrentlyPlayingContext, PlayableItem},
    prelude::*,
};
use std::env;

pub struct CurrentlyPlaying {
    pub track_id: SpotifyId,
    pub track_name: String,
    pub artist_name: String,
    pub progress_ms: u64,
}

pub struct SpotifyClient {
    client: AuthCodeSpotify,
    pub session: librespot_core::Session,
}

impl SpotifyClient {
    pub async fn new() -> Result<Self> {
        let client_id = env::var("SPOTIFY_CLIENT_ID")
            .context("SPOTIFY_CLIENT_ID not found. Please set it in .env file")?;
        let client_secret = env::var("SPOTIFY_CLIENT_SECRET")
            .context("SPOTIFY_CLIENT_SECRET not found. Please set it in .env file")?;

        let creds = Credentials::new(&client_id, &client_secret);

        let oauth = OAuth {
            redirect_uri: "http://127.0.0.1:8888/callback".to_string(),
            scopes: scopes!(
                "user-read-currently-playing",
                "user-read-playback-state",
                "streaming"
            ),
            ..Default::default()
        };

        let config = rspotify::Config {
            token_cached: true,
            token_refreshing: true,
            cache_path: std::path::PathBuf::from(".spotify_token_cache.json"),
            ..Default::default()
        };

        let spotify = AuthCodeSpotify::with_config(creds, oauth, config);

        let cached_token = spotify.read_token_cache(false).await.ok().flatten();

        let token = if let Some(token) = cached_token {
            println!("✓ Using cached Spotify credentials\n");
            *spotify.token.lock().await.expect("Token lock poisoned") = Some(token.clone());
            token
        } else {
            let url = spotify.get_authorize_url(false)?;
            println!("\n🎵 Spotify Authorization Required");
            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
            println!("Please visit: {}", url);
            println!();

            let code = Self::get_auth_code_from_user()?;
            spotify
                .request_token(&code)
                .await
                .context("Failed to authenticate with Spotify. Please check your credentials")?;

            spotify.write_token_cache().await?;

            spotify
                .token
                .lock()
                .await
                .expect("Token lock poisoned")
                .clone()
                .ok_or_else(|| anyhow!("Token not available after authentication"))?
        };

        let session = Self::create_librespot_session(&token)
            .await
            .context("Failed to create librespot session")?;

        println!("✓ Successfully authenticated!\n");

        Ok(SpotifyClient {
            client: spotify,
            session,
        })
    }

    fn get_auth_code_from_user() -> Result<String> {
        println!("After authorizing, paste the full redirect URL here:");
        print!("> ");
        use std::io::Write;
        std::io::stdout().flush()?;

        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;

        let url = input.trim();
        let code = url
            .split("code=")
            .nth(1)
            .and_then(|s| s.split('&').next())
            .context(
                "Failed to extract code from URL. Make sure you pasted the full redirect URL",
            )?;

        Ok(code.to_string())
    }

    async fn create_librespot_session(token: &Token) -> Result<librespot_core::Session> {
        let access_token = token.access_token.clone();

        let session_config = librespot_core::config::SessionConfig::default();
        let credentials =
            librespot_core::authentication::Credentials::with_access_token(access_token);

        let session = librespot_core::Session::new(session_config, None);
        session.connect(credentials, false).await?;

        Ok(session)
    }

    pub async fn get_currently_playing(&self) -> Result<Option<CurrentlyPlaying>> {
        if self
            .client
            .token
            .lock()
            .await
            .expect("Token lock poisoned")
            .is_none()
        {
            anyhow::bail!("Not authenticated");
        }

        let currently_playing: Option<CurrentlyPlayingContext> =
            self.client.current_playing(None, None::<Vec<_>>).await?;

        if let Some(context) = currently_playing
            && context.is_playing
            && let Some(PlayableItem::Track(track)) = context.item
        {
            let track_uri = track.id.context("Track has no ID")?.uri();

            let track_id =
                SpotifyId::from_uri(&track_uri).context("Failed to parse Spotify track ID")?;

            let progress_ms = context
                .progress
                .context("No progress information available")?
                .num_milliseconds() as u64;

            return Ok(Some(CurrentlyPlaying {
                track_id,
                track_name: track.name,
                artist_name: track
                    .artists
                    .first()
                    .map(|a| a.name.clone())
                    .unwrap_or_else(|| "Unknown Artist".to_string()),
                progress_ms,
            }));
        }

        Ok(None)
    }
}
