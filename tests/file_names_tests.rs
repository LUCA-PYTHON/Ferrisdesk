use ferrisdesk::file_names::check_file_name;

#[test]
fn normal_names_are_ok() {
    for name in [
        "notiz.txt",
        "main.rs",
        "Makefile",
        ".gitignore",
        "a b c.md",
        "Grüße.txt",
        "v1.2.3",
    ] {
        assert!(
            check_file_name(name).is_ok(),
            "'{}' sollte erlaubt sein",
            name
        );
    }
}

#[test]
fn empty_name_fails() {
    assert!(check_file_name("").is_err());
}

#[test]
fn dot_and_dotdot_fail() {
    assert!(check_file_name(".").is_err());
    assert!(check_file_name("..").is_err());
}

#[test]
fn forbidden_characters_fail() {
    for c in ['/', '\\', '<', '>', ':', '"', '|', '?', '*', '\n', '\t'] {
        let name = format!("a{}b", c);
        assert!(
            check_file_name(&name).is_err(),
            "{:?} sollte verboten sein",
            c
        );
    }
}

#[test]
fn trailing_dot_or_space_fails() {
    assert!(check_file_name("datei.").is_err());
    assert!(check_file_name("datei ").is_err());
}

#[test]
fn too_long_name_fails() {
    assert!(check_file_name(&"a".repeat(255)).is_ok());
    assert!(check_file_name(&"a".repeat(256)).is_err());
}

#[test]
fn windows_reserved_names_fail() {
    for name in ["CON", "con", "nul.txt", "Com1", "lpt9.log", "aux.tar.gz"] {
        assert!(
            check_file_name(name).is_err(),
            "'{}' sollte verboten sein",
            name
        );
    }
}

#[test]
fn reserved_name_inside_a_longer_name_is_ok() {
    for name in ["console.txt", "nullable.rs", "com10", "my_con"] {
        assert!(
            check_file_name(name).is_ok(),
            "'{}' sollte erlaubt sein",
            name
        );
    }
}
