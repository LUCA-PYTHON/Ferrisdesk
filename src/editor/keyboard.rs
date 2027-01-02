use super::{Editor, EditorDialog, MessageKind};
use crossterm::event::{KeyCode, KeyModifiers};

impl Editor {
    pub fn press_key(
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

        if self.dialog != EditorDialog::Nothing {
            match self.dialog {
                EditorDialog::ConfirmClose | EditorDialog::ConfirmDelete => {
                    if matches!(code, KeyCode::Char('y' | 'Y')) && self.confirm_delete(true) {
                        return true;
                    }
                    if matches!(code, KeyCode::Char('n' | 'N') | KeyCode::Esc) {
                        self.dialog = EditorDialog::Nothing;
                    }
                    if self.status_message.is_empty() {
                        match self.dialog {
                            EditorDialog::ConfirmClose => {
                                self.set_prompt("Close without saving? (y/n)")
                            }
                            EditorDialog::ConfirmDelete => {
                                self.set_prompt("Move file to recycle bin? (y/n)")
                            }
                            _ => {}
                        }
                    }
                }
                EditorDialog::Rename | EditorDialog::Search | EditorDialog::SaveAs => {
                    self.handle_input(code, modifiers);
                }
                EditorDialog::Nothing => {}
            }
            return false;
        }

        let plain_character = matches!(code, KeyCode::Char(_)) && (!ctrl || alt);
        if !plain_character {
            self.typing = false;
        }

        let movement = matches!(
            code,
            KeyCode::Left
                | KeyCode::Right
                | KeyCode::Up
                | KeyCode::Down
                | KeyCode::Home
                | KeyCode::End
                | KeyCode::PageUp
                | KeyCode::PageDown
        );
        let extend_selection = shift && movement;
        let keep_selection =
            extend_selection || (ctrl && matches!(code, KeyCode::Char('a') | KeyCode::Char('c')));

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

        if extend_selection && self.selection_anchor.is_none() {
            self.selection_anchor = Some((self.cursor_row, self.cursor_col));
        }

        match code {
            KeyCode::Char('s') | KeyCode::Char('S') if ctrl && shift => self.start_save_as(),
            KeyCode::Char('i') if ctrl => self.show_file_info(),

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
            KeyCode::Char('z') if ctrl => self.undo(),
            KeyCode::Char('y') if ctrl => self.redo(),
            KeyCode::Char('f') if ctrl => self.start_search(),

            KeyCode::Char('s') if ctrl => {
                self.save();
            }
            KeyCode::Char('d') if ctrl => self.delete_file(),
            KeyCode::Char('l') if ctrl => self.delete_line(),
            KeyCode::Char('k') if ctrl => self.cut_line(),
            KeyCode::Char('u') if ctrl => self.paste_cut_line(),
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
        self.keep_cursor_inside_line();
        false
    }

    pub(super) fn input_prompt(&self) -> Option<&'static str> {
        match self.dialog {
            EditorDialog::Rename => Some("Rename: "),
            EditorDialog::Search => Some("Search: "),
            EditorDialog::SaveAs => Some("Save as: "),
            _ => None,
        }
    }

    pub(super) fn handle_input(&mut self, key: KeyCode, modifiers: KeyModifiers) {
        match key {
            KeyCode::Enter => {
                match self.dialog {
                    EditorDialog::Rename => self.rename_file(),
                    EditorDialog::Search => self.find_next(),
                    EditorDialog::SaveAs => self.save_as(),
                    _ => {}
                }
                return;
            }

            KeyCode::Esc => {
                self.dialog = EditorDialog::Nothing;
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

    pub(super) fn start_save_as(&mut self) {
        self.input = self.file_path.clone();
        self.dialog = EditorDialog::SaveAs;
        self.set_info(format!("Save as: {}", self.input));
    }
}
