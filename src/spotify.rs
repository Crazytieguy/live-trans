use anyhow::{anyhow, Context, Result};
use rspotify::{
    model::{CurrentlyPlayingContext, PlayableItem},
    prelude::*,
    AuthCodeSpotify, Credentials, OAuth, Token,
};
use rspotify::scopes;
use std::env;

pub struct CurrentlyPlaying {
    pub track_id: String,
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
            .context("SPOTIFY_CLIENT_ID not found in environment")?;
        let client_secret = env::var("SPOTIFY_CLIENT_SECRET")
            .context("SPOTIFY_CLIENT_SECRET not found in environment")?;

        let creds = Credentials::new(&client_id, &client_secret);

        let oauth = OAuth {
            redirect_uri: "http://localhost:8888/callback".to_string(),
            scopes: scopes!("user-read-currently-playing", "user-read-playback-state"),
            ..Default::default()
        };

        let spotify = AuthCodeSpotify::new(creds, oauth);

        let url = spotify.get_authorize_url(false)?;
        println!("\n🎵 Please authorize this app by visiting:\n\n{}\n", url);

        let code = Self::get_auth_code_from_user()?;
        spotify.request_token(&code).await?;

        let token = spotify
            .token
            .lock()
            .await
            .expect("Token lock poisoned")
            .clone()
            .ok_or_else(|| anyhow!("Token not available after authentication"))?;
        let session = Self::create_librespot_session(&token).await?;

        Ok(SpotifyClient {
            client: spotify,
            session,
        })
    }

    fn get_auth_code_from_user() -> Result<String> {
        println!("After authorizing, paste the full redirect URL here:");
        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;

        let url = input.trim();
        let code = url
            .split("code=")
            .nth(1)
            .and_then(|s| s.split('&').next())
            .context("Failed to extract code from URL")?;

        Ok(code.to_string())
    }

    async fn create_librespot_session(token: &Token) -> Result<librespot_core::Session> {
        let access_token = token.access_token.clone();

        let session_config = librespot_core::config::SessionConfig::default();
        let credentials = librespot_core::authentication::Credentials::with_access_token(access_token);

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

        match currently_playing {
            Some(context) if context.is_playing => {
                if let Some(PlayableItem::Track(track)) = context.item {
                    let track_id = track.id.context("Track has no ID")?.to_string();
                    let progress_ms = context.progress.context("No progress info")?.num_milliseconds() as u64;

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
            }
            _ => {}
        }

        Ok(None)
    }
}
