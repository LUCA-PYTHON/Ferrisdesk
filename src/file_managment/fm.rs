// Hauptprogramm des Moduls 'file managment'
use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyEventKind},
    execute, queue,
    style::{
        Attribute, Color, Print, ResetColor, SetAttribute, SetBackgroundColor, SetForegroundColor,
    },
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};

use super::{Editor, MessageKind, SHORTCUTS};
use std::io::{self, Write};

struct TerminalGuard {
    raw_mode_enabled: bool,
    alternate_screen_enabled: bool,
}

impl TerminalGuard {
    fn new() -> io::Result<Self> {
        terminal::enable_raw_mode()?;

        let mut guard = Self {
            raw_mode_enabled: true,
            alternate_screen_enabled: false,
        };

        guard.alternate_screen_enabled = true;
        execute!(io::stdout(), EnterAlternateScreen)?;

        Ok(guard)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        if self.alternate_screen_enabled {
            let _ = execute!(io::stdout(), LeaveAlternateScreen);
        }

        if self.raw_mode_enabled {
            let _ = terminal::disable_raw_mode();
        }
    }
}

fn io_err(e: io::Error) -> String {
    format!("fm: terminal error: {}", e)
}

pub fn run(args: &[&str]) -> Result<(), String> {
    let file_path = *args.first().ok_or("fm: missing argument")?;

    let mut editor = Editor::open(file_path)?;

    let terminal_guard =
        TerminalGuard::new().map_err(|e| format!("fm: terminal setup failed: {}", e))?;

    loop {
        let (width, terminal_height) = terminal::size().map_err(io_err)?;
        let visible_rows = (terminal_height as usize).saturating_sub(2).max(1);

        let number_width = editor.lines.len().to_string().len();
        let gutter_width = number_width + 3;
        let text_width = (width as usize).saturating_sub(gutter_width).max(1);

        editor.scroll_to_cursor(visible_rows, text_width);

        draw(&editor).map_err(io_err)?;

        if let Event::Key(key_event) = event::read().map_err(io_err)? {
            if key_event.kind == KeyEventKind::Release {
                continue;
            }

            if editor.handle_key(key_event.code, key_event.modifiers, visible_rows) {
                break;
            }

            if editor.pending_clipboard.take().is_some() {
                editor.set_info("Copy to the system clipboard only works in the GUI window");
            }
        }
    }

    drop(terminal_guard);

    if editor.file_deleted {
        println!("fm: {} deleted", editor.file_path);
    }

    Ok(())
}

// Text auf Terminal Breite abschneiden
fn bar(text: &str, width: usize) -> String {
    let shortened: String = text.chars().take(width).collect();
    format!("{:<width$}", shortened, width = width)
}

// Zeile mit links Zeilennummer und rechts Dateitext
fn h_bar(left_text: &str, right_text: &str, width: usize) -> String {
    let right_text_len = right_text.chars().count();
    let left_text_cut: String = left_text
        .chars()
        .take(width.saturating_sub(right_text_len + 1))
        .collect();
    let padding = width.saturating_sub(left_text_cut.chars().count() + right_text_len);
    format!("{}{}{}", left_text_cut, " ".repeat(padding), right_text)
}

// Datei 'zeichen', header -> dateiinhalt -> footer
fn draw(editor: &Editor) -> io::Result<()> {
    let mut stdout = io::stdout();
    let (width, height) = terminal::size()?;
    let (width, height) = (width as usize, height as usize);
    let position_text = format!(
        "Line {}, Col {}",
        editor.cursor_row + 1,
        editor.cursor_col + 1
    );
    let title_text = format!(
        " fm {}{}",
        editor.file_path,
        if editor.modified { " [modified]" } else { "" }
    );

    let number_width = editor.lines.len().to_string().len();
    let gutter_width = number_width + 3;
    let text_width = width.saturating_sub(gutter_width).max(1);

    queue!(stdout, Clear(ClearType::All))?;
    queue!(
        stdout,
        MoveTo(0, 0),
        SetAttribute(Attribute::Reverse),
        Print(h_bar(&title_text, &position_text, width)),
        SetAttribute(Attribute::Reset)
    )?;

    for (screen_row, line) in editor
        .lines
        .iter()
        .skip(editor.scroll_row)
        .enumerate()
        .take(height.saturating_sub(2))
    {
        let row_index = editor.scroll_row + screen_row;

        let visible: Vec<char> = line
            .iter()
            .skip(editor.scroll_col)
            .take(text_width)
            .copied()
            .collect();

        queue!(
            stdout,
            MoveTo(0, screen_row as u16 + 1),
            SetForegroundColor(Color::DarkGrey),
            Print(format!(
                "{:>width$} | ",
                row_index + 1,
                width = number_width
            )),
            ResetColor
        )?;

        match editor.selected_cols(row_index) {
            Some((from, to)) => {
                let start = from.saturating_sub(editor.scroll_col).min(visible.len());
                let end = to.saturating_sub(editor.scroll_col).min(visible.len());
                let before: String = visible[..start].iter().collect();
                let selected: String = visible[start..end].iter().collect();
                let after: String = visible[end..].iter().collect();
                queue!(
                    stdout,
                    Print(before),
                    SetAttribute(Attribute::Reverse),
                    Print(selected),
                    SetAttribute(Attribute::Reset),
                    Print(after)
                )?;
            }
            None => {
                let text: String = visible.iter().collect();
                queue!(stdout, Print(text))?;
            }
        }
    }

    let footer_row = height.saturating_sub(1) as u16;

    if editor.status_message.is_empty() {
        queue!(stdout, MoveTo(0, footer_row))?;
        let mut used = 0;
        for (key, text) in SHORTCUTS {
            let key_text = format!(" {} ", key);
            let label_text = format!(" {} ", text);
            let needed = key_text.chars().count() + label_text.chars().count();
            if used + needed > width {
                break;
            }
            queue!(
                stdout,
                SetAttribute(Attribute::Reverse),
                Print(key_text),
                SetAttribute(Attribute::Reset),
                Print(label_text)
            )?;
            used += needed;
        }
    } else {
        let message_color = match editor.status_kind {
            MessageKind::Info => Color::DarkGreen,
            MessageKind::Error | MessageKind::Prompt => Color::DarkRed,
        };
        queue!(
            stdout,
            MoveTo(0, footer_row),
            SetBackgroundColor(message_color),
            SetForegroundColor(Color::White),
            Print(bar(&format!(" {}", editor.status_message), width)),
            ResetColor
        )?;
    }

    let screen_x = (gutter_width + editor.cursor_col.saturating_sub(editor.scroll_col))
        .min(width.saturating_sub(1));
    let screen_y =
        (editor.cursor_row.saturating_sub(editor.scroll_row) + 1).min(height.saturating_sub(2));
    queue!(stdout, MoveTo(screen_x as u16, screen_y as u16))?;

    stdout.flush()?;
    Ok(())
}
