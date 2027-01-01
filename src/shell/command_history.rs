use crate::app_dir::{AppDir, open_private_append, write_private};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

pub const MAX_LINES: usize = 1000;

pub fn history_path() -> Option<PathBuf> {
    Some(AppDir::from_home()?.history())
}

pub fn should_remember(line: &str) -> bool {
    !line.trim().is_empty() && !line.starts_with(' ')
}

pub fn save_line(line: &str) {
    if line.trim().is_empty() {
        return;
    }
    let Some(path) = history_path() else {
        return;
    };
    let result =
        open_private_append(&path).and_then(|mut file| writeln!(file, "{}", line.trim_end()));
    if let Err(e) = result {
        log::warn!("Could not save history: {}", e);
    }
}

pub struct History {
    lines: Vec<String>,
    position: Option<usize>,
    draft: String,
}

impl History {
    pub fn from_text(text: &str) -> History {
        let mut lines: Vec<String> = text
            .lines()
            .map(|line| line.trim_end().to_string())
            .filter(|line| !line.trim().is_empty())
            .collect();
        if lines.len() > MAX_LINES {
            lines.drain(..lines.len() - MAX_LINES);
        }

        History {
            lines,
            position: None,
            draft: String::new(),
        }
    }

    pub fn load() -> History {
        let Some(path) = history_path() else {
            return History::from_text("");
        };
        let text = fs::read_to_string(&path).unwrap_or_default();
        let history = History::from_text(&text);

        if text.lines().count() > 2 * MAX_LINES {
            let mut short = history.lines.join("\n");
            short.push('\n');
            if let Err(e) = write_private(&path, &short) {
                log::warn!("Could not shorten history: {}", e);
            }
        }
        history
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn add(&mut self, line: &str) {
        self.position = None;

        if !should_remember(line) {
            return;
        }

        let line = line.trim_end();
        if line.trim().is_empty() || self.lines.last().is_some_and(|last| last == line) {
            return;
        }
        self.lines.push(line.to_string());
    }

    pub fn older(&mut self, current: &str) -> Option<&str> {
        let new_position = match self.position {
            None if self.lines.is_empty() => return None,
            None => {
                self.draft = current.to_string();
                self.lines.len() - 1
            }
            Some(0) => return None,
            Some(i) => i - 1,
        };
        self.position = Some(new_position);
        Some(&self.lines[new_position])
    }

    pub fn newer(&mut self) -> Option<&str> {
        let i = self.position?;
        if i + 1 < self.lines.len() {
            self.position = Some(i + 1);
            Some(&self.lines[i + 1])
        } else {
            self.position = None;
            Some(&self.draft)
        }
    }
}
