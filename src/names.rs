const RESERVED_NAMES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

pub fn validate_filename(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("name is empty".into());
    }

    if name == "." || name == ".." {
        return Err("name not allowed".into());
    }

    if let Some(character) = name.chars().find(|character| {
        character.is_control()
            || matches!(
                character,
                '/' | '\\' | '<' | '>' | ':' | '"' | '|' | '?' | '*'
            )
    }) {
        return Err(format!("invalid character '{}'", character));
    }

    if name.ends_with('.') || name.ends_with(' ') {
        return Err("name must not end with '.' or space".into());
    }

    if name.len() > 255 {
        return Err("name too long".into());
    }

    let stem = name.split('.').next().unwrap_or("").to_uppercase();
    if RESERVED_NAMES.contains(&stem.as_str()) {
        return Err(format!("'{}' is a reserved name", stem));
    }

    Ok(())
}
