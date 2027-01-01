use ferrisdesk::logging::{FileLog, short_name};
use log::Level;
use std::fs;
use std::path::{Path, PathBuf};

fn temp_log(name: &str, max_bytes: u64) -> (PathBuf, FileLog) {
    let dir = std::env::temp_dir().join(format!("rs_log_{}_{}", std::process::id(), name));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let log = FileLog::open(&dir.join("new.log"), &dir.join("old.log"), max_bytes).unwrap();
    (dir, log)
}

#[test]
fn line_has_level_and_message() {
    let (dir, log) = temp_log("line", 10_000);
    log.write_line(Level::Warn, "something failed");
    let text = fs::read_to_string(dir.join("new.log")).unwrap();
    assert!(text.ends_with(" WARN  something failed\n"), "{:?}", text);
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn line_breaks_cannot_fake_a_second_entry() {
    let (dir, log) = temp_log("inject", 10_000);
    log.write_line(Level::Info, "harmless\r\n2027-01-01 ERROR fake");
    let text = fs::read_to_string(dir.join("new.log")).unwrap();
    assert_eq!(text.lines().count(), 1);
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn big_log_is_rotated() {
    let (dir, log) = temp_log("rotate", 200);
    for i in 0..20 {
        log.write_line(Level::Info, &format!("line {}", i));
    }
    assert!(fs::metadata(dir.join("old.log")).unwrap().len() <= 200);
    assert!(fs::metadata(dir.join("new.log")).unwrap().len() <= 200);
    let newest = fs::read_to_string(dir.join("new.log")).unwrap();
    assert!(newest.contains("line 19"));
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn short_name_hides_the_folders() {
    let path = Path::new("secret").join("folder").join("notes.txt");
    assert_eq!(short_name(&path), "notes.txt");
}
