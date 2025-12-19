use anyhow::{Context, Result, anyhow};
use librespot_core::spotify_id::SpotifyId;
use rspotify::scopes;
use rspotify::{
    AuthCodeSpotify, Credentials, OAuth, Token,
    model::{CurrentlyPlayingContext, PlayableItem},
    prelude::*,
};
use std::sync::{Arc, Mutex};
use tiny_http::{Response, Server};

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
    pub async fn new(cache_dir: &std::path::Path) -> Result<Self> {
        let client_id = "550321b021d1484ba7cf0e0034d82081";
        let client_secret = "a1873fa5b66b45939516725e1f2318e5";

        let creds = Credentials::new(client_id, client_secret);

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
            cache_path: cache_dir.join("spotify_token_cache.json"),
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
            println!("Opening browser for authorization...");

            let code = Self::get_auth_code_with_callback(&url)?;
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

    fn get_auth_code_with_callback(auth_url: &str) -> Result<String> {
        webbrowser::open(auth_url)
            .context("Failed to open browser. Please visit the URL manually")?;

        let server = Server::http("127.0.0.1:8888")
            .map_err(|e| anyhow!("Failed to start local server on port 8888: {}", e))?;

        let code = Arc::new(Mutex::new(None::<String>));
        let code_clone = Arc::clone(&code);

        println!("Waiting for authorization...");

        for request in server.incoming_requests() {
            let url = request.url().to_string();

            if url.starts_with("/callback") {
                let mut found_code = false;

                if let Some(query) = url.split('?').nth(1) {
                    for param in query.split('&') {
                        if let Some(value) = param.strip_prefix("code=") {
                            *code_clone.lock().unwrap() = Some(value.to_string());
                            found_code = true;
                            break;
                        }
                    }
                }

                let response_html = if found_code {
                    r#"
                        <!DOCTYPE html>
                        <html>
                        <head><title>Authorization Successful</title></head>
                        <body style="font-family: sans-serif; text-align: center; padding: 50px;">
                            <h1>✓ Authorization Successful!</h1>
                            <p>You can close this window and return to the terminal.</p>
                        </body>
                        </html>
                    "#
                } else {
                    r#"
                        <!DOCTYPE html>
                        <html>
                        <head><title>Authorization Failed</title></head>
                        <body style="font-family: sans-serif; text-align: center; padding: 50px;">
                            <h1>✗ Authorization Failed</h1>
                            <p>No authorization code received. Please try again.</p>
                        </body>
                        </html>
                    "#
                };

                let _ = request.respond(
                    Response::from_string(response_html).with_header(
                        tiny_http::Header::from_bytes(
                            &b"Content-Type"[..],
                            &b"text/html; charset=utf-8"[..],
                        )
                        .unwrap(),
                    ),
                );
                break;
            }
        }

        code.lock()
            .unwrap()
            .clone()
            .context("Authorization failed: no code received")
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
