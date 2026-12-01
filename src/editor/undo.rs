use super::{Editor, UndoStep};

impl Editor {
    pub(super) fn push_undo(&mut self) {
        if self.undo_stack.len() >= 200 {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(UndoStep {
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
}
