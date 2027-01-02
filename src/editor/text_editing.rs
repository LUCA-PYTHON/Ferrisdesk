use super::{Editor, TAB_WIDTH};

impl Editor {
    pub fn scroll_by(&mut self, rows: isize, visible_rows: usize) {
        let last_start = self.lines.len().saturating_sub(visible_rows);
        let wanted = self.scroll_row as isize + rows;
        self.scroll_row = wanted.clamp(0, last_start as isize) as usize;
    }

    pub fn scroll_sideways_by(&mut self, cols: isize, visible_cols: usize) {
        let longest = self.lines.iter().map(Vec::len).max().unwrap_or(0);
        let last_start = (longest + 1).saturating_sub(visible_cols);
        let wanted = self.scroll_col as isize + cols;
        self.scroll_col = wanted.clamp(0, last_start as isize) as usize;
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

    pub(super) fn insert_char(&mut self, typed_char: char) {
        if !self.typing {
            self.push_undo();
            self.typing = true;
        }
        self.lines[self.cursor_row].insert(self.cursor_col, typed_char);
        self.cursor_col += 1;
        self.modified = true;
    }

    pub(super) fn split_line(&mut self) {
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
        let uses_tabs = self.lines.iter().any(|line| line.first() == Some(&'\t'));
        if uses_tabs {
            self.insert_char('\t');
        } else {
            for _ in 0..TAB_WIDTH {
                self.insert_char(' ');
            }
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

    pub(super) fn delete_line(&mut self) {
        self.push_undo();
        self.lines.remove(self.cursor_row);
        if self.lines.is_empty() {
            self.lines.push(Vec::new());
        }
        self.cursor_row = self.cursor_row.min(self.lines.len() - 1);
        self.modified = true;
    }

    pub(super) fn cut_line(&mut self) {
        self.push_undo();
        self.clipboard_line = Some(self.lines.remove(self.cursor_row));
        if self.lines.is_empty() {
            self.lines.push(Vec::new());
        }
        self.cursor_row = self.cursor_row.min(self.lines.len() - 1);
        self.modified = true;
        self.set_info("Line cut");
    }

    pub(super) fn paste_cut_line(&mut self) {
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

    pub(super) fn keep_cursor_inside_line(&mut self) {
        self.cursor_col = self.cursor_col.min(self.lines[self.cursor_row].len());
    }
}
