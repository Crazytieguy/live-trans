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
        execute!(
            stdout(),
            terminal::Clear(ClearType::All),
            cursor::Hide
        )?;

        Ok(Display {
            last_current_index: None,
        })
    }

    pub fn show_loading(&mut self, track_name: &str, artist_name: &str) -> Result<()> {
        execute!(
            stdout(),
            terminal::Clear(ClearType::All),
            cursor::MoveTo(0, 0),
            SetForegroundColor(Color::Cyan),
            Print(format!("♪ {} - {}\n", track_name, artist_name)),
            ResetColor,
            Print("\nLoading lyrics...\n")
        )?;
        stdout().flush()?;
        Ok(())
    }

    pub fn show_idle(&mut self) -> Result<()> {
        execute!(
            stdout(),
            terminal::Clear(ClearType::All),
            cursor::MoveTo(0, 0),
            SetForegroundColor(Color::DarkGrey),
            Print("No song currently playing\n"),
            Print("Start playing a song on Spotify...\n"),
            ResetColor
        )?;
        stdout().flush()?;
        Ok(())
    }

    pub fn show_error(&mut self, message: &str) -> Result<()> {
        execute!(
            stdout(),
            terminal::Clear(ClearType::All),
            cursor::MoveTo(0, 0),
            SetForegroundColor(Color::Red),
            Print(format!("Error: {}\n", message)),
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
        let current_index = lyrics.iter()
            .position(|line| progress_ms >= line.start_time_ms && progress_ms < line.end_time_ms);

        if current_index == self.last_current_index {
            return Ok(());
        }

        self.last_current_index = current_index;

        execute!(stdout(), terminal::Clear(ClearType::All), cursor::MoveTo(0, 0))?;

        execute!(
            stdout(),
            SetForegroundColor(Color::Cyan),
            Print(format!("♪ {} - {}\n\n", track_name, artist_name)),
            ResetColor
        )?;

        let start_index = if let Some(idx) = current_index {
            idx.saturating_sub(2)
        } else {
            0
        };

        let end_index = if let Some(idx) = current_index {
            (idx + 5).min(lyrics.len())
        } else {
            lyrics.len().min(7)
        };

        for (i, line) in lyrics[start_index..end_index].iter().enumerate() {
            let absolute_index = start_index + i;
            let is_current = Some(absolute_index) == current_index;

            if is_current {
                execute!(
                    stdout(),
                    SetForegroundColor(Color::Yellow),
                    Print("► ".bold()),
                    Print(line.original_text.clone().bold()),
                    Print("\n"),
                    Print("  ".bold()),
                    Print(line.translated_text.as_ref()
                        .unwrap_or(&"...".to_string())
                        .clone()
                        .bold()),
                    Print("\n\n"),
                    ResetColor
                )?;
            } else {
                execute!(
                    stdout(),
                    SetForegroundColor(Color::DarkGrey),
                    Print(format!("  {}\n", line.original_text)),
                    Print(format!("  {}\n\n",
                        line.translated_text.as_ref().unwrap_or(&"...".to_string()))),
                    ResetColor
                )?;
            }
        }

        stdout().flush()?;
        Ok(())
    }
}

impl Drop for Display {
    fn drop(&mut self) {
        let _ = execute!(stdout(), cursor::Show);
        let _ = terminal::disable_raw_mode();
        let _ = execute!(stdout(), terminal::Clear(ClearType::All));
    }
}
