# Live Trans

Real-time translation of Spotify song lyrics. Display synchronized translations of foreign language songs as they play.

## Features

- Detects currently playing Spotify track
- Fetches time-synchronized lyrics from Spotify
- Translates lyrics to English using Claude AI
- Displays original and translated lyrics in real-time in your terminal
- Highlights current line based on playback position

## Prerequisites

- Spotify Premium account
- Rust toolchain (install from [rustup.rs](https://rustup.rs))
- Spotify Developer App credentials
- Anthropic API key for Claude

## Setup

### 1. Get Spotify API Credentials

1. Go to [Spotify Developer Dashboard](https://developer.spotify.com/dashboard)
2. Create a new app
3. Note your `Client ID` and `Client Secret`
4. In app settings, add `http://127.0.0.1:8888/callback` as a Redirect URI

### 2. Get Anthropic API Key

1. Sign up at [Anthropic Console](https://console.anthropic.com/)
2. Get your API key from the account settings

### 3. Configure Environment Variables

Create a `.env` file in the project root:

```bash
cp .env.example .env
```

Edit `.env` and add your credentials:

```
SPOTIFY_CLIENT_ID=your_spotify_client_id_here
SPOTIFY_CLIENT_SECRET=your_spotify_client_secret_here
ANTHROPIC_API_KEY=your_anthropic_api_key_here
```

## Installation

```bash
cargo build --release
```

## Usage

1. Start playing a song on Spotify
2. Run the app:

```bash
cargo run --release
```

3. On first run, you'll be prompted to authorize the app:
   - A URL will be displayed in the terminal
   - Open it in your browser
   - Authorize the app
   - Copy the full redirect URL from your browser
   - Paste it back into the terminal
   - Your credentials will be cached for future runs

4. The app will now display synchronized lyrics with translations!

## How It Works

1. **Authentication**: OAuth tokens are cached locally for seamless re-authentication
2. **Detection**: Uses Spotify Web API to detect currently playing track
3. **Lyrics**: Fetches time-synchronized lyrics via librespot's SpClient API
4. **Translation**: Translates lyrics using Claude AI for high-quality, context-aware translations
5. **Caching**: Stores translated lyrics in-memory to avoid re-fetching/re-translating
6. **Display**: Real-time synchronized display with highlighted current line

## Notes

- Requires Spotify Premium
- Only works with songs that have time-synchronized lyrics
- Lyrics are fetched via librespot (unofficial but widely used)
- OAuth tokens are cached - no need to re-authenticate each time
- Translated lyrics cached in-memory per session - replay songs without re-fetching
- Polls Spotify every 500ms for smooth synchronization

## Troubleshooting

**No lyrics found:**
- Not all songs have synchronized lyrics on Spotify
- Try a different song

**Claude API error:**
- Check your API key is correct in the `.env` file
- Ensure you have credits available in your Anthropic account
- Claude provides superior translation quality for song lyrics, understanding poetic and cultural nuances

**Spotify authentication issues:**
- Make sure redirect URI is exactly `http://127.0.0.1:8888/callback` (use IP, not "localhost")
- Check your Client ID and Secret are correct
- Try removing `.spotify_token_cache.json` file and re-authenticating

## Technical Details

### Code Quality
- **Rust 2024 edition** - Latest language features and improvements
- **Zero clippy warnings** - Clean, idiomatic Rust throughout
- **Type-safe** - Uses `SpotifyId` type for proper track identification
- **No unwraps** - Proper error handling with contextual messages
- **Latest dependencies** - All crates updated to current stable versions

### Architecture
- **Official APIs** - Uses librespot's `SpClient::get_lyrics()` instead of manual HTTP
- **Smart caching** - OAuth tokens cached on disk, lyrics and translations in-memory
- **Auto token refresh** - Automatically refreshes expired OAuth tokens
- **Efficient polling** - 500ms update interval for smooth synchronization
- **Clean separation** - Modular design: spotify, lyrics, translation, display

## License

MIT
