// Befehle für das File Managment
// 'super' nur in Eltern Modul sichtbar (fm.rs)
use super::{Dialog, Editor, MessageKind, Snapshot};
use std::fs;
use std::path::Path;

use crossterm::event::{KeyCode, KeyModifiers};

const RESERVED_NAMES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

fn validate_filename(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("name is empty".into());
    }

    if name == "." || name == ".." {
        return Err("name not allowed".into());
    }

    if let Some(character) = name.chars().find(|character| {
        character.is_control()
            || matches!(
                character,
                '/' | '\\' | '<' | '>' | ':' | '"' | '|' | '?' | '*'
            )
    }) {
        return Err(format!("invalid character '{}'", character));
    }

    if name.ends_with('.') || name.ends_with(' ') {
        return Err("name must not end with '.' or space".into());
    }

    if name.len() > 255 {
        return Err("name too long".into());
    }

    let stem = name.split('.').next().unwrap_or("").to_uppercase();
    if RESERVED_NAMES.contains(&stem.as_str()) {
        return Err(format!("'{}' is a reserved name", stem));
    }

    Ok(())
}

fn find_characters(list: &[char], item: &[char], from: usize) -> Option<usize> {
    if item.len() > list.len() {
        return None;
    }
    (from..=list.len() - item.len()).find(|&i| list[i..i + item.len()] == *item)
}

impl Editor {
    pub fn open(file_path: &str) -> Result<Editor, String> {
        let is_new_file = !Path::new(file_path).exists();
        let file_content = if is_new_file {
            String::new()
        } else {
            fs::read_to_string(file_path).map_err(|e| format!("fm: {} : {}", file_path, e))?
        };

        let line_ending = if file_content.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let ends_with_newline = is_new_file || file_content.ends_with('\n');
        let had_tabs = file_content.contains('\t');

        let mut lines: Vec<Vec<char>> = file_content
            .lines()
            .map(|line| line.replace('\t', "    ").chars().collect())
            .collect();
        if lines.is_empty() {
            lines.push(Vec::new());
        }

        let mut editor = Editor {
            file_path: file_path.to_string(),
            lines,
            cursor_col: 0,
            cursor_row: 0,
            scroll_row: 0,
            scroll_col: 0,
            modified: false,
            status_message: String::new(),
            status_kind: MessageKind::Info,
            dialog: Dialog::Nothing,
            file_deleted: false,
            clipboard_line: None,
            input: String::new(),
            last_search: String::new(),
            line_ending,
            ends_with_newline,
            selection_anchor: None,
            pending_clipboard: None,
            undo_stack: Vec::new(),
            typing: false,
        };

        if is_new_file {
            editor.set_info("New file created (not saved yet)");
        } else if had_tabs {
            editor.set_info("Tabs were converted to 4 spaces");
        }
        Ok(editor)
    }

    pub fn scroll_to_cursor(&mut self, visible_rows: usize, visible_cols: usize) {
        if self.cursor_row < self.scroll_row {
            self.scroll_row = self.cursor_row;
        } else if self.cursor_row >= self.scroll_row + visible_rows {
            self.scroll_row = self.cursor_row + 1 - visible_rows;
        }

        let cols = visible_cols.max(1);
        if self.cursor_col < self.scroll_col {
            self.scroll_col = self.cursor_col;
        } else if self.cursor_col >= self.scroll_col + cols {
            self.scroll_col = self.cursor_col + 1 - cols;
        }
    }

    pub fn handle_key(
        &mut self,
        code: KeyCode,
        modifiers: KeyModifiers,
        visible_rows: usize,
    ) -> bool {
        self.status_message.clear();
        self.status_kind = MessageKind::Info;

        let ctrl = modifiers.contains(KeyModifiers::CONTROL);
        let alt = modifiers.contains(KeyModifiers::ALT);
        let shift = modifiers.contains(KeyModifiers::SHIFT);

        if self.dialog != Dialog::Nothing {
            match self.dialog {
                Dialog::ConfirmClose | Dialog::ConfirmDelete => {
                    if matches!(code, KeyCode::Char('y' | 'Y')) && self.manage_delete(true) {
                        return true;
                    }
                    if matches!(code, KeyCode::Char('n' | 'N') | KeyCode::Esc) {
                        self.dialog = Dialog::Nothing;
                    }
                    if self.status_message.is_empty() {
                        match self.dialog {
                            Dialog::ConfirmClose => self.set_prompt("Close without saving? (y/n)"),
                            Dialog::ConfirmDelete => self.set_prompt("Delete file? (y/n)"),
                            _ => {}
                        }
                    }
                }
                Dialog::Rename | Dialog::Search | Dialog::SaveAs => {
                    self.handle_input(code, modifiers);
                }
                Dialog::Nothing => {}
            }
            return false;
        }

        let plain_character = matches!(code, KeyCode::Char(_)) && (!ctrl || alt);
        if !plain_character {
            self.typing = false;
        }

        let keep_selection = ctrl && matches!(code, KeyCode::Char('a') | KeyCode::Char('c'));
        if self.selection_range().is_some() && !keep_selection {
            if matches!(code, KeyCode::Backspace | KeyCode::Delete) {
                self.push_undo();
                self.delete_selection();
                return false;
            }
            if plain_character || matches!(code, KeyCode::Enter | KeyCode::Tab) {
                self.push_undo();
                self.delete_selection();
                self.typing = true;
            }
        }
        if !keep_selection {
            self.selection_anchor = None;
        }

        match code {
            KeyCode::Char('s') | KeyCode::Char('S') if ctrl && shift => self.start_save_as(),
            KeyCode::Char('s') if alt && !ctrl => self.start_save_as(),
            KeyCode::Char('i') if ctrl => self.show_info(),
            KeyCode::Char('i') if alt && !ctrl => self.show_info(),

            KeyCode::Char(c) if !ctrl || alt => self.insert_char(c),
            KeyCode::Enter => self.insert_new_line(),
            KeyCode::Tab => self.insert_tab(),
            KeyCode::Backspace => self.backspace(),
            KeyCode::Delete => self.delete_forward(),

            KeyCode::Char('x') if ctrl => {
                if self.close() {
                    return true;
                }
            }
            KeyCode::Char('c') if ctrl => self.copy_selection(),
            KeyCode::Char('a') if ctrl => self.select_all(),
            KeyCode::Char('b') if ctrl => self.undo(),
            KeyCode::Char('f') if ctrl => self.start_search(),

            KeyCode::Char('s') if ctrl => {
                self.save();
            }
            KeyCode::Char('d') if ctrl => self.delete_file(),
            KeyCode::Char('l') if ctrl => self.delete_row(),
            KeyCode::Char('k') if ctrl => self.cut_row(),
            KeyCode::Char('u') if ctrl => self.copy_fom_clipboard(),
            KeyCode::Char('r') if ctrl => self.start_rename(),
            KeyCode::Left => self.left(),
            KeyCode::Right => self.right(),
            KeyCode::Up => self.up(),
            KeyCode::Down => self.down(),
            KeyCode::Home => self.home(),
            KeyCode::End => self.end(),
            KeyCode::PageUp => self.page_up(visible_rows),
            KeyCode::PageDown => self.page_down(visible_rows),
            _ => {}
        }
        self.no_match();
        false
    }

    pub(super) fn manage_delete(&mut self, submited: bool) -> bool {
        match self.dialog {
            Dialog::ConfirmClose if submited => true,
            Dialog::ConfirmDelete if submited => match fs::remove_file(&self.file_path) {
                Ok(()) => {
                    self.file_deleted = true;
                    true
                }
                Err(e) => {
                    self.dialog = Dialog::Nothing;
                    self.set_error(format!("Error deleting: {}", e));
                    false
                }
            },

            _ => false,
        }
    }

    fn input_prompt(&self) -> Option<&'static str> {
        match self.dialog {
            Dialog::Rename => Some("Rename: "),
            Dialog::Search => Some("Search: "),
            Dialog::SaveAs => Some("Save as: "),
            _ => None,
        }
    }

    pub(super) fn handle_input(&mut self, key: KeyCode, modifiers: KeyModifiers) {
        match key {
            KeyCode::Enter => {
                match self.dialog {
                    Dialog::Rename => self.rename_file(),
                    Dialog::Search => self.find_next(),
                    Dialog::SaveAs => self.save_as(),
                    _ => {}
                }
                return;
            }

            KeyCode::Esc => {
                self.dialog = Dialog::Nothing;
                self.input.clear();
            }

            KeyCode::Backspace => {
                self.input.pop();
            }

            KeyCode::Char(c)
                if !modifiers.contains(KeyModifiers::CONTROL)
                    || modifiers.contains(KeyModifiers::ALT) =>
            {
                self.input.push(c);
            }

            _ => {}
        }

        if let Some(prompt) = self.input_prompt() {
            self.set_info(format!("{}{}", prompt, self.input));
        }
    }

    pub(super) fn insert_char(&mut self, typed_char: char) {
        if !self.typing {
            self.push_undo();
            self.typing = true;
        }
        self.lines[self.cursor_row].insert(self.cursor_col, typed_char);
        self.cursor_col += 1;
        self.modified = true;
    }

    fn split_line(&mut self) {
        let text_after_cursor = self.lines[self.cursor_row].split_off(self.cursor_col);
        self.lines.insert(self.cursor_row + 1, text_after_cursor);
        self.cursor_row += 1;
        self.cursor_col = 0;
        self.modified = true;
    }

    pub(super) fn insert_new_line(&mut self) {
        self.push_undo();
        self.typing = false;
        self.split_line();
    }

    pub(super) fn insert_tab(&mut self) {
        for _ in 0..4 {
            self.insert_char(' ');
        }
    }

    pub(super) fn backspace(&mut self) {
        if self.cursor_col > 0 || self.cursor_row > 0 {
            self.push_undo();
        }
        if self.cursor_col > 0 {
            self.lines[self.cursor_row].remove(self.cursor_col - 1);
            self.cursor_col -= 1;
            self.modified = true;
        } else if self.cursor_row > 0 {
            let removed_line = self.lines.remove(self.cursor_row);
            self.cursor_row -= 1;
            self.cursor_col = self.lines[self.cursor_row].len();
            self.lines[self.cursor_row].extend(removed_line);
            self.modified = true;
        }
    }

    pub(super) fn delete_forward(&mut self) {
        if self.cursor_col < self.lines[self.cursor_row].len()
            || self.cursor_row + 1 < self.lines.len()
        {
            self.push_undo();
        }
        if self.cursor_col < self.lines[self.cursor_row].len() {
            self.lines[self.cursor_row].remove(self.cursor_col);
            self.modified = true;
        } else if self.cursor_row + 1 < self.lines.len() {
            let next = self.lines.remove(self.cursor_row + 1);
            self.lines[self.cursor_row].extend(next);
            self.modified = true;
        }
    }

    pub(super) fn close(&mut self) -> bool {
        if self.modified {
            self.dialog = Dialog::ConfirmClose;
            self.set_prompt("Close without saving? (y/n)");
            false
        } else {
            true
        }
    }

    pub(super) fn save(&mut self) -> bool {
        let line_strings: Vec<String> = self
            .lines
            .iter()
            .map(|line| line.iter().collect())
            .collect();
        let mut file_text = line_strings.join(self.line_ending);
        if self.ends_with_newline {
            file_text.push_str(self.line_ending);
        }

        match fs::write(&self.file_path, file_text) {
            Ok(()) => {
                self.modified = false;
                self.set_info(format!("Saved {} lines", self.lines.len()));
                true
            }
            Err(e) => {
                self.set_error(format!("Error saving: {}", e));
                false
            }
        }
    }

    pub(super) fn start_save_as(&mut self) {
        self.input = self.file_path.clone();
        self.dialog = Dialog::SaveAs;
        self.set_info(format!("Save as: {}", self.input));
    }

    pub(super) fn save_as(&mut self) {
        let target = self.input.trim().to_string();
        let path = Path::new(&target);

        let name = path.file_name().and_then(|new| new.to_str()).unwrap_or("");
        if let Err(msg) = validate_filename(name) {
            self.set_error(format!("Error: {}", msg));
            return;
        }
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
            && !parent.is_dir()
        {
            self.set_error("Error: directory does not exist");
            return;
        }
        if path.exists() && path != Path::new(&self.file_path) {
            self.set_error("Error: file already exists");
            return;
        }

        let old = std::mem::replace(&mut self.file_path, target);
        if self.save() {
            self.dialog = Dialog::Nothing;
        } else {
            self.file_path = old;
        }
    }

    pub(super) fn delete_file(&mut self) {
        if Path::new(&self.file_path).exists() {
            self.dialog = Dialog::ConfirmDelete;
            self.set_prompt("Delete file? (y/n)");
        } else {
            self.set_error("Error: file not saved, nothing to delete");
        }
    }

    pub(super) fn delete_row(&mut self) {
        self.push_undo();
        self.lines.remove(self.cursor_row);
        if self.lines.is_empty() {
            self.lines.push(Vec::new());
        }
        self.cursor_row = self.cursor_row.min(self.lines.len() - 1);
        self.modified = true;
    }

    pub(super) fn cut_row(&mut self) {
        self.push_undo();
        self.clipboard_line = Some(self.lines.remove(self.cursor_row));
        if self.lines.is_empty() {
            self.lines.push(Vec::new());
        }
        self.cursor_row = self.cursor_row.min(self.lines.len() - 1);
        self.modified = true;
        self.set_info("Line cut");
    }

    pub(super) fn copy_fom_clipboard(&mut self) {
        match &self.clipboard_line {
            Some(copied_line) => {
                let copied_line = copied_line.clone();
                self.push_undo();
                self.lines.insert(self.cursor_row, copied_line);
                self.cursor_row += 1;
                self.modified = true;
            }
            None => self.set_info("Clipboard is empty"),
        }
    }

    pub(super) fn start_rename(&mut self) {
        self.input = Path::new(&self.file_path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
            .to_string();

        self.dialog = Dialog::Rename;
        self.set_info(format!("Rename: {}", self.input));
    }

    pub(super) fn rename_file(&mut self) {
        let new_name = self.input.trim().to_string();
        if let Err(msg) = validate_filename(&new_name) {
            self.set_error(format!("Error: {}", msg));
            return;
        }

        let old_path = Path::new(&self.file_path);
        let new_path = old_path.with_file_name(&new_name);
        if new_path == old_path {
            self.dialog = Dialog::Nothing;
            self.set_info("Filename unchanged");
            return;
        }

        let old_name = old_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        let case_only =
            cfg!(windows) && old_name.eq_ignore_ascii_case(&new_name) && old_name != new_name;

        if new_path.exists() && !case_only {
            self.set_error("Error: file already exists");
            return;
        }

        if !old_path.exists() {
            self.file_path = new_path.to_string_lossy().into_owned();
            self.dialog = Dialog::Nothing;
            self.set_info("Filename changed (file not saved yet)");
            return;
        }

        match fs::rename(old_path, &new_path) {
            Ok(()) => {
                self.file_path = new_path.to_string_lossy().into_owned();
                self.dialog = Dialog::Nothing;
                self.set_info("File renamed successfully");
            }
            Err(e) => {
                self.set_error(format!("Error renaming file: {}", e));
            }
        }
    }

    pub(super) fn show_info(&mut self) {
        let chars: usize = self.lines.iter().map(|line| line.len()).sum();
        let size = match fs::metadata(&self.file_path) {
            Ok(meta) => format!("{} bytes", meta.len()),
            Err(_) => "not saved yet".to_string(),
        };
        let eol = if self.line_ending == "\r\n" {
            "CRLF"
        } else {
            "LF"
        };
        self.set_info(format!(
            "{} | {} | {} lines | {} chars | {}",
            self.file_path,
            size,
            self.lines.len(),
            chars,
            eol
        ));
    }

    pub(super) fn start_search(&mut self) {
        self.input = self.last_search.clone();
        self.dialog = Dialog::Search;
        self.set_info(format!("Search: {}", self.input));
    }

    pub(super) fn find_next(&mut self) {
        let item: Vec<char> = self.input.chars().collect();
        if item.is_empty() {
            self.set_error("Error: empty search");
            return;
        }
        let rows = self.lines.len();
        for offset in 0..=rows {
            let row = (self.cursor_row + offset) % rows;
            let start = if offset == 0 { self.cursor_col + 1 } else { 0 };
            if let Some(col) = find_characters(&self.lines[row], &item, start) {
                self.cursor_row = row;
                self.cursor_col = col;
                self.last_search = self.input.clone();
                self.dialog = Dialog::Nothing;
                self.set_info(format!("Found '{}' in line {}", self.input, row + 1));
                return;
            }
        }
        self.set_error(format!("Error: '{}' not found", self.input));
    }

    fn push_undo(&mut self) {
        if self.undo_stack.len() >= 200 {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(Snapshot {
            lines: self.lines.clone(),
            cursor_row: self.cursor_row,
            cursor_col: self.cursor_col,
        });
    }

    pub(super) fn undo(&mut self) {
        match self.undo_stack.pop() {
            Some(snapshot) => {
                self.lines = snapshot.lines;
                self.cursor_row = snapshot.cursor_row;
                self.cursor_col = snapshot.cursor_col;
                self.modified = true;
                self.typing = false;
                self.selection_anchor = None;
                self.set_info("Undone");
            }
            None => self.set_info("Nothing to undo"),
        }
    }

    fn selection_range(&self) -> Option<((usize, usize), (usize, usize))> {
        let anchor = self.selection_anchor?;
        let cursor = (self.cursor_row, self.cursor_col);
        if anchor == cursor {
            None
        } else if anchor < cursor {
            Some((anchor, cursor))
        } else {
            Some((cursor, anchor))
        }
    }

    pub fn selected_cols(&self, row: usize) -> Option<(usize, usize)> {
        let ((r1, c1), (r2, c2)) = self.selection_range()?;
        if row < r1 || row > r2 {
            return None;
        }
        let len = self.lines[row].len();
        let from = if row == r1 { c1.min(len) } else { 0 };
        let to = if row == r2 { c2.min(len) } else { len };
        Some((from, to))
    }

    pub fn selected_text(&self) -> Option<String> {
        let ((r1, c1), (r2, c2)) = self.selection_range()?;
        let mut out = String::new();
        for (r, line) in self.lines.iter().enumerate().take(r2 + 1).skip(r1) {
            let from = if r == r1 { c1.min(line.len()) } else { 0 };
            let to = if r == r2 {
                c2.min(line.len())
            } else {
                line.len()
            };
            out.extend(line[from..to].iter());
            if r != r2 {
                out.push('\n');
            }
        }
        Some(out)
    }

    pub(super) fn select_all(&mut self) {
        self.selection_anchor = Some((0, 0));
        self.cursor_row = self.lines.len() - 1;
        self.cursor_col = self.lines[self.cursor_row].len();
    }

    pub(super) fn copy_selection(&mut self) {
        match self.selected_text() {
            Some(text) => {
                self.set_info(format!("Copied {} chars", text.chars().count()));
                self.pending_clipboard = Some(text);
            }
            None => self.set_info("Nothing selected"),
        }
    }

    fn delete_selection(&mut self) -> bool {
        let Some(((r1, c1), (r2, c2))) = self.selection_range() else {
            return false;
        };
        let tail: Vec<char> = self.lines[r2][c2.min(self.lines[r2].len())..].to_vec();
        let keep = c1.min(self.lines[r1].len());
        self.lines[r1].truncate(keep);
        self.lines[r1].extend(tail);
        self.lines.drain(r1 + 1..=r2);
        self.cursor_row = r1;
        self.cursor_col = c1;
        self.selection_anchor = None;
        self.modified = true;
        true
    }

    pub fn paste_text(&mut self, text: &str) {
        if self.dialog != Dialog::Nothing {
            for ch in text.chars().filter(|c| *c != '\r' && *c != '\n') {
                self.input.push(ch);
            }
            if let Some(prompt) = self.input_prompt() {
                self.set_info(format!("{}{}", prompt, self.input));
            }
            return;
        }
        self.push_undo();
        self.delete_selection();
        self.typing = true;
        for ch in text.chars().filter(|c| *c != '\r') {
            if ch == '\n' {
                self.split_line();
            } else {
                self.insert_char(ch);
            }
        }
        self.typing = false;
    }

    fn clamp_cell(&self, row: usize, col: usize) -> (usize, usize) {
        let row = row.min(self.lines.len() - 1);
        let col = col.min(self.lines[row].len());
        (row, col)
    }

    pub fn mouse_click(&mut self, row: usize, col: usize) {
        if self.dialog != Dialog::Nothing {
            return;
        }
        let (row, col) = self.clamp_cell(row, col);
        self.selection_anchor = None;
        self.cursor_row = row;
        self.cursor_col = col;
        self.typing = false;
    }

    pub fn mouse_drag_start(&mut self, row: usize, col: usize) {
        if self.dialog != Dialog::Nothing {
            return;
        }
        let (row, col) = self.clamp_cell(row, col);
        self.selection_anchor = Some((row, col));
        self.cursor_row = row;
        self.cursor_col = col;
        self.typing = false;
    }

    pub fn mouse_drag(&mut self, row: usize, col: usize) {
        if self.dialog != Dialog::Nothing {
            return;
        }
        let (row, col) = self.clamp_cell(row, col);
        self.cursor_row = row;
        self.cursor_col = col;
    }

    pub(super) fn left(&mut self) {
        self.cursor_col = self.cursor_col.saturating_sub(1);
    }

    pub(super) fn right(&mut self) {
        if self.cursor_col < self.lines[self.cursor_row].len() {
            self.cursor_col += 1;
        }
    }

    pub(super) fn up(&mut self) {
        self.cursor_row = self.cursor_row.saturating_sub(1);
    }

    pub(super) fn down(&mut self) {
        if self.cursor_row + 1 < self.lines.len() {
            self.cursor_row += 1;
        }
    }

    pub(super) fn home(&mut self) {
        self.cursor_col = 0;
    }

    pub(super) fn end(&mut self) {
        self.cursor_col = self.lines[self.cursor_row].len();
    }

    pub(super) fn page_up(&mut self, visible_rows: usize) {
        self.cursor_row = self.cursor_row.saturating_sub(visible_rows);
    }

    pub(super) fn page_down(&mut self, visible_rows: usize) {
        self.cursor_row = self
            .cursor_row
            .saturating_add(visible_rows)
            .min(self.lines.len().saturating_sub(1));
    }

    pub(super) fn no_match(&mut self) {
        self.cursor_col = self.cursor_col.min(self.lines[self.cursor_row].len());
    }

    pub(super) fn set_info(&mut self, msg: impl Into<String>) {
        self.status_message = msg.into();
        self.status_kind = MessageKind::Info;
    }

    pub(super) fn set_error(&mut self, msg: impl Into<String>) {
        self.status_message = msg.into();
        self.status_kind = MessageKind::Error;
    }

    pub(super) fn set_prompt(&mut self, msg: impl Into<String>) {
        self.status_message = msg.into();
        self.status_kind = MessageKind::Prompt;
    }
}
