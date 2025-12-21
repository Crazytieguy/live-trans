use crate::lyrics::LyricLine;
use anyhow::Result;
use crossterm::{
    cursor, execute,
    style::{Color, Print, ResetColor, SetForegroundColor, Stylize},
    terminal::{self, ClearType},
};
use std::io::{Write, stdout};

// 256-color palette for broad terminal compatibility
const COLOR_CYAN: Color = Color::AnsiValue(37);    // Cyan
const COLOR_YELLOW: Color = Color::AnsiValue(220); // Gold/Yellow
const COLOR_RED: Color = Color::AnsiValue(196);    // Bright red
const COLOR_DIM: Color = Color::AnsiValue(243);    // Dark gray
const COLOR_MUTED: Color = Color::AnsiValue(250);  // Light gray

pub struct Display {
    last_current_index: Option<usize>,
}

impl Display {
    pub fn new() -> Result<Self> {
        execute!(stdout(), terminal::Clear(ClearType::All), cursor::Hide)?;
        Ok(Display {
            last_current_index: None,
        })
    }

    fn clear_screen(&self) -> Result<()> {
        execute!(
            stdout(),
            terminal::Clear(ClearType::All),
            terminal::Clear(ClearType::Purge),
            cursor::MoveTo(0, 0)
        )?;
        Ok(())
    }

    pub fn show_loading_from_cache(&mut self, track_name: &str, artist_name: &str) -> Result<()> {
        self.clear_screen()?;
        execute!(
            stdout(),
            SetForegroundColor(COLOR_CYAN),
            Print(format!("♪ {} - {}\n", track_name, artist_name)),
            ResetColor,
            Print("\n✓ Loading from cache...\n")
        )?;
        stdout().flush()?;
        Ok(())
    }

    pub fn show_fetching_lyrics(&mut self, track_name: &str, artist_name: &str) -> Result<()> {
        self.clear_screen()?;
        execute!(
            stdout(),
            SetForegroundColor(COLOR_CYAN),
            Print(format!("♪ {} - {}\n", track_name, artist_name)),
            ResetColor,
            Print("\n⏳ Fetching lyrics from Spotify...\n")
        )?;
        stdout().flush()?;
        Ok(())
    }

    pub fn show_translating(&mut self, track_name: &str, artist_name: &str) -> Result<()> {
        self.clear_screen()?;
        execute!(
            stdout(),
            SetForegroundColor(COLOR_CYAN),
            Print(format!("♪ {} - {}\n", track_name, artist_name)),
            ResetColor,
            Print("\n✓ Lyrics fetched\n"),
            Print("🤖 Translating with Claude AI...\n")
        )?;
        stdout().flush()?;
        Ok(())
    }

    pub fn show_idle(&mut self) -> Result<()> {
        self.clear_screen()?;
        execute!(
            stdout(),
            SetForegroundColor(COLOR_DIM),
            Print("⏸  No song currently playing\n"),
            Print("   Start playing a song on Spotify to see lyrics...\n"),
            ResetColor
        )?;
        stdout().flush()?;
        Ok(())
    }

    pub fn show_error(&mut self, message: &str) -> Result<()> {
        self.clear_screen()?;
        execute!(
            stdout(),
            SetForegroundColor(COLOR_RED),
            Print("✗ "),
            Print(message),
            Print("\n"),
            ResetColor
        )?;
        stdout().flush()?;
        Ok(())
    }

    pub fn update(
        &mut self,
        track_name: &str,
        translated_title: &str,
        artist_name: &str,
        lyrics: &[LyricLine],
        progress_ms: u64,
    ) -> Result<()> {
        let current_index = lyrics
            .iter()
            .position(|line| progress_ms >= line.start_time_ms && progress_ms < line.end_time_ms);

        if current_index == self.last_current_index && self.last_current_index.is_some() {
            return Ok(());
        }

        self.last_current_index = current_index;
        self.clear_screen()?;

        execute!(
            stdout(),
            SetForegroundColor(COLOR_CYAN),
            Print(format!("♪ {} - {}\n", track_name, artist_name)),
            Print(format!("  {}\n", translated_title)),
            Print("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n\n"),
            ResetColor
        )?;

        let (start_index, end_index) =
            self.calculate_window(current_index, lyrics.len(), progress_ms, lyrics);

        let all_lyrics_past = lyrics
            .last()
            .is_some_and(|last| progress_ms > last.end_time_ms);

        for (i, line) in lyrics[start_index..end_index].iter().enumerate() {
            let absolute_index = start_index + i;
            let is_current = Some(absolute_index) == current_index;

            let is_past = if all_lyrics_past {
                true
            } else {
                current_index.is_some_and(|curr| absolute_index < curr)
            };

            self.render_line(line, is_current, is_past)?;
        }

        stdout().flush()?;
        Ok(())
    }

    fn calculate_window(
        &self,
        current_index: Option<usize>,
        total_lines: usize,
        progress_ms: u64,
        lyrics: &[LyricLine],
    ) -> (usize, usize) {
        if let Some(idx) = current_index {
            let start = idx.saturating_sub(2);
            let end = (idx + 5).min(total_lines);
            (start, end)
        } else if let Some(last_line) = lyrics.last() {
            if progress_ms > last_line.end_time_ms {
                let start = total_lines.saturating_sub(7);
                (start, total_lines)
            } else {
                (0, total_lines.min(7))
            }
        } else {
            (0, total_lines.min(7))
        }
    }

    fn render_line(&self, line: &LyricLine, is_current: bool, is_past: bool) -> Result<()> {
        let translated = line.translated_text.as_deref().unwrap_or("...");

        if is_current {
            execute!(
                stdout(),
                SetForegroundColor(COLOR_YELLOW),
                Print("► ".bold()),
                Print(line.original_text.as_str().bold()),
                Print("\n  "),
                Print(translated.bold()),
                Print("\n\n"),
                ResetColor
            )?;
        } else if is_past {
            execute!(
                stdout(),
                SetForegroundColor(COLOR_DIM),
                Print(format!("  {}\n  {}\n\n", line.original_text, translated)),
                ResetColor
            )?;
        } else {
            execute!(
                stdout(),
                SetForegroundColor(COLOR_MUTED),
                Print(format!("  {}\n  {}\n\n", line.original_text, translated)),
                ResetColor
            )?;
        }
        Ok(())
    }
}

impl Drop for Display {
    fn drop(&mut self) {
        let _ = execute!(stdout(), cursor::Show, terminal::Clear(ClearType::All));
    }
}
