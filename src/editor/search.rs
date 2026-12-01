use super::{Editor, EditorDialog};

pub(super) fn find_text_in_line(list: &[char], item: &[char], from: usize) -> Option<usize> {
    if item.len() > list.len() {
        return None;
    }
    (from..=list.len() - item.len()).find(|&i| list[i..i + item.len()] == *item)
}

impl Editor {
    pub(super) fn start_search(&mut self) {
        self.input = self.last_search.clone();
        self.dialog = EditorDialog::Search;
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
            if let Some(col) = find_text_in_line(&self.lines[row], &item, start) {
                self.cursor_row = row;
                self.cursor_col = col;
                self.last_search = self.input.clone();
                self.dialog = EditorDialog::Nothing;
                self.set_info(format!("Found '{}' in line {}", self.input, row + 1));
                return;
            }
        }
        self.set_error(format!("Error: '{}' not found", self.input));
    }
}
