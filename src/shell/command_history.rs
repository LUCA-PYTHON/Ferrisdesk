use std::io::Write;

pub fn history_path() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(std::path::PathBuf::from(home).join(".ferrisdesk_history"))
}

pub fn save_line(line: &str) {
    if line.trim().is_empty() {
        return;
    }
    if let Some(path) = history_path()
        && let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
    {
        let _ = writeln!(file, "{}", line.trim_end());
    }
}
