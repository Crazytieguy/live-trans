# Live Trans

Real-time translation of Spotify song lyrics. Display synchronized translations of foreign language songs as they play.

## Features

- Detects currently playing Spotify track
- Fetches time-synchronized lyrics from Spotify
- Translates lyrics to English using DeepL API
- Displays original and translated lyrics in real-time in your terminal
- Highlights current line based on playback position

## Prerequisites

- Spotify Premium account
- Rust toolchain (install from [rustup.rs](https://rustup.rs))
- Spotify Developer App credentials
- DeepL API key (free tier available)

## Setup

### 1. Get Spotify API Credentials

1. Go to [Spotify Developer Dashboard](https://developer.spotify.com/dashboard)
2. Create a new app
3. Note your `Client ID` and `Client Secret`
4. In app settings, add `http://localhost:8888/callback` as a Redirect URI

### 2. Get DeepL API Key

1. Sign up at [DeepL API](https://www.deepl.com/pro-api)
2. Get your free API key from the account page

### 3. Configure Environment Variables

Create a `.env` file in the project root:

```bash
cp .env.example .env
```

Edit `.env` and add your credentials:

```
SPOTIFY_CLIENT_ID=your_spotify_client_id_here
SPOTIFY_CLIENT_SECRET=your_spotify_client_secret_here
DEEPL_API_KEY=your_deepl_api_key_here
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

4. The app will now display synchronized lyrics with translations!

## How It Works

1. **Detection**: Uses Spotify Web API to detect currently playing track
2. **Lyrics**: Fetches time-synchronized lyrics via Spotify's internal lyrics API (using librespot)
3. **Translation**: Translates all lyrics using DeepL API when a new song starts
4. **Display**: Shows lyrics in real-time, highlighting the current line based on playback position

## Notes

- Requires Spotify Premium (for API access)
- Only works with songs that have time-synchronized lyrics on Spotify
- Lyrics are fetched via Spotify's internal API (use at your own risk)
- The app polls Spotify every 500ms for playback updates

## Troubleshooting

**No lyrics found:**
- Not all songs have synchronized lyrics on Spotify
- Try a different song

**DeepL API error:**
- Check your API key is correct
- Free tier has usage limits (500,000 characters/month)
- For paid API, use `https://api.deepl.com/v2/translate` instead of `https://api-free.deepl.com/v2/translate` in `src/translation.rs`

**Spotify authentication issues:**
- Make sure redirect URI is exactly `http://localhost:8888/callback`
- Check your Client ID and Secret are correct
- Try removing `.spotify_cache` file and re-authenticating

## Technical Details

- **Built with Rust 2024 edition** for the latest language features
- Uses latest stable versions of all dependencies (as of Oct 2025)
- Zero clippy warnings - clean, idiomatic Rust code
- Proper error handling throughout - no unwraps in production paths
- Environment variable support via dotenvy

## License

MIT
