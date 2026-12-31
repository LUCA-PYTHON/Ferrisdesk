use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub const FOLDER_NAME: &str = ".ferrisdesk";

pub fn home_dir() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(PathBuf::from(home))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppDir {
    root: PathBuf,
}

impl AppDir {
    pub fn new(root: impl Into<PathBuf>) -> AppDir {
        AppDir { root: root.into() }
    }

    pub fn from_home() -> Option<AppDir> {
        Some(AppDir::new(home_dir()?.join(FOLDER_NAME)))
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn history(&self) -> PathBuf {
        self.root.join("history")
    }

    pub fn theme(&self) -> PathBuf {
        self.root.join("theme")
    }

    pub fn firebu(&self) -> PathBuf {
        self.root.join("firebu")
    }

    pub fn logs(&self) -> PathBuf {
        self.root.join("logs")
    }

    pub fn log_file(&self) -> PathBuf {
        self.logs().join("ferrisdesk.log")
    }

    pub fn old_log_file(&self) -> PathBuf {
        self.logs().join("ferrisdesk.old.log")
    }

    pub fn create(&self) -> io::Result<()> {
        create_private_dir(&self.root)?;
        create_private_dir(&self.logs())
    }
}

pub fn create_private_dir(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

fn private_options() -> OpenOptions {
    #[allow(unused_mut)] // options is never changed on Windows
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
}

pub fn open_private_append(path: &Path) -> io::Result<File> {
    private_options().create(true).append(true).open(path)
}

pub fn write_private(path: &Path, contents: &str) -> io::Result<()> {
    let mut file = private_options()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)?;

    file.write_all(contents.as_bytes())
}
