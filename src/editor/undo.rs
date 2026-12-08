use super::{Editor, UndoStep};

const MAX_UNDO_STEPS: usize = 200;
const MAX_UNDO_BYTES: usize = 100 * 1024 * 1024;

impl Editor {
    pub(super) fn push_undo(&mut self) {
        let lines: Vec<String> = self.lines.iter().map(|l| l.iter().collect()).collect();
        self.undo_stack.push(UndoStep {
            text: lines.join("\n"),
            cursor_row: self.cursor_row,
            cursor_col: self.cursor_col,
        });

        let mut total: usize = self.undo_stack.iter().map(|s| s.text.len()).sum();
        while self.undo_stack.len() > MAX_UNDO_STEPS
            || (total > MAX_UNDO_BYTES && self.undo_stack.len() > 1)
        {
            total -= self.undo_stack.remove(0).text.len();
        }
    }

    pub(super) fn undo(&mut self) {
        match self.undo_stack.pop() {
            Some(snapshot) => {
                self.lines = snapshot
                    .text
                    .split('\n')
                    .map(|line| line.chars().collect())
                    .collect();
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
}
