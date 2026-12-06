use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeChoice {
    Dark,
    Light,
    System,
}

impl ThemeChoice {
    pub fn parse(text: &str) -> Option<ThemeChoice> {
        match text.trim().to_lowercase().as_str() {
            "dark" => Some(ThemeChoice::Dark),
            "light" => Some(ThemeChoice::Light),
            "system" => Some(ThemeChoice::System),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ThemeChoice::Dark => "dark",
            ThemeChoice::Light => "light",
            ThemeChoice::System => "system",
        }
    }

    pub fn next(self) -> ThemeChoice {
        match self {
            ThemeChoice::Dark => ThemeChoice::Light,
            ThemeChoice::Light => ThemeChoice::System,
            ThemeChoice::System => ThemeChoice::Dark,
        }
    }
}

pub fn theme_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(PathBuf::from(home).join(".ferrisdesk_theme"))
}

pub fn read_theme(path: &Path) -> Option<ThemeChoice> {
    ThemeChoice::parse(&fs::read_to_string(path).ok()?)
}

pub fn write_theme(path: &Path, choice: ThemeChoice) -> io::Result<()> {
    fs::write(path, choice.name())
}

pub fn load_theme() -> ThemeChoice {
    theme_path()
        .and_then(|path| read_theme(&path))
        .unwrap_or(ThemeChoice::Dark)
}

pub fn save_theme(choice: ThemeChoice) {
    if let Some(path) = theme_path() {
        let _ = write_theme(&path, choice);
    }
}

pub fn firebu_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(PathBuf::from(home).join(".ferrisdesk_firebu"))
}

pub fn read_firebu(path: &Path) -> Option<bool> {
    match fs::read_to_string(path).ok()?.trim() {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

pub fn write_firebu(path: &Path, visible: bool) -> io::Result<()> {
    fs::write(path, if visible { "on" } else { "off" })
}

pub fn load_firebu() -> bool {
    firebu_path()
        .and_then(|path| read_firebu(&path))
        .unwrap_or(true)
}

pub fn save_firebu(visible: bool) {
    if let Some(path) = firebu_path() {
        let _ = write_firebu(&path, visible);
    }
}
