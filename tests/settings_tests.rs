use ::ferrisdesk::settings::{ThemeChoice, read_firebu, read_theme, write_firebu, write_theme};

#[test]
fn next_cycles_through_all_choices() {
    let start = ThemeChoice::Dark;
    assert_eq!(start.next(), ThemeChoice::Light);
    assert_eq!(start.next().next(), ThemeChoice::System);
    assert_eq!(start.next().next().next(), ThemeChoice::Dark);
}

#[test]
fn parser_input() {
    assert_eq!(ThemeChoice::parse("dark"), Some(ThemeChoice::Dark));
    assert_eq!(ThemeChoice::parse("light"), Some(ThemeChoice::Light));
    assert_eq!(ThemeChoice::parse("system"), Some(ThemeChoice::System));
    assert_eq!(ThemeChoice::parse("red"), None);
}

#[test]
fn write_and_read() {
    let path = std::env::temp_dir().join(format!("rs_theme_{}.txt", std::process::id()));
    write_theme(&path, ThemeChoice::Light).unwrap();
    assert_eq!(read_theme(&path), Some(ThemeChoice::Light));
    std::fs::write(&path, "broken").unwrap();
    assert_eq!(read_theme(&path), None);
    std::fs::remove_file(&path).ok();
}

#[test]
fn firebu_on_off_write_and_read() {
    let path = std::env::temp_dir().join(format!("rs_firebu_{}.txt", std::process::id()));
    write_firebu(&path, false).unwrap();
    assert_eq!(read_firebu(&path), Some(false));
    write_firebu(&path, true).unwrap();
    assert_eq!(read_firebu(&path), Some(true));
    std::fs::write(&path, "vielleicht").unwrap();
    assert_eq!(read_firebu(&path), None);
    std::fs::remove_file(&path).ok();
}
