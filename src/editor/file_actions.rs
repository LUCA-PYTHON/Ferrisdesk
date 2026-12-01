use super::{Editor, EditorDialog, MessageKind};
use crate::file_names::check_file_name;
use std::fs;
use std::path::Path;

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
            dialog: EditorDialog::Nothing,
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

    pub(super) fn confirm_delete(&mut self, submited: bool) -> bool {
        match self.dialog {
            EditorDialog::ConfirmClose if submited => true,
            EditorDialog::ConfirmDelete if submited => match fs::remove_file(&self.file_path) {
                Ok(()) => {
                    self.file_deleted = true;
                    true
                }
                Err(e) => {
                    self.dialog = EditorDialog::Nothing;
                    self.set_error(format!("Error deleting: {}", e));
                    false
                }
            },

            _ => false,
        }
    }

    pub(super) fn close(&mut self) -> bool {
        if self.modified {
            self.dialog = EditorDialog::ConfirmClose;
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

    pub(super) fn save_as(&mut self) {
        let target = self.input.trim().to_string();
        let path = Path::new(&target);

        let name = path.file_name().and_then(|new| new.to_str()).unwrap_or("");
        if let Err(msg) = check_file_name(name) {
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
            self.dialog = EditorDialog::Nothing;
        } else {
            self.file_path = old;
        }
    }

    pub(super) fn delete_file(&mut self) {
        if Path::new(&self.file_path).exists() {
            self.dialog = EditorDialog::ConfirmDelete;
            self.set_prompt("Delete file? (y/n)");
        } else {
            self.set_error("Error: file not saved, nothing to delete");
        }
    }

    pub(super) fn start_rename(&mut self) {
        self.input = Path::new(&self.file_path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
            .to_string();

        self.dialog = EditorDialog::Rename;
        self.set_info(format!("Rename: {}", self.input));
    }

    pub(super) fn rename_file(&mut self) {
        let new_name = self.input.trim().to_string();
        if let Err(msg) = check_file_name(&new_name) {
            self.set_error(format!("Error: {}", msg));
            return;
        }

        let old_path = Path::new(&self.file_path);
        let new_path = old_path.with_file_name(&new_name);
        if new_path == old_path {
            self.dialog = EditorDialog::Nothing;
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
            self.dialog = EditorDialog::Nothing;
            self.set_info("Filename changed (file not saved yet)");
            return;
        }

        match fs::rename(old_path, &new_path) {
            Ok(()) => {
                self.file_path = new_path.to_string_lossy().into_owned();
                self.dialog = EditorDialog::Nothing;
                self.set_info("File renamed successfully");
            }
            Err(e) => {
                self.set_error(format!("Error renaming file: {}", e));
            }
        }
    }

    pub(super) fn show_file_info(&mut self) {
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
}
