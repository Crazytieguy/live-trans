use anyhow::Result;
use crossterm::{
    cursor,
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor, Stylize},
    terminal::{self, ClearType},
};
use std::io::{stdout, Write};
use crate::lyrics::LyricLine;

pub struct Display {
    last_current_index: Option<usize>,
}

impl Display {
    pub fn new() -> Result<Self> {
        terminal::enable_raw_mode()?;
        execute!(stdout(), terminal::Clear(ClearType::All), cursor::Hide)?;
        Ok(Display {
            last_current_index: None,
        })
    }

    fn clear_screen(&self) -> Result<()> {
        execute!(stdout(), terminal::Clear(ClearType::All), cursor::MoveTo(0, 0))?;
        Ok(())
    }

    pub fn show_loading(&mut self, track_name: &str, artist_name: &str) -> Result<()> {
        self.clear_screen()?;
        execute!(
            stdout(),
            SetForegroundColor(Color::Cyan),
            Print(format!("♪ {} - {}\n", track_name, artist_name)),
            ResetColor,
            Print("\n⏳ Loading lyrics and translating...\n")
        )?;
        stdout().flush()?;
        Ok(())
    }

    pub fn show_idle(&mut self) -> Result<()> {
        self.clear_screen()?;
        execute!(
            stdout(),
            SetForegroundColor(Color::DarkGrey),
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
            SetForegroundColor(Color::Red),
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
        artist_name: &str,
        lyrics: &[LyricLine],
        progress_ms: u64,
    ) -> Result<()> {
        let current_index = lyrics
            .iter()
            .position(|line| progress_ms >= line.start_time_ms && progress_ms < line.end_time_ms);

        if current_index == self.last_current_index {
            return Ok(());
        }

        self.last_current_index = current_index;
        self.clear_screen()?;

        execute!(
            stdout(),
            SetForegroundColor(Color::Cyan),
            Print(format!("♪ {} - {}\n\n", track_name, artist_name)),
            ResetColor
        )?;

        let (start_index, end_index) = self.calculate_window(current_index, lyrics.len());

        for (i, line) in lyrics[start_index..end_index].iter().enumerate() {
            let is_current = Some(start_index + i) == current_index;
            self.render_line(line, is_current)?;
        }

        stdout().flush()?;
        Ok(())
    }

    fn calculate_window(&self, current_index: Option<usize>, total_lines: usize) -> (usize, usize) {
        if let Some(idx) = current_index {
            let start = idx.saturating_sub(2);
            let end = (idx + 5).min(total_lines);
            (start, end)
        } else {
            (0, total_lines.min(7))
        }
    }

    fn render_line(&self, line: &LyricLine, is_current: bool) -> Result<()> {
        let translated = line
            .translated_text
            .as_deref()
            .unwrap_or("...");

        if is_current {
            execute!(
                stdout(),
                SetForegroundColor(Color::Yellow),
                Print("► ".bold()),
                Print(line.original_text.as_str().bold()),
                Print("\n  "),
                Print(translated.bold()),
                Print("\n\n"),
                ResetColor
            )?;
        } else {
            execute!(
                stdout(),
                SetForegroundColor(Color::DarkGrey),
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
        let _ = terminal::disable_raw_mode();
    }
}
