use super::{Editor, EditorDialog};

impl Editor {
    pub(super) fn selection_range(&self) -> Option<((usize, usize), (usize, usize))> {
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

    pub(super) fn delete_selection(&mut self) -> bool {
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
        if self.dialog != EditorDialog::Nothing {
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

    pub(super) fn clamp_cell(&self, row: usize, col: usize) -> (usize, usize) {
        let row = row.min(self.lines.len() - 1);
        let col = col.min(self.lines[row].len());
        (row, col)
    }

    pub fn mouse_click(&mut self, row: usize, col: usize) {
        if self.dialog != EditorDialog::Nothing {
            return;
        }
        let (row, col) = self.clamp_cell(row, col);
        self.selection_anchor = None;
        self.cursor_row = row;
        self.cursor_col = col;
        self.typing = false;
    }

    pub fn mouse_drag_start(&mut self, row: usize, col: usize) {
        if self.dialog != EditorDialog::Nothing {
            return;
        }
        let (row, col) = self.clamp_cell(row, col);
        self.selection_anchor = Some((row, col));
        self.cursor_row = row;
        self.cursor_col = col;
        self.typing = false;
    }

    pub fn mouse_drag(&mut self, row: usize, col: usize) {
        if self.dialog != EditorDialog::Nothing {
            return;
        }
        let (row, col) = self.clamp_cell(row, col);
        self.cursor_row = row;
        self.cursor_col = col;
    }
}
