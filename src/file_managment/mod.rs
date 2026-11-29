// Starte des Moduls 'file managment'
// Hier werden die Dateien des Moduls und was nach außen sichtbar ist verarbeitet
mod command;
mod fm;

pub use fm::run;

#[derive(PartialEq)]
pub enum Dialog {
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
pub struct Snapshot {
    pub lines: Vec<Vec<char>>,
    pub cursor_row: usize,
    pub cursor_col: usize,
}

pub const SHORTCUTS: [(&str, &str); 13] = [
    ("CTRL+X", "Close"),
    ("CTRL+S", "Save"),
    ("CTRL+SHIFT+S", "Save as"),
    ("CTRL+D", "Delete"),
    ("CTRL+L", "Delete line"),
    ("CTRL+K", "Cut line"),
    ("CTRL+U", "Paste line"),
    ("CTRL+R", "Rename"),
    ("CTRL+F", "Search"),
    ("CTRL+B", "Undo"),
    ("CTRL+A", "Select all"),
    ("CTRL+C", "Copy"),
    ("CTRL+I", "Info"),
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
    pub dialog: Dialog,
    pub file_deleted: bool,
    pub clipboard_line: Option<Vec<char>>,
    pub input: String,
    pub last_search: String,
    pub line_ending: &'static str,
    pub ends_with_newline: bool,
    pub selection_anchor: Option<(usize, usize)>,
    pub pending_clipboard: Option<String>,
    pub undo_stack: Vec<Snapshot>,
    pub typing: bool,
}
