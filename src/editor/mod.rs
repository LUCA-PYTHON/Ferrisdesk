// Start of the 'file management' module
mod file_actions;
mod keyboard;
mod search;
mod selection;
mod status_message;
mod text_editing;
mod undo_redo;

pub const MAX_FILE_SIZE: u64 = 10 * 1024 * 1024;

#[derive(PartialEq)]
pub enum EditorDialog {
    Nothing,
    ConfirmClose,
    ConfirmDelete,
    Rename,
    Search,
    SaveAs,
}

#[derive(Clone, Copy, PartialEq)]
pub enum MessageKind {
    Info,
    Error,
    Prompt,
}

#[derive(Clone)]
pub struct UndoStep {
    pub text: String,
    pub cursor_row: usize,
    pub cursor_col: usize,
}

pub const SHORTCUTS: [(&str, &str); 15] = [
    ("CTRL+X", "Close"),
    ("CTRL+S", "Save"),
    ("CTRL+SHIFT+S", "Save as"),
    ("CTRL+D", "Delete"),
    ("CTRL+L", "Delete line"),
    ("CTRL+K", "Cut line"),
    ("CTRL+U", "Paste line"),
    ("CTRL+R", "Rename"),
    ("CTRL+F", "Search"),
    ("CTRL+Z", "Undo"),
    ("CTRL+Y", "Redo"),
    ("CTRL+A", "Select all"),
    ("CTRL+C", "Copy"),
    ("CTRL+I", "Info"),
    ("CTRL+T", "Theme"),
];

pub struct Editor {
    pub file_path: String,
    pub lines: Vec<Vec<char>>,
    pub cursor_col: usize,
    pub cursor_row: usize,
    pub scroll_row: usize,
    pub scroll_col: usize,
    pub modified: bool,
    pub status_message: String,
    pub status_kind: MessageKind,
    pub dialog: EditorDialog,
    pub file_deleted: bool,
    pub clipboard_line: Option<Vec<char>>,
    pub input: String,
    pub last_search: String,
    pub line_ending: &'static str,
    pub ends_with_newline: bool,
    pub selection_anchor: Option<(usize, usize)>,
    pub pending_clipboard: Option<String>,
    pub undo_stack: Vec<UndoStep>,
    pub redo_stack: Vec<UndoStep>,
    pub saved_text: String,
    pub typing: bool,
    pub disk_stamp: Option<(std::time::SystemTime, u64)>,
}

pub const TAB_WIDTH: usize = 4;

pub fn char_index(line: &[char], screen_col: usize) -> usize {
    let mut x = 0;
    for (i, &c) in line.iter().enumerate() {
        x += if c == '\t' { TAB_WIDTH } else { 1 };
        if screen_col < x {
            return i;
        }
    }

    line.len()
}
