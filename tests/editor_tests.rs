use crossterm::event::{KeyCode, KeyModifiers};
use ferrisdesk::editor::{Editor, EditorDialog};
use std::fs;
use std::path::{Path, PathBuf};

const ROWS: usize = 20;

fn temp_file(name: &str, content: Option<&str>) -> PathBuf {
    let path = std::env::temp_dir().join(format!("rs_ed_{}_{}.txt", std::process::id(), name));
    let _ = fs::remove_file(&path);
    if let Some(text) = content {
        fs::write(&path, text).unwrap();
    }
    path
}

fn open(path: &Path) -> Editor {
    Editor::open(path.to_str().unwrap()).unwrap()
}

fn key(editor: &mut Editor, code: KeyCode) -> bool {
    editor.press_key(code, KeyModifiers::NONE, ROWS)
}

fn ctrl(editor: &mut Editor, c: char) -> bool {
    editor.press_key(KeyCode::Char(c), KeyModifiers::CONTROL, ROWS)
}

fn type_text(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        key(editor, KeyCode::Char(c));
    }
}

fn line(editor: &Editor, row: usize) -> String {
    editor.lines[row].iter().collect()
}

#[test]
fn typing_inserts_text_and_marks_modified() {
    let path = temp_file("typing", None);
    let mut editor = open(&path);
    assert!(!editor.modified);

    type_text(&mut editor, "abc");

    assert_eq!(line(&editor, 0), "abc");
    assert_eq!(editor.cursor_col, 3);
    assert!(editor.modified);
}

#[test]
fn enter_splits_line_and_backspace_joins_again() {
    let path = temp_file("enter", Some("abcd"));
    let mut editor = open(&path);
    key(&mut editor, KeyCode::Right);
    key(&mut editor, KeyCode::Right);

    key(&mut editor, KeyCode::Enter);
    assert_eq!(line(&editor, 0), "ab");
    assert_eq!(line(&editor, 1), "cd");
    assert_eq!((editor.cursor_row, editor.cursor_col), (1, 0));

    key(&mut editor, KeyCode::Backspace);
    assert_eq!(editor.lines.len(), 1);
    assert_eq!(line(&editor, 0), "abcd");
    assert_eq!((editor.cursor_row, editor.cursor_col), (0, 2));
    fs::remove_file(&path).ok();
}

#[test]
fn undo_restores_previous_text() {
    let path = temp_file("undo", Some("abc"));
    let mut editor = open(&path);
    key(&mut editor, KeyCode::End);

    type_text(&mut editor, "xyz");
    assert_eq!(line(&editor, 0), "abcxyz");

    ctrl(&mut editor, 'z');
    assert_eq!(line(&editor, 0), "abc");

    ctrl(&mut editor, 'z');
    assert_eq!(line(&editor, 0), "abc");
    fs::remove_file(&path).ok();
}

#[test]
fn select_all_and_copy_fill_clipboard() {
    let path = temp_file("copy", Some("eins\nzwei"));
    let mut editor = open(&path);

    ctrl(&mut editor, 'a');
    ctrl(&mut editor, 'c');

    assert_eq!(editor.pending_clipboard.as_deref(), Some("eins\nzwei"));
    fs::remove_file(&path).ok();
}

#[test]
fn paste_text_inserts_multiple_lines() {
    let path = temp_file("paste", Some("ab"));
    let mut editor = open(&path);
    key(&mut editor, KeyCode::Right);

    editor.paste_text("X\nY");

    assert_eq!(line(&editor, 0), "aX");
    assert_eq!(line(&editor, 1), "Yb");
    assert!(editor.modified);
    fs::remove_file(&path).ok();
}

#[test]
fn mouse_selection_is_replaced_by_typing() {
    let path = temp_file("mouse", Some("hello world"));
    let mut editor = open(&path);

    editor.mouse_drag_start(0, 0);
    editor.mouse_drag(0, 5);
    assert_eq!(editor.selected_text().as_deref(), Some("hello"));

    key(&mut editor, KeyCode::Char('X'));
    assert_eq!(line(&editor, 0), "X world");
    fs::remove_file(&path).ok();
}

#[test]
fn cut_line_and_paste_line() {
    let path = temp_file("cutline", Some("eins\nzwei\ndrei"));
    let mut editor = open(&path);
    key(&mut editor, KeyCode::Down);

    ctrl(&mut editor, 'k');
    assert_eq!(editor.lines.len(), 2);
    assert_eq!(line(&editor, 1), "drei");

    ctrl(&mut editor, 'u');
    assert_eq!(editor.lines.len(), 3);
    assert_eq!(line(&editor, 1), "zwei");
    fs::remove_file(&path).ok();
}

#[test]
fn search_jumps_to_next_match() {
    let path = temp_file("search", Some("foo bar\nbaz foo"));
    let mut editor = open(&path);

    ctrl(&mut editor, 'f');
    assert!(editor.dialog == EditorDialog::Search);
    type_text(&mut editor, "foo");
    key(&mut editor, KeyCode::Enter);

    assert!(editor.dialog == EditorDialog::Nothing);
    assert_eq!((editor.cursor_row, editor.cursor_col), (1, 4));
    fs::remove_file(&path).ok();
}

// modfied tests
#[test]
fn save_writes_file_and_clears_modified() {
    let path = temp_file("save", Some("a\nb\n"));
    let mut editor = open(&path);
    key(&mut editor, KeyCode::End);
    key(&mut editor, KeyCode::Char('!'));
    assert!(editor.modified);

    ctrl(&mut editor, 's');

    assert!(!editor.modified);
    assert_eq!(fs::read_to_string(&path).unwrap(), "a!\nb\n");
    fs::remove_file(&path).ok();
}

#[test]
fn ctrl_x_closes_unmodified_editor_at_once() {
    let path = temp_file("close_clean", Some("text"));
    let mut editor = open(&path);

    assert!(ctrl(&mut editor, 'x'));
    fs::remove_file(&path).ok();
}

#[test]
fn ctrl_x_asks_when_modified() {
    let path = temp_file("close_dirty", None);
    let mut editor = open(&path);
    key(&mut editor, KeyCode::Char('a'));
    assert!(editor.modified);

    assert!(!ctrl(&mut editor, 'x'));
    assert!(editor.dialog == EditorDialog::ConfirmClose);

    assert!(!key(&mut editor, KeyCode::Char('n')));
    assert!(editor.dialog == EditorDialog::Nothing);

    ctrl(&mut editor, 'x');
    assert!(key(&mut editor, KeyCode::Char('y')));
}

fn temp_path_of(path: &Path) -> PathBuf {
    let name = path.file_name().unwrap().to_string_lossy();
    path.with_file_name(format!(".{}.{}.tmp", name, std::process::id()))
}

//tests sicheres speichern
#[test]
fn save_leaves_no_temp_file() {
    let path = temp_file("save_no_tmp", Some("alt"));
    let mut editor = open(&path);
    key(&mut editor, KeyCode::End);
    type_text(&mut editor, " neu");

    ctrl(&mut editor, 's');

    assert_eq!(fs::read_to_string(&path).unwrap(), "alt neu");
    assert!(!temp_path_of(&path).exists());
    fs::remove_file(&path).ok();
}

#[test]
fn failed_save_keeps_old_file() {
    let path = temp_file("save_fail", Some("wichtig"));
    let mut editor = open(&path);
    key(&mut editor, KeyCode::End);
    type_text(&mut editor, "!!!");

    let blocker = temp_path_of(&path);
    fs::create_dir(&blocker).unwrap();

    ctrl(&mut editor, 's');

    assert!(editor.modified);
    assert!(editor.status_message.starts_with("Error saving"));
    assert_eq!(fs::read_to_string(&path).unwrap(), "wichtig");

    fs::remove_dir(&blocker).ok();
    fs::remove_file(&path).ok();
}

// tests für dateityp und größe
#[test]
fn not_open_binary_file() {
    let path = temp_file("binary", None);
    fs::write(&path, [0x50, 0x4b, 0x00, 0x01, 0x02]).unwrap();

    let result = Editor::open(path.to_str().unwrap());

    let message = result.err().expect("binary file can not be open");
    assert!(message.contains("binary"));
    fs::remove_file(&path).ok();
}

#[test]
fn not_open_utf8_file() {
    let path = temp_file("latin1", None);
    fs::write(&path, [b'G', b'r', 0xfc, 0xdf, b'e']).unwrap();

    let message = Editor::open(path.to_str().unwrap()).err().unwrap();
    assert!(message.contains("UTF-8"));
    fs::remove_file(&path).ok();
}

#[test]
fn not_open_too_large_file() {
    let path = temp_file("large", None);
    let file = fs::File::create(&path).unwrap();
    file.set_len(ferrisdesk::editor::MAX_FILE_SIZE + 1).unwrap();

    let message = Editor::open(path.to_str().unwrap()).err().unwrap();

    assert!(message.contains("too large"));
    fs::remove_file(&path).ok();
}

#[test]
fn redo_brings_undone_text_back() {
    let path = temp_file("redo", Some("abc"));
    let mut editor = open(&path);
    key(&mut editor, KeyCode::End);
    type_text(&mut editor, "xyz");

    ctrl(&mut editor, 'z');
    assert_eq!(line(&editor, 0), "abc");
    assert_eq!(editor.cursor_col, 3);

    ctrl(&mut editor, 'y');
    assert_eq!(line(&editor, 0), "abcxyz");
    assert_eq!(editor.cursor_col, 6);

    ctrl(&mut editor, 'y');
    assert_eq!(line(&editor, 0), "abcxyz");
    assert_eq!(editor.status_message, "Nothing to redo");
    fs::remove_file(&path).ok();
}

#[test]
fn several_steps_go_back_and_forward() {
    let path = temp_file("redo_steps", Some("a\nb\nc"));
    let mut editor = open(&path);
    ctrl(&mut editor, 'l');
    ctrl(&mut editor, 'l');
    assert_eq!(editor.lines.len(), 1);

    ctrl(&mut editor, 'z');
    ctrl(&mut editor, 'z');
    assert_eq!(editor.lines.len(), 3);

    ctrl(&mut editor, 'y');
    assert_eq!(editor.lines.len(), 2);
    ctrl(&mut editor, 'y');
    assert_eq!(editor.lines.len(), 1);
    assert_eq!(line(&editor, 0), "c");
    fs::remove_file(&path).ok();
}

#[test]
fn typing_after_undo_clears_redo() {
    let path = temp_file("redo_clear", Some("abc"));
    let mut editor = open(&path);
    key(&mut editor, KeyCode::End);
    type_text(&mut editor, "1");
    ctrl(&mut editor, 'z');
    type_text(&mut editor, "2");

    ctrl(&mut editor, 'y');

    assert_eq!(line(&editor, 0), "abc2");
    fs::remove_file(&path).ok();
}

#[test]
fn modified_follows_undo_and_redo() {
    let path = temp_file("redo_modified", Some("abc"));
    let mut editor = open(&path);
    key(&mut editor, KeyCode::End);
    type_text(&mut editor, "1");
    ctrl(&mut editor, 's');
    type_text(&mut editor, "2");
    assert!(editor.modified);

    ctrl(&mut editor, 'z');
    assert_eq!(line(&editor, 0), "abc1");
    assert!(!editor.modified);

    ctrl(&mut editor, 'z');
    assert_eq!(line(&editor, 0), "abc");
    assert!(editor.modified);

    ctrl(&mut editor, 'y');
    assert!(!editor.modified);
    fs::remove_file(&path).ok();
}

#[test]
fn wheel_scrolls_without_moving_the_cursor() {
    let text = vec!["line"; 50].join("\n");
    let path = temp_file("wheel", Some(&text));
    let mut editor = open(&path);

    editor.scroll_by(3, ROWS);
    assert_eq!(editor.scroll_row, 3);
    assert_eq!(editor.cursor_row, 0);

    editor.scroll_by(1000, ROWS);
    assert_eq!(editor.scroll_row, 30);
    editor.scroll_by(-1000, ROWS);
    assert_eq!(editor.scroll_row, 0);
    fs::remove_file(&path).ok();
}

#[test]
fn wheel_scrolls_sideways_up_to_the_longest_line() {
    let path = temp_file("wheel_side", Some("short\n0123456789"));
    let mut editor = open(&path);

    editor.scroll_sideways_by(2, 6);
    assert_eq!(editor.scroll_col, 2);
    editor.scroll_sideways_by(1000, 6);
    assert_eq!(editor.scroll_col, 5);
    editor.scroll_sideways_by(-1000, 6);
    assert_eq!(editor.scroll_col, 0);

    editor.scroll_sideways_by(5, 80);
    assert_eq!(editor.scroll_col, 0);
    fs::remove_file(&path).ok();
}
