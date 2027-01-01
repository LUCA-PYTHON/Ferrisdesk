use ferrisdesk::app_dir::{AppDir, write_private};
use std::fs;
use std::path::PathBuf;

fn temp_app_dir(name: &str) -> (PathBuf, AppDir) {
    let home = std::env::temp_dir().join(format!("rs_app_dir_{}_{}", std::process::id(), name));
    let _ = fs::remove_dir_all(&home);
    let dir = AppDir::new(home.join(".ferrisdesk"));
    (home, dir)
}

#[test]
fn create_makes_the_folders_and_can_run_twice() {
    let (home, dir) = temp_app_dir("create");
    dir.create().unwrap();
    dir.create().unwrap();
    assert!(dir.root().is_dir());
    assert!(dir.logs().is_dir());
    fs::remove_dir_all(&home).ok();
}

#[test]
fn write_private_replaces_the_old_content() {
    let (home, dir) = temp_app_dir("write");
    dir.create().unwrap();
    write_private(&dir.theme(), "a long old value").unwrap();
    write_private(&dir.theme(), "dark").unwrap();
    assert_eq!(fs::read_to_string(dir.theme()).unwrap(), "dark");
    fs::remove_dir_all(&home).ok();
}

#[cfg(unix)]
#[test]
fn only_the_user_can_read_the_files() {
    use ferrisdesk::app_dir::open_private_append;
    use std::os::unix::fs::PermissionsExt;

    let (home, dir) = temp_app_dir("rights");
    dir.create().unwrap();
    open_private_append(&dir.history()).unwrap();
    write_private(&dir.theme(), "dark").unwrap();

    let mode = |path: PathBuf| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(dir.root().to_path_buf()), 0o700);
    assert_eq!(mode(dir.logs()), 0o700);
    assert_eq!(mode(dir.history()), 0o600);
    assert_eq!(mode(dir.theme()), 0o600);
    fs::remove_dir_all(&home).ok();
}
