use super::{Editor, UndoStep};

const MAX_UNDO_STEPS: usize = 200;
const MAX_UNDO_BYTES: usize = 100 * 1024 * 1024;

fn push_limited(stack: &mut Vec<UndoStep>, step: UndoStep) {
    stack.push(step);
    let mut total: usize = stack.iter().map(|s| s.text.len()).sum();
    while stack.len() > MAX_UNDO_STEPS || (total > MAX_UNDO_BYTES && stack.len() > 1) {
        total -= stack.remove(0).text.len();
    }
}

impl Editor {
    pub(super) fn current_text(&self) -> String {
        let lines: Vec<String> = self.lines.iter().map(|l| l.iter().collect()).collect();
        lines.join("\n")
    }

    fn snapshot(&self) -> UndoStep {
        UndoStep {
            text: self.current_text(),
            cursor_row: self.cursor_row,
            cursor_col: self.cursor_col,
        }
    }

    fn restore(&mut self, step: UndoStep) {
        self.lines = step
            .text
            .split('\n')
            .map(|line| line.chars().collect())
            .collect();
        self.cursor_row = step.cursor_row;
        self.cursor_col = step.cursor_col;
        self.modified = step.text != self.saved_text;
        self.typing = false;
        self.selection_anchor = None;
    }

    pub(super) fn push_undo(&mut self) {
        let step = self.snapshot();
        push_limited(&mut self.undo_stack, step);
        self.redo_stack.clear();
    }

    pub(super) fn undo(&mut self) {
        match self.undo_stack.pop() {
            Some(step) => {
                let now = self.snapshot();
                push_limited(&mut self.redo_stack, now);
                self.restore(step);
                self.set_info("Undone");
            }
            None => self.set_info("Nothing to undo"),
        }
    }

    pub(super) fn redo(&mut self) {
        match self.redo_stack.pop() {
            Some(step) => {
                let now = self.snapshot();
                push_limited(&mut self.undo_stack, now);
                self.restore(step);
                self.set_info("Redone");
            }
            None => self.set_info("Nothing to redo"),
        }
    }
}
