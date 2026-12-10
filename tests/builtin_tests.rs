use ferrisdesk::variables::ShellVariables;
use ferrisdesk::{NextStep, run_line};
use std::fs;
use std::path::{Path, PathBuf};

fn run(line: &str) -> (NextStep, String) {
    let mut state = ShellVariables::new();
    let mut out: Vec<u8> = Vec::new();
    let step = run_line(line, &mut state, &mut out);
    (step, String::from_utf8_lossy(&out).into_owned())
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fd_bi_{}_{}", std::process::id(), name));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn q(path: &Path) -> String {
    format!("\"{}\"", path.display())
}

#[test]
fn ls_lists_files_and_marks_folders() {
    let dir = temp_dir("ls");
    fs::write(dir.join("b.txt"), "").unwrap();
    fs::create_dir(dir.join("A")).unwrap();

    let (_, out) = run(&format!("ls {}", q(&dir)));

    assert_eq!(out, "A/\nb.txt\n");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn ls_on_missing_folder_fails() {
    let (step, out) = run("ls gibt_es_nicht_xyz");
    assert!(matches!(step, NextStep::Failed));
    assert!(out.starts_with("ls: "));
}

#[test]
fn touch_cat_and_rm_work_together() {
    let dir = temp_dir("cat");
    let file = dir.join("notiz.txt");

    run(&format!("touch {}", q(&file)));
    assert!(file.exists());

    fs::write(&file, "hallo").unwrap();
    let (_, out) = run(&format!("cat {}", q(&file)));
    assert_eq!(out, "hallo\n");

    run(&format!("rm {}", q(&file)));
    assert!(!file.exists());
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn rm_needs_r_for_folders() {
    let dir = temp_dir("rm");
    let inner = dir.join("inner");

    run(&format!("mkdir {}", q(&inner)));
    assert!(inner.is_dir());

    let (step, out) = run(&format!("rm {}", q(&inner)));
    assert!(matches!(step, NextStep::Failed));
    assert!(out.contains("rm -r"));
    assert!(inner.is_dir());

    run(&format!("rm -r {}", q(&inner)));
    assert!(!inner.exists());
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn missing_arguments_fail() {
    for line in ["cat", "mkdir", "touch", "rm", "rm -r"] {
        assert!(matches!(run(line).0, NextStep::Failed), "{line}");
    }
}

#[test]
fn clear_and_cls_ask_the_window_to_clear() {
    assert!(matches!(run("clear").0, NextStep::Clear));
    assert!(matches!(run("cls").0, NextStep::Clear));
}
