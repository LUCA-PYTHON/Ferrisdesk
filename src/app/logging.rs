use crate::app_dir::{AppDir, open_private_append};
use log::{Level, LevelFilter, Log, Metadata, Record};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const MAX_LOG_BYTES: u64 = 1024 * 1024;

pub struct FileLog {
    path: PathBuf,
    old_path: PathBuf,
    max_bytes: u64,
    inner: Mutex<OpenLog>,
}

struct OpenLog {
    file: File,
    size: u64,
}

impl FileLog {
    pub fn open(path: &Path, old_path: &Path, max_bytes: u64) -> io::Result<FileLog> {
        let file = open_private_append(path)?;
        let size = file.metadata()?.len();
        Ok(FileLog {
            path: path.to_path_buf(),
            old_path: old_path.to_path_buf(),
            max_bytes,
            inner: Mutex::new(OpenLog { file, size }),
        })
    }

    pub fn write_line(&self, level: Level, message: &str) {
        let time = jiff::ZonedDateTime::now().strftime("%Y-%m-%d %H:%M:%S %:z");
        let message = message.replace(['\n', '\r'], " ");
        let line = format!("{} {:<5} {}\n", time, level, message);
        let mut log = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        if log.size > 0 && log.size + line.len() as u64 > self.max_bytes {
            match self.rotate() {
                Ok(file) => *log = OpenLog { file, size: 0 },
                Err(_) => return,
            }
        }
        if log.file.write_all(line.as_bytes()).is_ok() {
            log.size += line.len() as u64;
        }
    }

    fn rotate(&self) -> io::Result<File> {
        fs::rename(&self.path, &self.old_path)?;
        open_private_append(&self.path)
    }
}

fn wanted(metadata: &Metadata) -> bool {
    let ours = metadata.target() == "ferrisdesk" || metadata.target().starts_with("ferrisdesk::");
    if ours {
        metadata.level() <= Level::Info
    } else {
        metadata.level() <= Level::Warn
    }
}

impl Log for FileLog {
    fn enabled(&self, metadata: &Metadata) -> bool {
        wanted(metadata)
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            self.write_line(record.level(), &record.args().to_string());
        }
    }

    fn flush(&self) {
        let mut log = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let _ = log.file.flush();
    }
}

pub fn init(dir: &AppDir) -> Result<(), String> {
    let file_log = FileLog::open(&dir.log_file(), &dir.old_log_file(), MAX_LOG_BYTES)
        .map_err(|e| format!("Cannot open log file: {}", e))?;

    log::set_boxed_logger(Box::new(file_log)).map_err(|e| e.to_string())?;
    log::set_max_level(LevelFilter::Info);
    Ok(())
}

pub fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::error!("Crash: {}", info);
        log::logger().flush();
        default_hook(info);
    }));
}

pub fn short_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "?".to_string())
}
